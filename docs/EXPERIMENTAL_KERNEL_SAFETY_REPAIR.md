# Experimental kernel safety repair

## Scope and status
This branch hardens the seed runtime's authorization boundary and adds protocol validation types. It does not port or enable the standalone Claude machine-execution runtime, authenticate Phonecian signatures, persist replay state, integrate hardware adapters, or authorize physical operation.

## Implemented in this branch
- Execution defaults to deny: every permit requires a grant; no automatic-execution bypass.
- Grant binds node, exact machine/resource/operation/parameter digest, adapter identity/version, risk ceiling, exclusive expiry and fencing epoch.
- One-shot grant IDs are consumed before a permit is returned; local revocation and replay checks.
- Backwards clock and fencing-epoch changes are rejected.
- Pointer/Echo validation binds request, target, pre-state digest and epoch; Echo requires a distinct observer ID and evidence metadata.
- Receipt construction requires a grant ID and passing verification evidence and records adapter/version and before/after digests.
- Tests cover default deny, malformed targets, adapter substitution, expiry, risk, epoch rollback, replay, revocation, Echo mismatch/observer separation and failed verification.
- CI formatting is check-only, followed by tests and Clippy.

## Audit acceptance matrix

| Audit item | Branch treatment | Remaining boundary |
|---|---|---|
| Unsafe default / automatic live execution | Removed automatic bypass; grants always required | Integrate at every real execution entry point |
| Broad permanent approval | Exact, expiring, single-use grant primitive | Verify Supervisor signature, issuer, scope and authoritative revocation |
| Imported ability binds to first same-kind machine | No import/binding code added to seed | Explicit resource identity/compatibility resolver; ambiguity remains unbound |
| Lease omits target/operation/params/adapter | Execution target binds these fields | Durable grant/lease contract owned by Supervisor |
| Fallback after uncertain rollback | No machine executor exists in seed | When porting executor, prohibit fallback unless rollback independently verified clean |
| FNV-1a / ambiguous receipt hashing | No security digest claimed here | Canonical serialization + SHA-256 + signatures before signed receipts |
| Clock rollback / overflow | Monotonic input checks; exclusive expiry | Trusted monotonic clock and persisted epoch across restart |
| Unauthenticated peer sender / replay | Not changed in beacon transport | Signed envelopes, recipient validation, sequence and replay window |
| Unbounded peer messages | Not changed in transport | Frame/body/field caps before decode |
| Duplicate machine/ability IDs | Capability registry rejects duplicate capability IDs | Machine registry must reject duplicate identities when introduced |
| Observation not independent | Echo/verification metadata requires distinct observer ID | Host authenticates evidence and establishes observer independence |
| Restore is not physical rollback | No rollback claims added | Compensating action + independent physical verification; uncertain state stops fallback |
| Receipt incomplete / non-durable | Receipt metadata includes grant, target, adapter, before/after and evidence | Sign and append durably in audit log |
| Ability codec weak/ambiguous | No imported ability codec added | Versioned canonical codec, duplicate-field rejection, strict bounds and fuzzing |
| MEP lifecycle unclear | Pointer/Echo/Receipt validation primitives added | Adapter host enforces Execute/Verify transition and durable receipt atomically |

## Ownership and integration contract
- Kernel owns lifecycle orchestration and local capability matching; it is not identity or grant authority.
- Phonecian Supervisor remains authority for registration, grants, leases, capacity and revocation.
- LWeb resolves resource names/content and integrity; resolution is not authorization.
- RP13/RP13E carry references/framing under versioned profiles; they do not define permission or truth.
- Venice Oracle/SRR stores typed relationship assertions and provenance; an assertion is not proof a capability is live or authorized.
- AIC builds an adapter only from discovered and tested native interfaces; it cannot invent missing hardware.
- Imported descriptions remain untrusted data until validated and locally tested. No arbitrary downloaded code execution is introduced.

## Verification
CI runs `cargo fmt --all -- --check`, `cargo test --all-targets`, and Clippy with warnings denied. No hardware, Supervisor integration, cross-runtime RP13E conformance, or deployment test is included.
