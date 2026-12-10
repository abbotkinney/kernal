# Venice Kernel

A small, testable seed runtime for discoverable machine capabilities.

## Current slice: seed runtime v0.1

Implemented:
- Per-process runtime instance labels (diagnostic identifiers, **not** cryptographic identities).
- A validated, deterministic capability registry.
- Capability-description beacons.
- Peer-side caching of discovered capability descriptions.
- Unit tests for identity uniqueness, registry validation, duplicate rejection, and peer discovery.

Not implemented yet:
- Network transport or proof of peer reachability.
- Cryptographic identity, signatures, authorization, or trust.
- Persistent cache across restarts.
- Capability execution, downloaded code, or self-modification.
- LWeb, RP13/RP13E, Venice Oracle, or Phonecian adapters.

The kernel treats discovered capability descriptions as data. Discovering a capability does not grant permission to invoke it and does not mean its implementation is installed.

## Run

```sh
cargo run
cargo test
```

## Direction

Keep the seed small. Add capabilities through explicit, versioned interfaces and prove each new behavior with tests. Reuse the existing project boundaries:
- **LWeb** for resource naming, resolution, integrity, and content acquisition.
- **RP13** for compact reference/message framing.
- **RP13E** for applicable extended admission/security profiles, only after conformance is verified.
- **Venice Oracle** for typed assertions, relationships, reverse lookup, and provenance.
- **Phonecian Supervisor** for registration, grants, leases, capacity, audit, and revocation.

These systems are adapters and authorities with distinct responsibilities; they are not copied into the kernel.
