# Experimental kernel safety repair

## Scope
This branch adds a small, independently testable execution gate to the seed runtime. It does not replace the seed runtime, operate physical adapters, or authenticate Supervisor credentials. The host must authenticate grants and check revocation before presenting them to this gate.

## Implemented
- Default-deny execution authorization; automatic execution is off by default.
- Exact binding to node, machine, resource pointer, operation, and parameter digest.
- Single-use grant IDs, expiry, revocation, and fencing-epoch checks.
- Backwards local tick rejection.
- Six unit tests cover default deny, exact binding, replay, revocation, expiry, subject mismatch, stale epochs, automatic opt-in/risk ceiling, and clock rollback.

## Remaining before hardware use
1. Integrate a signed Phonecian Supervisor grant and authoritative revocation contract.
2. Bind grant and target to MEP Pointer/Echo/Execute/Verify/Receipt and consume atomically.
3. Replace caller time with a monotonic clock abstraction.
4. Add cryptographic canonical parameter digests and adapter identity/version.
5. Require independent observation and explicit uncertain-state handling after rollback failure.
6. Authenticate peer packages, bound message sizes, and reject ambiguous imports.

## Audit traceability
| Audit concern | Branch response | Remaining acceptance criterion |
|---|---|---|
| Unapproved live execution | Default-deny ExecutionGate | Integrate at every machine execution entry point |
| Broad/permanent approval | Scoped single-use grant primitive | Supervisor signature, exact scope and revocation |
| Target substitution | Exact ExecutionTarget equality | Adapter-level target identity test |
| Replay | Consumed grant IDs | Durable replay protection across restart |
| Expiry/epoch | Expiry and fencing checks | Supervisor epoch synchronization |
| Clock rollback | Backwards tick rejected | Monotonic clock implementation |
| Weak hash/provenance | Not claimed solved | SHA-256 canonical records and signatures |
| Uncertain rollback/fallback | Not changed in seed runtime | Candidate must stop fallback on uncertain rollback |
| Ambiguous imported binding | Not changed in seed runtime | Unique target or explicit mapping |

## Verification
CI should run cargo fmt --all -- --check and cargo test --all-targets. No physical-device test is part of this branch. Passing unit tests do not grant permission to operate hardware.
