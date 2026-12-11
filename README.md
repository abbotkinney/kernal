# Venice Kernel

A small, testable seed runtime for discoverable machine capabilities.

## Implemented: seed runtime + first two-process mission

- Per-process runtime instance labels (diagnostic identifiers, not cryptographic identities).
- Validated capability registry with duplicate rejection.
- Capability-description beacons.
- A bounded TCP request/response demonstration on the loopback interface.
- A provider advertises `math.multiply`; a separate client process discovers it and requests `7 × 8`.
- The client persists the provider's capability description as JSON data and a third process verifies the cache after the provider exits.
- Unit and integration tests.

Run the demo in two terminals:

```sh
cargo run -- serve 127.0.0.1:7878
cargo run -- discover 127.0.0.1:7878 ./peer-cache.json
```

Run tests:

```sh
cargo fmt --all
cargo test --all-targets
```

## Boundaries

This is a local proof of transport and capability discovery, not a production mesh:
- TCP demo is intended for loopback/local development; it has no authentication, encryption, or authorization.
- Instance labels are not cryptographic identities.
- Cache persistence stores descriptions only; it does not store or execute downloaded code.
- The demo exposes one fixed calculator operation. It does not execute arbitrary acquired capabilities.
- No proof of remote reachability, trust, or permission is inferred from a beacon.

## Integration boundaries

- **LWeb**: resource naming, resolution, integrity, and content acquisition.
- **RP13**: compact reference/message framing.
- **RP13E**: applicable extended admission/security profiles, only after conformance is verified.
- **Venice Oracle**: typed assertions, relationships, reverse lookup, and provenance.
- **Phonecian Supervisor**: registration, grants, leases, capacity, audit, and revocation.

These remain separate systems connected through adapters. The kernel must not duplicate their authoritative responsibilities.


## Worker placement

The worker placement contract and lifecycle are documented in [docs/WORKER_PLACEMENT_V0.1.md](docs/WORKER_PLACEMENT_V0.1.md), with an illustrative unassigned record at [examples/worker-placement.example.json](examples/worker-placement.example.json). The Rust `worker_placement` module now provides a bounded in-memory registry, verified Oscar interview admission, versioned lifecycle transitions, explainable eligibility filtering, deterministic candidate plans, capacity reservations/expiry, exact workload binding and a Phonecian assignment-verifier boundary.

This is a local placement foundation, not a persistent cluster scheduler. It does not discover real machines, install workers, dispatch jobs, or verify Phonecian signatures itself; those are integration responsibilities.
