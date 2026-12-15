# Venice Kernel

Venice Kernel is the local runtime and bounded job-placement layer for the Venice system. The repository now has one main-line foundation: the seed capability registry, fail-closed MEP execution core, Phonecian grant verification boundary, durable replay/receipt stores, typed cross-project adapters, and bounded worker-placement planner.

**Status: integrated source foundation with a runnable MEP dry-run; not a production cluster or hardware executor.** The main CLI reports runtime state, `mission-demo` exercises the mission lifecycle with a no-op adapter, and the old TCP capability-discovery exercise remains a separate demo binary.

## Start here

```sh
cargo run -- status
cargo run --bin mission-demo -- .venice-kernel-demo
cargo test --all-targets
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

The isolated seed transport demo is available separately:

```sh
cargo run --bin seed-demo -- serve 127.0.0.1:7878
cargo run --bin seed-demo -- discover 127.0.0.1:7878 ./peer-cache.json
cargo run --bin seed-demo -- cache-check ./peer-cache.json PEER_ID math.multiply
```

The demo binds only to loopback and is not the production execution path.

## What belongs to the runtime

- **Capability inventory:** bounded local registry and peer-description cache. A beacon is descriptive data, not identity, trust, or permission.
- **MEP mission core:** Pointer → Echo → Execute → Verify → Receipt, with exact target binding, pre-state checks, independent verification, and explicit uncertain-failure handling.
- **Execution gate:** default-deny; exact resource, operation, adapter/version, parameter digest, risk ceiling, expiry, and fencing epoch.
- **Phonecian boundary:** Ed25519 grant verification plus live Supervisor status/revocation checks. Kernel does not mint grants.
- **Durability:** local one-shot replay journal and signed append-only receipt journal.
- **Adapters:** typed LWeb, RP13, RP13E, and Oracle/SRR clients/contracts. They resolve or interpret references; they do not authorize actions.
- **Worker placement:** bounded in-memory inventory, eligibility filtering, versioned plans, capacity reservations, expiry, and exact workload binding.

## What is not claimed

- No persistent cluster inventory or scheduler dispatch loop.
- No worker installation, remote execution service, or production machine attestation.
- No hardware/RF adapter is enabled by this repository.
- No production authorization keys or credentials are included.
- No claim that a simulated test proves real hardware behavior.
- The `mission-demo` binary runs the complete MEP lifecycle with a fixed test-only demo key, in-process fake status authority, and a no-op adapter, durable replay journal, and signed receipt journal. It is a local integration exercise only; it is not a production Phonecian connection or hardware executor.

The mission host preflights the already-open receipt sink and reserves room for a maximum-sized record before consuming a grant. A later receipt append can still fail after the adapter ran; that is reported as post-execution uncertainty. Never retry an uncertain adapter outcome blindly.

## Project map and preserved work

- [MEP runtime integration guide](docs/MEP_RUNTIME_INTEGRATION.md)
- [Project map and boundaries](docs/PROJECT_MAP.md)
- [Worker placement contract](docs/WORKER_PLACEMENT_V0.1.md)
- [Cross-project integration contract](docs/CROSS_PROJECT_INTEGRATION.md)
- [Safety repair notes](docs/EXPERIMENTAL_KERNEL_SAFETY_REPAIR.md)
- [Vision and society documents](docs/vision/README.md)
- [Preserved out-of-scope material](archive/README.md)

The vision documents are retained as design references, not treated as executable policy. The old capability TCP demo is retained separately so it cannot be confused with the MEP runtime.
