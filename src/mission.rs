//! Explicit mission orchestration across authority, discovery, adapter,
//! independent verification, and durable receipt boundaries.
use crate::execution_gate::{ExecutionGate, ExecutionGrant, ExecutionTarget, GateError, Risk};
use crate::mep::{make_receipt, Echo, MepError, Pointer, Receipt, Verification};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MissionError {
    Gate(GateError),
    Mep(MepError),
    AuthorityRejected(String),
    EchoUnavailable(String),
    AdapterMismatch,
    PreStateMismatch,
    AdapterFailedUncertain(String),
    VerificationUnavailable(String),
    VerifierNotIndependent,
    ClockMovedBackwards,
    InvalidVerificationTime,
    ReceiptCommitFailedAfterExecution(String),
}

pub trait GrantAuthority {
    /// Verify the Supervisor signature, issuer, exact grant scope and current revocation state.
    fn verify(&self, grant: &ExecutionGrant) -> Result<(), String>;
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
        grant: &ExecutionGrant,
        risk: Risk,
        authority: &dyn GrantAuthority,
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
        if grant.target != pointer.target || grant.fencing_epoch != pointer.fencing_epoch {
            return Err(MissionError::Gate(GateError::GrantMismatch));
        }
        authority.verify(grant).map_err(MissionError::AuthorityRejected)?;

        let now = clock.now();
        // Authorize before asking any target-side component to inspect the resource.
        // Preflight failure burns the one-shot grant; the caller must request a new one.
        self.gate.authorize(&pointer.target, risk, now, Some(grant))
            .map_err(MissionError::Gate)?;

        let echo = echo_provider.echo(pointer).map_err(MissionError::EchoUnavailable)?;
        pointer.validate_echo(&echo, now).map_err(MissionError::Mep)?;
        let observed_before = adapter.snapshot_digest(&pointer.target)
            .map_err(MissionError::EchoUnavailable)?;
        if observed_before != pointer.pre_state_digest || echo.pre_state_digest != observed_before {
            return Err(MissionError::PreStateMismatch);
        }

        // Any adapter failure stops this mission; there is intentionally no
        // automatic fallback because the physical outcome may be uncertain.
        adapter.execute(&pointer.target)
            .map_err(MissionError::AdapterFailedUncertain)?;

