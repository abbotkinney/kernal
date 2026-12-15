//! Explicit end-to-end MEP dry run. This binary never touches hardware.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signer, SigningKey};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use venice_kernel::execution_gate::{ExecutionTarget, Risk};
use venice_kernel::mep::{Echo, Pointer, Verification};
use venice_kernel::mission::{EchoProvider, IndependentVerifier, MachineAdapter, MissionHost, MonotonicClock, StaticOperationRiskTable};
use venice_kernel::phonecian::{ExecutionGrantPayload, PhonecianGrantAuthority, RevocationStatus, SignedExecutionGrant};
use venice_kernel::receipt_store::FileReceiptSink;
use venice_kernel::replay_store::FileGrantReplayStore;

const EXECUTOR: &str = "kernel-demo-worker";
const ADAPTER: &str = "demo.noop";
const VERSION: &str = "1";
const PRE_STATE: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const POST_STATE: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const EVIDENCE: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
struct WallClock;
impl MonotonicClock for WallClock { fn now(&self) -> u64 { now() } }

#[derive(Default)]
struct DemoSupervisor { consumed: Mutex<BTreeSet<String>> }
impl RevocationStatus for DemoSupervisor {
    fn is_active(&self, _grant: &str, _worker: &str, _lease: &str, _now: u64) -> Result<bool, String> { Ok(true) }
    fn consume_once(&self, grant: &str, _worker: &str, _lease: &str, _now: u64) -> Result<bool, String> {
        let mut consumed = self.consumed.lock().map_err(|_| "demo supervisor lock poisoned".to_owned())?;
        Ok(consumed.insert(grant.to_owned()))
    }
}
struct DemoEcho;
impl EchoProvider for DemoEcho {
    fn echo(&self, p: &Pointer) -> Result<Echo, String> {
        Ok(Echo { request_id:p.request_id.clone(), target:p.target.clone(), pre_state_digest:p.pre_state_digest.clone(),
            fencing_epoch:p.fencing_epoch, observer_id:"demo-peer-a".into(), observed_at:p.issued_at, evidence_digest:EVIDENCE.into() })
    }
}
struct NoopAdapter { pre_state: String }
impl MachineAdapter for NoopAdapter {
    fn adapter_id(&self) -> &str { ADAPTER }
    fn adapter_version(&self) -> &str { VERSION }
    fn snapshot_digest(&self, _target: &ExecutionTarget) -> Result<String, String> { Ok(self.pre_state.clone()) }
    fn execute(&self, _target: &ExecutionTarget) -> Result<(), String> {
        println!("DRY_RUN: adapter invoked; no device or external resource was changed");
        Ok(())
    }
}
struct DemoVerifier;
impl IndependentVerifier for DemoVerifier {
    fn verify(&self, _p: &Pointer) -> Result<Verification, String> {
        Ok(Verification { observer_id:"demo-verifier-c".into(), observed_at:now(), post_state_digest:POST_STATE.into(), evidence_digest:EVIDENCE.into(), passed:true })
    }
}

fn run(state_dir: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(&state_dir)?;
    let issued_at = now().saturating_sub(1);
    let expires_at = now().saturating_add(300);
    let unique = format!("{}-{}", now(), std::process::id());
    let target = ExecutionTarget { machine_id:EXECUTOR.into(), resource:"demo://local/noop".into(), operation:"demo.inspect".into(),
        parameters_digest:PRE_STATE.into(), adapter_id:ADAPTER.into(), adapter_version:VERSION.into() };
    let pointer = Pointer { request_id:format!("demo-request-{unique}"), requester_node:"demo-requester-a".into(), target:target.clone(),
        pre_state_digest:PRE_STATE.into(), fencing_epoch:1, issued_at, expires_at };

    // This fixed test-only key and in-process status authority are intentionally demo-only.
    // Replace them with the real Phonecian Supervisor key/status connector for deployment.
    let supervisor_key = SigningKey::from_bytes(&[41; 32]);
    let payload = ExecutionGrantPayload { grant_id:format!("demo-grant-{unique}"), issuer:"phonecian-supervisor".into(), subject_node:EXECUTOR.into(),
        target, risk_ceiling:Risk::Low, expires_at, fencing_epoch:1, lease_id:format!("demo-lease-{unique}"), worker_id:EXECUTOR.into() };
    let canonical = payload.canonical_bytes().map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("{error:?}")))?;
    let signature = supervisor_key.sign(&canonical);
    let grant = SignedExecutionGrant { key_id:"demo-only-key".into(), payload, signature:URL_SAFE_NO_PAD.encode(signature.to_bytes()) };
    let authority = PhonecianGrantAuthority::new(BTreeMap::from([("demo-only-key".into(), supervisor_key.verifying_key())]), DemoSupervisor::default());

    let mut risk = StaticOperationRiskTable::default();
    risk.insert(ADAPTER, "demo.inspect", Risk::Low);
    let replay = FileGrantReplayStore::open(state_dir.join("grant-replay.log"))?;
    let receipt_key = SigningKey::from_bytes(&[42; 32]);
    let mut receipts = FileReceiptSink::open(state_dir.join("receipts.jsonl"), "kernel-demo-receipt-key", receipt_key)?;
    let mut host = MissionHost::new(EXECUTOR);
    host.advance_epoch(1).map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    let receipt = host.run(&pointer, &grant, &risk, &authority, &replay, &DemoEcho,
        &NoopAdapter { pre_state:PRE_STATE.into() }, &DemoVerifier, &WallClock, &mut receipts)
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;

    println!("MISSION=verified");
    println!("REQUEST_ID={}", receipt.request_id);
    println!("GRANT_ID={}", receipt.grant_id);
    println!("RECEIPT_DIGEST={}", receipt.record_digest);
    println!("RECEIPTS_STORED={}", receipts.len());
    println!("STATE_DIR={}", state_dir.display());
    println!("NOTE=demo authority and no-op adapter only; not production authorization or hardware execution");
    Ok(())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let state_dir = args.next().map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".venice-kernel-demo"));
    if args.next().is_some() {
        eprintln!("usage: mission-demo [state-directory]");
        std::process::exit(2);
    }
    if let Err(error) = run(state_dir) {
        eprintln!("MISSION=failed: {error}");
        std::process::exit(1);
    }
}
