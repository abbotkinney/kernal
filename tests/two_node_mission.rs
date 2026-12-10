use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signer, SigningKey};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};
use std::sync::atomic::{AtomicBool,Ordering};
use venice_kernel::execution_gate::{ExecutionTarget, Risk};
use venice_kernel::mep::{Echo, Pointer, Verification};
use venice_kernel::mission::{EchoProvider, IndependentVerifier, MachineAdapter, MissionError, MissionHost, MonotonicClock, StaticOperationRiskTable};
use venice_kernel::phonecian::{ExecutionGrantPayload, PhonecianGrantAuthority, RevocationStatus, SignedExecutionGrant};
use venice_kernel::receipt_store::FileReceiptSink;
use venice_kernel::replay_store::FileGrantReplayStore;

struct Active(AtomicBool);
impl RevocationStatus for Active {
    fn is_active(&self,_:&str,_:&str,_:&str,_:u64)->Result<bool,String>{Ok(!self.0.load(Ordering::SeqCst))}
    fn consume_once(&self,_:&str,_:&str,_:&str,_:u64)->Result<bool,String>{
        Ok(self.0.compare_exchange(false,true,Ordering::SeqCst,Ordering::SeqCst).is_ok())
    }
}
struct EchoFromExecutor;
impl EchoProvider for EchoFromExecutor {
    fn echo(&self,p:&Pointer)->Result<Echo,String>{
        Ok(Echo{request_id:p.request_id.clone(),target:p.target.clone(),
            pre_state_digest:p.pre_state_digest.clone(),fencing_epoch:p.fencing_epoch,
            observer_id:"node-b".into(),observed_at:11,evidence_digest:format!("sha256:{}", "e".repeat(64))})
    }
}
struct NodeBMachine { calls:Cell<u32> }
impl MachineAdapter for NodeBMachine {
    fn adapter_id(&self)->&str{"sensor-adapter"}
    fn adapter_version(&self)->&str{"1.0.0"}
    fn snapshot_digest(&self,_:&ExecutionTarget)->Result<String,String>{Ok(format!("sha256:{}", "a".repeat(64)))}
    fn execute(&self,_:&ExecutionTarget)->Result<(),String>{self.calls.set(self.calls.get()+1);Ok(())}
}
struct IndependentNodeC;
impl IndependentVerifier for IndependentNodeC {
    fn verify(&self,_:&Pointer)->Result<Verification,String>{
        Ok(Verification{observer_id:"node-c".into(),observed_at:12,
            post_state_digest:format!("sha256:{}", "b".repeat(64)),
            evidence_digest:format!("sha256:{}", "c".repeat(64)),passed:true})
    }
}
struct Clock;
impl MonotonicClock for Clock { fn now(&self)->u64{12} }

fn signed_grant(key:&SigningKey)->SignedExecutionGrant{
    let payload=ExecutionGrantPayload{
        grant_id:"grant-two-node-1".into(),issuer:"phonecian-supervisor".into(),
        subject_node:"node-b".into(),
        target:ExecutionTarget{machine_id:"node-b".into(),resource:"sensor/temp-1".into(),
            operation:"sensor.read".into(),parameters_digest:format!("sha256:{}", "d".repeat(64)),
            adapter_id:"sensor-adapter".into(),adapter_version:"1.0.0".into()},
        risk_ceiling:Risk::Low,expires_at:25,fencing_epoch:7,
        lease_id:"lease-two-node-1".into(),worker_id:"worker-two-node-1".into()
    };
    let signature=key.sign(&payload.canonical_bytes().unwrap());
    SignedExecutionGrant{key_id:"phonecian-test-key".into(),payload,
        signature:URL_SAFE_NO_PAD.encode(signature.to_bytes())}
}

#[test]
fn two_node_simulation_executes_once_and_persists_receipt_and_replay_state(){
    let nonce=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root=std::env::temp_dir().join(format!("venice-two-node-{nonce}"));
    std::fs::create_dir_all(&root).unwrap();
    let replay_path=root.join("grant-replay.log");
    let receipt_path=root.join("receipts.jsonl");

    // Node A requests; Phonecian signs an exact low-risk grant to executor Node B.
    let signing=SigningKey::from_bytes(&[21;32]);
    let grant=signed_grant(&signing);
    let authority=PhonecianGrantAuthority::new(
        BTreeMap::from([("phonecian-test-key".into(),signing.verifying_key())]),Active(AtomicBool::new(false)));
    let pointer=Pointer{
        request_id:"request-from-node-a".into(),requester_node:"node-a".into(),
        target:grant.payload.target.clone(),
        pre_state_digest:format!("sha256:{}", "a".repeat(64)),
        fencing_epoch:7,issued_at:10,expires_at:30
    };
    let machine=NodeBMachine{calls:Cell::new(0)};
    let mut risk_table=StaticOperationRiskTable::default();
    risk_table.insert("sensor-adapter","sensor.read",Risk::Low);
    let replay=FileGrantReplayStore::open(&replay_path).unwrap();
    let receipt_key=SigningKey::from_bytes(&[22;32]);
    let mut receipts=FileReceiptSink::open(&receipt_path,"node-b-receipt-key",receipt_key.clone()).unwrap();
    let mut host=MissionHost::new("node-b");
    host.advance_epoch(7).unwrap();

    let receipt=host.run(&pointer,&grant,&risk_table,&authority,&replay,
        &EchoFromExecutor,&machine,&IndependentNodeC,&Clock,&mut receipts).unwrap();
    assert_eq!(receipt.request_id,"request-from-node-a");
    assert_eq!(receipt.verification_observer,"node-c");
    assert_eq!(machine.calls.get(),1);
    assert_eq!(receipts.len(),1);
    drop(receipts);
    drop(replay);

    // Node B restarts. The same signed grant is rejected by the durable replay journal.
    let replay=FileGrantReplayStore::open(&replay_path).unwrap();
    let mut receipts=FileReceiptSink::open(&receipt_path,"node-b-receipt-key",receipt_key).unwrap();
    let mut restarted_host=MissionHost::new("node-b");
    restarted_host.advance_epoch(7).unwrap();
    let result=restarted_host.run(&pointer,&grant,&risk_table,&authority,&replay,
        &EchoFromExecutor,&machine,&IndependentNodeC,&Clock,&mut receipts);
    assert_eq!(result,Err(MissionError::GrantVerification(venice_kernel::phonecian::GrantVerificationError::RevokedOrInactive)));
    assert_eq!(machine.calls.get(),1);
    assert_eq!(receipts.len(),1);
    drop(receipts);
    drop(replay);

    std::fs::remove_dir_all(root).unwrap();
}
