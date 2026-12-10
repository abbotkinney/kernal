# Experimental kernel safety repair

## Scope and status
This branch hardens the seed runtime and adds an injectable mission host. It does not port or enable the standalone Claude machine-execution runtime, authenticate Phonecian signatures by itself, persist replay state, supply real hardware adapters, or authorize physical operation.

## Implemented in this branch
- Execution defaults to deny: every permit requires an explicit exact grant; there is no automatic-execution bypass.
- Grant binds executor node, exact machine/resource/operation/parameter digest, adapter identity/version, risk ceiling, exclusive expiry and fencing epoch.
- One-shot grant IDs are consumed before a permit is returned; local revocation/replay checks and backwards clock/epoch rejection.
- Domain-separated, length-prefixed SHA-256 helper for stable typed-record digests.
- Pointer/Echo/Receipt validation binds request, requester, target, pre-state digest, epoch, observer and evidence metadata.
- MissionHost coordinates injected grant authority, Echo provider, adapter, monotonic clock, independent verifier and receipt sink.
- MissionHost checks adapter identity/version and pre-state, consumes a grant before execution, requires independent post-execution verification, and appends a receipt.
- Adapter errors are treated as uncertain; no alternate adapter/fallback is attempted. Receipt-sink failure is explicitly reported as occurring after execution.
- Capability/beacon registries are bounded; duplicate capability IDs and unknown serialized fields are rejected.
- TCP demo frame and cache sizes are bounded; the unauthenticated demo listener is restricted to loopback.
- Regression tests cover gate behavior, digest domain separation, beacon validation, bounded frames and mission orchestration failure paths.

## Audit acceptance matrix

| Audit item | Branch treatment | Remaining boundary |
|---|---|---|
| Unsafe default / automatic live execution | Removed automatic bypass; grants always required | No real hardware entry point exists yet |
| Broad permanent approval | Exact, expiring, single-use grant primitive | Host must verify Supervisor signature, issuer, scope and authoritative revocation |
| Imported ability binds to first same-kind machine | No imported ability executor added | Explicit resource identity/compatibility resolver; ambiguity remains unbound |
| Lease omits target/operation/params/adapter | Execution target binds these fields | Durable grant/lease contract remains Supervisor-owned |
| Fallback after uncertain rollback | MissionHost stops after adapter error; no fallback | Adapter must later expose compensating action and independent rollback verification |
| FNV-1a / ambiguous receipt hashing | Domain-separated length-prefixed SHA-256 helper and receipt digest | Sign receipts and use a durable append-only store |
| Clock rollback / overflow | Backwards clock/epoch rejected; exclusive expiry | Inject trusted monotonic clock and persist epoch/replay state across restart |
| Unauthenticated peer sender / replay | Structural validation only; TCP demo loopback-only | Signed peer envelopes, recipient validation, sequence and durable replay window |
| Unbounded peer messages | Frame/cache limits, bounded registries, strict field limits | Fuzz parser and define protocol-wide caps for each transport |
| Duplicate machine/ability IDs | Duplicate capability IDs rejected | Machine registry must reject duplicate identities when introduced |
| Observation not independent | Distinct verifier identity enforced by MissionHost | Host authenticates verifier identity and evidence source/calibration |
| Restore is not physical rollback | No unsafe restore claims; uncertain state stops fallback | Compensating action + independent physical verification |
| Receipt incomplete / non-durable | Receipt includes grant, target, adapter, before/after and evidence digests | Signature, durable append, idempotency and restart recovery |
| Ability codec weak/ambiguous | No imported ability codec added | Versioned canonical codec, duplicate-field rejection, strict bounds and fuzzing |
| MEP lifecycle unclear | Pointer/Echo/Execute/Verify/Receipt host orchestration added | Concrete adapter and integration tests remain |

## Ownership and integration contract
- Kernel owns lifecycle orchestration and local capability matching; it is not identity or grant authority.
- Phonecian Supervisor remains authority for registration, grants, leases, capacity and revocation. A `GrantAuthority` implementation must verify signed grants and authoritative revocation before MissionHost execution.
- LWeb resolves resource names/content and integrity; resolution is not authorization.
- RP13/RP13E carry references/framing under versioned profiles; they do not define permission or truth.
- Venice Oracle/SRR stores typed relationship assertions and provenance; an assertion is not proof a capability is live or authorized.
- AIC builds an adapter only from discovered and tested native interfaces; it cannot invent missing hardware.
- Imported descriptions remain untrusted data until validated and locally tested. No arbitrary downloaded code execution is introduced.

## MissionHost contract
The host requires explicit implementations of `GrantAuthority`, `EchoProvider`, `MachineAdapter`, `IndependentVerifier`, `MonotonicClock`, and `ReceiptSink`. There is no permissive default implementation. A real deployment must authenticate each provider and persist grant consumption/receipt state. An adapter failure may have partially changed physical state; the host stops and reports uncertainty rather than trying another adapter.

## Verification
CI is configured for `cargo fmt --all -- --check`, `cargo test --all-targets`, and Clippy with warnings denied. No passing test result is claimed until GitHub Actions completes with usable logs. No hardware test, production Supervisor integration, cross-runtime RP13E conformance, or deployment is included.
