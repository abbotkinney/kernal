use venice_kernel::{Capability, Node};

fn main() {
    let mut node = Node::new();
    node.capabilities
        .register(Capability::new(
            "kernel.capability-registry",
            "0.1.0",
            &["capability-description"],
            &["registered-capability"],
        ))
        .expect("built-in capability should be valid");

    println!("Venice Kernel seed runtime");
    println!("instance: {}", node.identity.instance_id);
    println!("registered capabilities: {}", node.capabilities.len());
    println!("network transport: not configured");
    println!("acquired code execution: disabled");
}
