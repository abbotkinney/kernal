use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

fn binary() -> &'static str { env!("CARGO_BIN_EXE_venice-kernel") }

#[test]
fn two_independent_processes_discover_invoke_and_reuse_persisted_capability() {
    let mut server = Command::new(binary())
        .args(["serve", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("server process should start");

    let stdout = server.stdout.take().expect("server stdout");
    let mut reader = BufReader::new(stdout);
    let mut ready = String::new();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !ready.starts_with("READY=") && Instant::now() < deadline {
        ready.clear();
        reader.read_line(&mut ready).expect("read server readiness");
        if ready.is_empty() { thread::sleep(Duration::from_millis(20)); }
    }
    assert!(ready.starts_with("READY="), "server did not become ready: {ready}");
    let address = ready.trim().strip_prefix("READY=").unwrap();

    let cache_path = std::env::temp_dir().join(format!(
        "venice-kernel-cache-{}-{}.json", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    let client = Command::new(binary())
        .args(["discover", address, cache_path.to_str().unwrap()])
        .output()
        .expect("client process should run");
    assert!(client.status.success(), "client failed: {}", String::from_utf8_lossy(&client.stderr));
    let output = String::from_utf8_lossy(&client.stdout);
    assert!(output.contains("RESULT=56"), "unexpected client output: {output}");
    assert!(output.contains("CACHE_SAVED="), "cache was not saved: {output}");
    let peer_id = output.lines().find_map(|line| line.strip_prefix("PEER_ID=")).unwrap();

    let status = server.wait().expect("server should exit after request");
    assert!(status.success());

    // A separate process reads the cache after the provider has exited.
    let check = Command::new(binary())
        .args(["cache-check", cache_path.to_str().unwrap(), peer_id, "math.multiply"])
        .output()
        .expect("cache verifier process should run");
    let _ = std::fs::remove_file(&cache_path);
    assert!(check.status.success(), "cache check failed: {}", String::from_utf8_lossy(&check.stderr));
    assert!(String::from_utf8_lossy(&check.stdout).contains("CACHE_VERIFIED"));
}
