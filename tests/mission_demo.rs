use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn mission_demo() -> &'static str { env!("CARGO_BIN_EXE_mission-demo") }

#[test]
fn mission_demo_runs_full_lifecycle_and_reopens_durable_journals() {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let state_dir = std::env::temp_dir().join(format!("venice-mission-demo-{}-{nonce}", std::process::id()));

    let first = Command::new(mission_demo()).arg(&state_dir).output().expect("mission demo should start");
    assert!(first.status.success(), "first mission failed: {}", String::from_utf8_lossy(&first.stderr));
    let first_output = String::from_utf8_lossy(&first.stdout);
    assert!(first_output.contains("MISSION=verified"), "first mission was not verified: {first_output}");
    assert!(first_output.contains("RECEIPTS_STORED=1"), "first durable receipt missing: {first_output}");

    let second = Command::new(mission_demo()).arg(&state_dir).output().expect("second mission should start");
    assert!(second.status.success(), "second mission failed: {}", String::from_utf8_lossy(&second.stderr));
    let second_output = String::from_utf8_lossy(&second.stdout);
    assert!(second_output.contains("MISSION=verified"), "second mission was not verified: {second_output}");
    assert!(second_output.contains("RECEIPTS_STORED=2"), "receipt journal did not reopen and append: {second_output}");

    let replay = std::fs::read_to_string(state_dir.join("grant-replay.log")).unwrap();
    assert_eq!(replay.lines().count(), 2, "both one-shot grants must be durably consumed");
    let receipts = std::fs::read_to_string(state_dir.join("receipts.jsonl")).unwrap();
    assert_eq!(receipts.lines().count(), 2, "both signed receipts must be durably stored");
    std::fs::remove_dir_all(state_dir).unwrap();
}
