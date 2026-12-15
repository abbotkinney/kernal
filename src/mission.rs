//! Explicit Pointer/Echo/Execute/Verify/Receipt mission orchestration.
use crate::execution_gate::{ExecutionGate, ExecutionTarget, GateError, Risk};
use crate::mep::{make_receipt, Echo, MepError, Pointer, Receipt, Verification};
use crate::phonecian::{GrantAuthority, GrantVerificationError, SignedExecutionGrant};
use crate::replay_store::{GrantReplayStore, ReplayStoreError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MissionError {
    Gate(GateError),
    Mep(MepError),
    GrantVerification(GrantVerificationError),
    GrantConsumption(GrantVerificationError),
    RiskAssessmentFailed(String),
    Replay(String),
    ReplayStoreUnavailable(String),
    EchoUnavailable(String),
    AdapterMismatch,
    PreStateMismatch,
    AdapterFailedUncertain(String),
    VerificationUnavailable(String),
    VerifierNotIndependent,
    ClockMovedBackwards,
    InvalidVerificationTime,
    ReceiptSinkUnavailable(String),
    ReceiptCommitFailedAfterExecution(String),
}

impl std::fmt::Display for MissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for MissionError {}

/// Local policy classifies a target before any grant is consumed.
/// Unknown adapter/operation pairs fail closed; no model or remote peer may assign risk.
pub trait RiskAssessor: Send + Sync {
    fn assess(&self, target: &ExecutionTarget) -> Result<Risk, String>;
}

/// Deterministic, in-memory allowlist for operation risk classifications.
/// Production policy should be loaded from an authenticated, versioned policy source.
#[derive(Clone, Debug, Default)]
pub struct StaticOperationRiskTable {
    entries: std::collections::BTreeMap<(String, String), Risk>,
}

impl StaticOperationRiskTable {
    pub fn insert(&mut self, adapter_id: &str, operation: &str, risk: Risk) {
        self.entries.insert((adapter_id.to_owned(), operation.to_owned()), risk);
    }
}

impl RiskAssessor for StaticOperationRiskTable {
    fn assess(&self, target: &ExecutionTarget) -> Result<Risk, String> {
        self.entries.get(&(target.adapter_id.clone(), target.operation.clone()))
            .copied()
            .ok_or_else(|| format!("no local risk classification for {}/{}", target.adapter_id, target.operation))
    }
}

pub trait EchoProvider {
    fn echo(&self, pointer: &Pointer) -> Result<Echo, String>;
}

pub trait MachineAdapter {
    fn adapter_id(&self) -> &str;
    fn adapter_version(&self) -> &str;
    fn snapshot_digest(&self, target: &ExecutionTarget) -> Result<String, String>;
    /// An error may mean the physical state changed partially. No fallback is attempted.
    fn execute(&self, target: &ExecutionTarget) -> Result<(), String>;
}

pub trait IndependentVerifier {
    fn verify(&self, pointer: &Pointer) -> Result<Verification, String>;
}

pub trait MonotonicClock {
    fn now(&self) -> u64;
}

pub trait ReceiptSink {
    /// Check the already-open durable sink before consuming a grant or executing.
    /// The default is suitable only for simple in-memory test sinks.
    fn preflight(&mut self) -> Result<(), String> { Ok(()) }
    /// Must append durably and idempotently; failure occurs after execution.
    fn append(&mut self, receipt: &Receipt) -> Result<(), String>;
}

pub struct MissionHost {
    gate: ExecutionGate,
}

impl MissionHost {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self { gate: ExecutionGate::new(node_id) }
    }

    pub fn advance_epoch(&mut self, epoch: u64) -> Result<(), GateError> {
        self.gate.advance_epoch(epoch)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        pointer: &Pointer,
        signed_grant: &SignedExecutionGrant,
        risk_assessor: &dyn RiskAssessor,
        authority: &dyn GrantAuthority,
        replay_store: &dyn GrantReplayStore,
        echo_provider: &dyn EchoProvider,
        adapter: &dyn MachineAdapter,
        verifier: &dyn IndependentVerifier,
        clock: &dyn MonotonicClock,
        receipt_sink: &mut dyn ReceiptSink,
    ) -> Result<Receipt, MissionError> {
        pointer.validate().map_err(MissionError::Mep)?;
        if adapter.adapter_id() != pointer.target.adapter_id
            || adapter.adapter_version() != pointer.target.adapter_version {
            return Err(MissionError::AdapterMismatch);
        }
        receipt_sink.preflight().map_err(MissionError::ReceiptSinkUnavailable)?;

        let first_check = clock.now();
        authority.verify(signed_grant, first_check).map_err(MissionError::GrantVerification)?;
        let grant = signed_grant.payload.to_execution_grant();
        if grant.target != pointer.target || grant.fencing_epoch != pointer.fencing_epoch
            || grant.subject_node != self.gate.node_id() {
            return Err(MissionError::Gate(GateError::GrantMismatch));
        }

        // Echo is a preflight read-back only. It is not authorization or truth.
        let echo = echo_provider.echo(pointer).map_err(MissionError::EchoUnavailable)?;
        pointer.validate_echo(&echo, first_check).map_err(MissionError::Mep)?;
        let observed_before = adapter.snapshot_digest(&pointer.target)
            .map_err(MissionError::EchoUnavailable)?;
        if observed_before != pointer.pre_state_digest || echo.pre_state_digest != observed_before {
            return Err(MissionError::PreStateMismatch);
        }

        // Recheck authoritative Supervisor status immediately before execution.
        // A new fencing epoch, lease release, profile revocation or policy disable
        // invalidates this grant. The journal is fsynced before the gate returns a permit.
        let execution_at = clock.now();
        if execution_at < first_check {
            return Err(MissionError::ClockMovedBackwards);
        }
        let assessed_risk=risk_assessor.assess(&pointer.target).map_err(MissionError::RiskAssessmentFailed)?;
        if assessed_risk > grant.risk_ceiling {
            return Err(MissionError::Gate(GateError::RiskTooHigh));
        }
        // consume_once re-verifies the signature/status and atomically consumes at Supervisor.
        // The local journal is an additional fail-closed replay barrier.
        // A lost response burns the grant safely; the caller must request a fresh one.
        authority.consume_once(signed_grant, execution_at).map_err(MissionError::GrantConsumption)?;
        match replay_store.consume_once(&grant.grant_id) {
            Ok(()) => {}
            Err(ReplayStoreError::Replay) => return Err(MissionError::Replay(grant.grant_id.clone())),
            Err(error) => return Err(MissionError::ReplayStoreUnavailable(error.to_string())),
        }
        self.gate.authorize(&pointer.target, assessed_risk, execution_at, Some(&grant))
            .map_err(MissionError::Gate)?;

        // If this returns an error, physical state may have changed partially.
        // Stop here: never attempt a fallback adapter automatically.
        adapter.execute(&pointer.target)
            .map_err(MissionError::AdapterFailedUncertain)?;

        let verification = verifier.verify(pointer)
            .map_err(MissionError::VerificationUnavailable)?;
        let completed_at = clock.now();
        if completed_at < execution_at {
            return Err(MissionError::ClockMovedBackwards);
        }
        if verification.observed_at < execution_at || verification.observed_at > completed_at {
            return Err(MissionError::InvalidVerificationTime);
        }
        if verification.observer_id == self.gate.node_id() {
            return Err(MissionError::VerifierNotIndependent);
        }
        let receipt = make_receipt(pointer, &grant.grant_id, &verification)
            .map_err(MissionError::Mep)?;
        receipt_sink.append(&receipt)
            .map_err(MissionError::ReceiptCommitFailedAfterExecution)?;
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phonecian::ExecutionGrantPayload;
    use crate::execution_gate::Risk;
    use std::cell::Cell;
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    struct LowRisk;
    impl RiskAssessor for LowRisk {
        fn assess(&self,_:&ExecutionTarget)->Result<Risk,String>{Ok(Risk::Low)}
    }
    struct HighRisk;
    impl RiskAssessor for HighRisk {
        fn assess(&self,_:&ExecutionTarget)->Result<Risk,String>{Ok(Risk::High)}
    }
    struct Authority(bool);
    impl GrantAuthority for Authority {
        fn verify(&self, _: &SignedExecutionGrant, _: u64) -> Result<(), GrantVerificationError> {
            if self.0 { Ok(()) } else { Err(GrantVerificationError::RevokedOrInactive) }
        }
        fn consume_once(&self,_:&SignedExecutionGrant,_:u64)->Result<(),GrantVerificationError>{
            if self.0 {Ok(())}else{Err(GrantVerificationError::RevokedOrInactive)}
        }
    }
    #[derive(Default)]
    struct MemoryReplayStore(Mutex<BTreeSet<String>>);
    impl GrantReplayStore for MemoryReplayStore {
        fn consume_once(&self,id:&str)->Result<(),ReplayStoreError>{
            let mut set=self.0.lock().unwrap();
            if !set.insert(id.to_owned()){return Err(ReplayStoreError::Replay)}
            Ok(())
        }
    }
    struct Echoer;
    impl EchoProvider for Echoer {
        fn echo(&self, p: &Pointer) -> Result<Echo, String> {
            Ok(Echo { request_id:p.request_id.clone(), target:p.target.clone(),
                pre_state_digest:p.pre_state_digest.clone(), fencing_epoch:p.fencing_epoch,
                observer_id:"peer-b".into(), observed_at:11, evidence_digest:format!("sha256:{}", "e".repeat(64)) })
        }
    }
    struct Adapter { calls:Cell<u32>, fail:bool }
    impl MachineAdapter for Adapter {
        fn adapter_id(&self)->&str{"adapter"}
        fn adapter_version(&self)->&str{"1"}
        fn snapshot_digest(&self,_:&ExecutionTarget)->Result<String,String>{Ok(format!("sha256:{}", "a".repeat(64)))}
        fn execute(&self,_:&ExecutionTarget)->Result<(),String>{self.calls.set(self.calls.get()+1);if self.fail{Err("adapter outcome uncertain".into())}else{Ok(())}}
    }
    struct Verifier { observer:&'static str }
    impl IndependentVerifier for Verifier {
        fn verify(&self,_:&Pointer)->Result<Verification,String>{
            Ok(Verification{observer_id:self.observer.into(),observed_at:12,
                post_state_digest:format!("sha256:{}", "b".repeat(64)),evidence_digest:format!("sha256:{}", "c".repeat(64)),passed:true})
        }
    }
    struct Clock;
    impl MonotonicClock for Clock { fn now(&self)->u64{12} }
    #[derive(Default)]
    struct Sink { records:Vec<Receipt> }
    impl ReceiptSink for Sink {
        fn append(&mut self,r:&Receipt)->Result<(),String>{self.records.push(r.clone());Ok(())}
    }
    struct BrokenSink;
    impl ReceiptSink for BrokenSink {
        fn append(&mut self,_:&Receipt)->Result<(),String>{Err("disk unavailable".into())}
    }
    struct UnavailableSink;
    impl ReceiptSink for UnavailableSink {
        fn preflight(&mut self)->Result<(),String>{Err("receipt journal unavailable".into())}
        fn append(&mut self,_:&Receipt)->Result<(),String>{panic!("preflight must prevent append")}
    }

    fn pointer()->Pointer{
        Pointer{request_id:"req-1".into(),requester_node:"requester-a".into(),
            target:ExecutionTarget{machine_id:"executor-a".into(),resource:"coil-1".into(),
                operation:"sensor.read".into(),parameters_digest:format!("sha256:{}", "a".repeat(64)),
                adapter_id:"adapter".into(),adapter_version:"1".into()},
            pre_state_digest:format!("sha256:{}", "a".repeat(64)),fencing_epoch:3,issued_at:10,expires_at:30}
    }
    fn signed_grant(p:&Pointer)->SignedExecutionGrant{
        SignedExecutionGrant{key_id:"test-key".into(),payload:ExecutionGrantPayload{
            grant_id:"grant-1".into(),issuer:"phonecian-supervisor".into(),subject_node:"executor-a".into(),
            target:p.target.clone(),risk_ceiling:Risk::Low,expires_at:25,fencing_epoch:3,
            lease_id:"lease-1".into(),worker_id:"worker-1".into()},
            signature:"mock-signature".into()}
    }
    fn host()->MissionHost{let mut h=MissionHost::new("executor-a");h.advance_epoch(3).unwrap();h}
    #[test] fn missing_local_risk_classification_fails_closed(){
        let table=StaticOperationRiskTable::default();
        assert!(table.assess(&pointer().target).is_err());
    }
    #[test] fn mission_requires_authority_then_executes_verifies_and_receipts(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        let result=h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink).unwrap();
        assert!(result.passed);assert_eq!(adapter.calls.get(),1);assert_eq!(sink.records.len(),1);
    }
    #[test] fn rejected_authority_never_calls_adapter_or_consumes_grant(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        assert!(matches!(h.run(&p,&g,&LowRisk,&Authority(false),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink),Err(MissionError::GrantVerification(_))));
        assert_eq!(adapter.calls.get(),0);assert!(replay.0.lock().unwrap().is_empty());
    }
    #[test] fn uncertain_adapter_failure_stops_without_fallback_and_burns_grant(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:true};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        assert!(matches!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink),Err(MissionError::AdapterFailedUncertain(_))));
        assert_eq!(adapter.calls.get(),1);assert_eq!(replay.0.lock().unwrap().len(),1);assert!(sink.records.is_empty());
    }
    #[test] fn replayed_grant_never_reaches_adapter(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();replay.consume_once("grant-1").unwrap();
        assert_eq!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink),Err(MissionError::Replay("grant-1".into())));
        assert_eq!(adapter.calls.get(),0);
    }
    #[test] fn unknown_or_high_local_risk_never_consumes_or_executes_a_low_risk_grant(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        let result=h.run(&p,&g,&HighRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink);
        assert_eq!(result,Err(MissionError::Gate(GateError::RiskTooHigh)));
        assert_eq!(adapter.calls.get(),0);assert!(sink.records.is_empty());
    }
    #[test] fn verifier_must_be_a_different_node_from_executor(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        assert_eq!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"executor-a"},&Clock,&mut sink),Err(MissionError::VerifierNotIndependent));
        assert!(sink.records.is_empty());
    }
    #[test] fn receipt_sink_preflight_failure_prevents_grant_consumption_and_execution(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let replay=MemoryReplayStore::default();
        assert_eq!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut UnavailableSink),Err(MissionError::ReceiptSinkUnavailable("receipt journal unavailable".into())));
        assert_eq!(adapter.calls.get(),0);assert!(replay.0.lock().unwrap().is_empty());
    }
    #[test] fn receipt_sink_failure_is_reported_after_execution(){
        let p=pointer();let g=signed_grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut h=host();let replay=MemoryReplayStore::default();
        assert!(matches!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut BrokenSink),Err(MissionError::ReceiptCommitFailedAfterExecution(_))));
        assert_eq!(adapter.calls.get(),1);
    }
    #[test] fn adapter_mismatch_prevents_grant_use(){
        struct WrongAdapter;
        impl MachineAdapter for WrongAdapter {
            fn adapter_id(&self)->&str{"wrong"} fn adapter_version(&self)->&str{"1"}
            fn snapshot_digest(&self,_:&ExecutionTarget)->Result<String,String>{Ok(format!("sha256:{}", "a".repeat(64)))}
            fn execute(&self,_:&ExecutionTarget)->Result<(),String>{panic!("must not execute")}
        }
        let p=pointer();let g=signed_grant(&p);let mut h=host();let mut sink=Sink::default();let replay=MemoryReplayStore::default();
        assert_eq!(h.run(&p,&g,&LowRisk,&Authority(true),&replay,&Echoer,&WrongAdapter,&Verifier{observer:"v"},&Clock,&mut sink),Err(MissionError::AdapterMismatch));
        assert!(replay.0.lock().unwrap().is_empty());
    }
}
