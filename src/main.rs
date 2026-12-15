use std::env;
use venice_kernel::{Capability, Node};

fn print_status() -> Result<(), Box<dyn std::error::Error>> {
    let mut node = Node::new();
    node.capabilities.register(Capability::new(
        "kernel.capability-registry",
        "0.1.0",
        &["capability-description"],
        &["registered-capability"],
    ))?;

    println!("Venice Kernel 0.1.0");
    println!("instance label: {}", node.identity.instance_id);
    println!("local capability registry: {}", node.capabilities.len());
    println!("MEP: library orchestration available");
    println!("execution: default-deny; exact Phonecian grant required");
    println!("replay protection: durable journal API available");
    println!("receipts: signed append-only journal API available");
    println!("worker placement: bounded in-memory planner; no dispatch loop");
    println!("cross-project adapters: typed interfaces; external services not assumed");
    println!("hardware execution: disabled unless an explicit adapter is supplied");
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    match env::args().nth(1).as_deref() {
        None | Some("status") | Some("help") | Some("--help") => print_status(),
        Some("--version") | Some("version") => {
            println!("venice-kernel 0.1.0");
            Ok(())
        }
        Some(command) => {
            eprintln!("unknown command: {command}");
            eprintln!("usage: venice-kernel [status|version|help]");
            std::process::exit(2);
        }
    }
}
