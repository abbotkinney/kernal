use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::SocketAddr;
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;
use venice_kernel::{Beacon, Capability, Node};

const MAX_FRAME_BYTES: usize = 64 * 1024;
const MAX_CACHE_BYTES: u64 = 64 * 1024;

fn read_bounded_line<R: BufRead>(reader: &mut R) -> io::Result<String> {
    let mut line = String::new();
    reader.take((MAX_FRAME_BYTES + 1) as u64).read_line(&mut line)?;
    if line.len() > MAX_FRAME_BYTES || !line.ends_with('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "frame exceeds limit or lacks terminator"));
    }
    Ok(line)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    operation: String,
    capability_id: String,
    args: Vec<i64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Response {
    beacon: Beacon,
    result: Option<i64>,
    error: Option<String>,
}

fn run_server(address: &str) -> Result<(), Box<dyn std::error::Error>> {
    let socket: SocketAddr = address.parse()?;
    if !socket.ip().is_loopback() {
        return Err("unauthenticated demo server may bind only to loopback".into());
    }
    let listener = TcpListener::bind(socket)?;
    println!("READY={}", listener.local_addr()?);
    std::io::stdout().flush()?;

    // Mission 002: one request per process keeps the first transport bounded.
    if let Some(connection) = listener.incoming().next() {
        let mut stream = connection?;
        stream.set_read_timeout(Some(Duration::from_secs(5)))?;
        let mut reader = BufReader::new(stream.try_clone()?);
        let line = read_bounded_line(&mut reader)?;
        let request: Request = serde_json::from_str(&line)?;
        if request.operation.len() > 32 || request.capability_id.len() > 128 || request.args.len() > 16 {
            return Err("request exceeds field limits".into());
        }

        let mut provider = Node::new();
        provider.capabilities.register(Capability::new(
            "math.multiply", "1.0.0", &["a", "b"], &["product"],
        ))?;

        let (result, error) = if request.operation == "invoke"
            && request.capability_id == "math.multiply"
            && request.args.len() == 2
        {
            (Some(request.args[0].saturating_mul(request.args[1])), None)
        } else {
            (None, Some("unsupported operation or invalid arguments".to_owned()))
        };

        let response = Response { beacon: provider.beacon(), result, error };
        serde_json::to_writer(&mut stream, &response)?;
        stream.write_all(b"\n")?;
        stream.flush()?;
    }
    Ok(())
}

fn run_client(address: &str, cache_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut stream = TcpStream::connect(address)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let request = Request {
        operation: "invoke".to_owned(),
        capability_id: "math.multiply".to_owned(),
        args: vec![7, 8],
    };
    serde_json::to_writer(&mut stream, &request)?;
    stream.write_all(b"\n")?;
    stream.flush()?;

    let mut reader = BufReader::new(stream);
    let line = read_bounded_line(&mut reader)?;
    let response: Response = serde_json::from_str(&line)?;
    response.beacon.validate()?;
    let peer_id = response.beacon.sender.instance_id.clone();

    if !response.beacon.capabilities.iter().any(|c| c.id == "math.multiply") {
        return Err("peer did not advertise math.multiply".into());
    }

    // Persist only the peer's capability descriptions as data, never executable code.
    let parent = Path::new(cache_path).parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent { fs::create_dir_all(parent)?; }
    let bytes = serde_json::to_vec_pretty(&response.beacon)?;
    let temp_path = format!("{cache_path}.tmp");
    fs::write(&temp_path, bytes)?;
    fs::rename(&temp_path, cache_path)?;

    println!("PEER_ID={peer_id}");
    println!("CACHE_SAVED={cache_path}");
    if let Some(error) = response.error {
        println!("ERROR={error}");
        return Err(error.into());
    }
    println!("RESULT={}", response.result.ok_or("peer returned no result")?);
    Ok(())
}

fn check_cache(cache_path: &str, peer_id: &str, capability_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = fs::File::open(cache_path)?;
    let mut bytes = Vec::new();
    file.take(MAX_CACHE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CACHE_BYTES {
        return Err("cached beacon exceeds size limit".into());
    }
    let beacon: Beacon = serde_json::from_slice(&bytes)?;
    beacon.validate()?;
    if beacon.sender.instance_id != peer_id {
        return Err("cached peer identity did not match".into());
    }
    if !beacon.capabilities.iter().any(|capability| capability.id == capability_id) {
        return Err("cached capability was not found".into());
    }
    println!("CACHE_VERIFIED peer={peer_id} capability={capability_id}");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("serve") => run_server(args.get(2).map(String::as_str).unwrap_or("127.0.0.1:0")),
        Some("discover") if args.len() == 4 => run_client(&args[2], &args[3]),
        Some("cache-check") if args.len() == 5 => run_cache_check(&args[2], &args[3], &args[4]),
        _ => {
            let mut node = Node::new();
            node.capabilities.register(Capability::new(
                "kernel.capability-registry", "0.1.0",
                &["capability-description"], &["registered-capability"],
            ))?;
            println!("Venice Kernel seed runtime");
            println!("instance: {}", node.identity.instance_id);
            println!("registered capabilities: {}", node.capabilities.len());
            println!("network transport: TCP loopback demo available (serve)");
            println!("acquired code execution: disabled");
            Ok(())
        }
    }
}

fn run_cache_check(cache_path: &str, peer_id: &str, capability_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    check_cache(cache_path, peer_id, capability_id)
}

#[cfg(test)]
mod bounded_frame_tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn bounded_frame_accepts_terminated_input() {
        let mut reader = Cursor::new(b"{\"ok\":true}\n".to_vec());
        assert_eq!(read_bounded_line(&mut reader).unwrap(), "{\"ok\":true}\n");
    }

    #[test]
    fn bounded_frame_rejects_oversized_input() {
        let mut reader = Cursor::new(vec![b'a'; MAX_FRAME_BYTES + 8]);
        assert!(read_bounded_line(&mut reader).is_err());
    }
}