        let verification = verifier.verify(pointer)
            .map_err(MissionError::VerificationUnavailable)?;
        let completed_at = clock.now();
        if completed_at < now {
            return Err(MissionError::ClockMovedBackwards);
        }
        if verification.observed_at < now || verification.observed_at > completed_at {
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
    use std::cell::Cell;

    struct Authority(bool);
    impl GrantAuthority for Authority {
        fn verify(&self, _: &ExecutionGrant) -> Result<(), String> {
            if self.0 { Ok(()) } else { Err("signature or revocation check failed".into()) }
        }
    }
    struct Echoer;
    impl EchoProvider for Echoer {
        fn echo(&self, p: &Pointer) -> Result<Echo, String> {
            Ok(Echo { request_id:p.request_id.clone(), target:p.target.clone(),
                pre_state_digest:p.pre_state_digest.clone(), fencing_epoch:p.fencing_epoch,
                observer_id:"peer-b".into(), observed_at:11, evidence_digest:"sha256:echo".into() })
        }
    }
    struct Adapter { calls:Cell<u32>, fail:bool }
    impl MachineAdapter for Adapter {
        fn adapter_id(&self)->&str{"adapter"}
        fn adapter_version(&self)->&str{"1"}
        fn snapshot_digest(&self,_:&ExecutionTarget)->Result<String,String>{Ok("sha256:before".into())}
        fn execute(&self,_:&ExecutionTarget)->Result<(),String>{self.calls.set(self.calls.get()+1);if self.fail{Err("adapter outcome uncertain".into())}else{Ok(())}}
    }
    struct Verifier { observer:&'static str }
    impl IndependentVerifier for Verifier {
        fn verify(&self,_:&Pointer)->Result<Verification,String>{
            Ok(Verification{observer_id:self.observer.into(),observed_at:12,
                post_state_digest:"sha256:after".into(),evidence_digest:"sha256:proof".into(),passed:true})
        }
    }
    struct Clock;
    impl MonotonicClock for Clock { fn now(&self)->u64{12} }
    #[derive(Default)]
    struct Sink { records:Vec<Receipt> }
    impl ReceiptSink for Sink {
        fn append(&mut self,r:&Receipt)->Result<(),String>{self.records.push(r.clone());Ok(())}
    }
    fn pointer()->Pointer{
        Pointer{request_id:"req-1".into(),requester_node:"requester-a".into(),
            target:ExecutionTarget{machine_id:"motor-1".into(),resource:"coil-1".into(),
                operation:"motor.start".into(),parameters_digest:"sha256:params".into(),
                adapter_id:"adapter".into(),adapter_version:"1".into()},
            pre_state_digest:"sha256:before".into(),fencing_epoch:3,issued_at:10,expires_at:30}
    }
    fn grant(p:&Pointer)->ExecutionGrant{
        ExecutionGrant{grant_id:"grant-1".into(),issuer:"phonecian".into(),
            subject_node:"executor-a".into(),target:p.target.clone(),risk_ceiling:Risk::High,
            expires_at:25,fencing_epoch:3}
    }
    #[test]
    fn mission_requires_authority_then_executes_verifies_and_receipts(){
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();let mut sink=Sink::default();
        let result=host.run(&p,&g,Risk::High,&Authority(true),&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink).unwrap();
        assert!(result.passed);assert_eq!(adapter.calls.get(),1);assert_eq!(sink.records.len(),1);
    }
    #[test]
    fn rejected_authority_never_calls_adapter(){
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();let mut sink=Sink::default();
        assert!(matches!(host.run(&p,&g,Risk::Low,&Authority(false),&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink),Err(MissionError::AuthorityRejected(_))));
        assert_eq!(adapter.calls.get(),0);assert!(sink.records.is_empty());
    }
    #[test]
    fn uncertain_adapter_failure_stops_without_fallback_or_receipt(){
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:true};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();let mut sink=Sink::default();
        assert!(matches!(host.run(&p,&g,Risk::High,&Authority(true),&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut sink),Err(MissionError::AdapterFailedUncertain(_))));
        assert_eq!(adapter.calls.get(),1);assert!(sink.records.is_empty());
    }
    #[test]
    fn receipt_sink_failure_is_reported_after_single_execution(){
        struct BrokenSink;
        impl ReceiptSink for BrokenSink {
            fn append(&mut self,_:&Receipt)->Result<(),String>{Err("disk unavailable".into())}
        }
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();
        assert!(matches!(host.run(&p,&g,Risk::Low,&Authority(true),&Echoer,&adapter,&Verifier{observer:"verifier-c"},&Clock,&mut BrokenSink),Err(MissionError::ReceiptCommitFailedAfterExecution(_))));
        assert_eq!(adapter.calls.get(),1);
    }
    #[test]
    fn verifier_must_be_a_different_node_from_executor(){
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();let mut sink=Sink::default();
        assert_eq!(host.run(&p,&g,Risk::Low,&Authority(true),&Echoer,&adapter,&Verifier{observer:"executor-a"},&Clock,&mut sink),Err(MissionError::VerifierNotIndependent));
        assert!(sink.records.is_empty());
    }    #[test]
    fn verifier_must_be_a_different_node_from_executor(){
        let p=pointer();let g=grant(&p);let adapter=Adapter{calls:Cell::new(0),fail:false};
        let mut host=MissionHost::new("executor-a");host.advance_epoch(3).unwrap();let mut sink=Sink::default();
        assert_eq!(host.run(&p,&g,Risk::Low,&Authority(true),&Echoer,&adapter,&Verifier{observer:"executor-a"},&Clock,&mut sink),Err(MissionError::VerifierNotIndependent));
        assert!(sink.records.is_empty());
    }
}
