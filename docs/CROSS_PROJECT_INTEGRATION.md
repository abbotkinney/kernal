# Venice Kernel cross-project integration contract

**Status:** experimental integration foundation; not a production-connected mesh. The owning repositories remain authoritative for their own formats and policy.

## Ownership

| Project | Owns | Kernel integration |
|---|---|---|
| Phonecian Supervisor | worker identity mapping, explicit resource grants, leases, execution profiles, signed low-risk grants, revocation and fencing | `PhonecianGrantAuthority` verifies Ed25519 payloads and checks live grant status over HTTPS |
| LWeb | `lweb://` resource names, manifest/schema version, generation-safe handles, CID and publisher verification | Rust resolver crate + loopback `lwebd`; Kernel `LWebHttpClient` returns a verified descriptor, not permission |
| RP13 | exact 13-byte v1 reverse-pointer framing and receiver-local state IDs | Kernel `LocalRp13Adapter` maps mode-0x2 state IDs through a receiver-local registry; Python/JS shared vectors |
| RP13E | versioned extended profiles and local action schema | Kernel `LocalRp13eAdapter` parses profile-selected intent; Python/JS/C99 share conformance vectors; no action execution |
| Venice Oracle / SRR | typed assertions, subject/object/predicate indexes, provenance and lifecycle history | SQLite-backed append-only SRR + loopback read-only API; Kernel `SrrHttpClient` queries all three indexes |
| Kernel | local capability inventory, adapter lifecycle, MEP execution orchestration, verification and receipts | composes the above without absorbing their authority |

## Signed Phonecian grant contract

The Supervisor signs compact JSON with Ed25519. The payload field order is fixed and shared by the Worker and Rust serde struct:

1. `grant_id`
2. `issuer` (must be `phonecian-supervisor`)
3. `subject_node`
4. `target` (`machine_id`, `resource`, `operation`, `parameters_digest`, `adapter_id`, `adapter_version`)
5. `risk_ceiling`
6. `expires_at` (Unix seconds; exclusive)
7. `fencing_epoch`
8. `lease_id`
9. `worker_id`

The envelope contains `key_id`, `payload`, and base64url `signature`. Both sides serialize the payload in declared/insertion order with no whitespace. The current Worker restricts IDs and operation strings to ASCII to avoid cross-language JSON canonicalization ambiguity. A shared Node-generated Ed25519 fixture is verified by both the Node test and Rust verifier.

### Supervisor setup

See Phonecian Bridge `ops/supervisor/README.md`. Existing installations must apply `ops/supervisor/migrations/0002_execution_grants.sql`; fresh installations use the expanded `schema.sql`. The feature is disabled by default.

Provision an Ed25519 keypair outside the repository. For OpenSSL on a Unix-like host:

```sh
openssl genpkey -algorithm ED25519 -out phonecian-ed25519-private.pem
openssl pkey -in phonecian-ed25519-private.pem -outform DER | base64 -w0
openssl pkey -in phonecian-ed25519-private.pem -pubout -outform DER | tail -c 32 | base64 -w0
```

Set the first base64 value as Worker secret `PHONECIAN_SUPERVISOR_ED25519_PKCS8`; set the second as `PHONECIAN_SUPERVISOR_ED25519_PUBLIC_KEY`; set a stable `PHONECIAN_SUPERVISOR_ED25519_KEY_ID`. Never commit the private key. The Worker checks that the configured public/private pair matches before issuing a grant.

The operator must register the worker, resource, telemetry-node binding, existing `compute:run` grant, active lease, and exact low-risk execution profile. The node ID is derived from the operator-bound mapping; that mapping is not hardware attestation. Version 0.1 issues only `low` risk grants. Medium/high risk and physical actuator operations remain disabled.

### Kernel host construction

A runtime supplies the public keyring and worker token:

```rust,ignore
let status = SupervisorHttpStatusClient::new(
    "https://supervisor.example",
    worker_token,
)?;
let authority = PhonecianGrantAuthority::new(public_keyring, status);
let replay = FileGrantReplayStore::open("/var/lib/venice/grants.log")?;
let mut receipts = FileReceiptSink::open(
    "/var/lib/venice/receipts.jsonl",
    "kernel-node-01",
    receipt_signing_key,
)?;
```

Use `keyring_from_public_keys` / `decode_supervisor_public_key` for the published key, and `SupervisorHttpStatusClient::new` for live status. The host then calls `MissionHost::run` with a signed grant, the exact Pointer, a machine adapter, an independent verifier, a monotonic clock, the replay store and receipt sink. Immediately before execution, Phonecian atomically consumes the grant after rechecking lease, node binding, profile, policy and fencing epoch; the local replay journal adds a second barrier. Supervisor status is checked before preflight and again immediately before the execution permit. A revoked, expired, released, disabled or superseded grant is rejected.

## Durable local evidence

- `FileGrantReplayStore` appends and fsyncs each consumed grant ID before execution. It uses a create-new lock file and permits one process per journal. A stale lock after a crash fails closed and requires operator inspection.
- `FileReceiptSink` writes signed, append-only JSONL receipts and fsyncs before returning success. It verifies record digests and signatures on reopen and is idempotent by request ID.
- A receipt-sink failure occurs after machine execution and is reported as such; it cannot undo the machine action.
- Receipt signing keys and Supervisor worker tokens must be stored outside source control in an appropriate secret store.

## Resource discovery and semantic lookup

LWeb resolves an exact local reference and validates publisher signature, freshness, generation and content CID. Its `lwebd` API binds to loopback; Kernel uses `LWebHttpClient` (optionally with a bearer token behind a TLS proxy). SRR provides three derived lookup directions: subject → outgoing assertions, object → incoming assertions, and predicate → matching pairs. The SQLite registry stores immutable assertion rows and append-only lifecycle events; its read-only API binds to loopback and Kernel uses `SrrHttpClient`. Its canonical assertion/provenance log is distinct from its rebuildable indexes.

A resolved LWeb resource plus an SRR relationship creates only a `CapabilityCandidate` with evidence class `reported-relationship`. It does not set the resource to healthy, reachable, tested, trusted or authorized. Kernel must probe and test a native interface before activation; Phonecian still authorizes execution separately.

## RP13 and RP13E semantics

- RP13 mode-0x2 retains its exact 13-byte format. `rev_ptr` resolves an anchor; `state_id` resolves a receiver-local state dictionary entry. Kernel's `LocalRp13Adapter` does not reinterpret either as an operation or grant. Shared Python/JavaScript vectors are consumed by Rust tests.
- RP13E `anycast-action-v1` is selected by the locally provisioned `(tpl_id, btn_id)` schema. `opaque-arg-v1` preserves all eight argument bytes. Kernel, Python, JavaScript and C99 adapters consume shared vectors; Anycast parsing and routing do not execute a handler or confer Kernel authority.
- The 19-byte RP13E outer envelope and cross-runtime RP13E conformance are not implemented by these adapters.

## MEP order and fail-closed behavior

1. Validate Pointer and adapter identity/version.
2. Verify Supervisor signature, exact payload and live status.
3. Resolve Echo and check target/pre-state.
4. Recheck Supervisor status and fencing epoch.
5. Fsync one-shot grant consumption.
6. Authorize exact target/risk/epoch in the local gate.
7. Execute one adapter only.
8. Obtain independent post-state verification.
9. Sign and fsync the receipt.

Any uncertain adapter failure stops; no automatic fallback or assumed rollback occurs. A successful lookup, SRR assertion, signed advertisement, lease, or receipt is never substituted for the other evidence classes.

## Ability packages and explicit binding

Kernel now has a strict signed JSON ability package codec. Packages are data-only descriptors; unknown/duplicate fields, oversized packages and invalid signatures are rejected. Import creates an unbound candidate. The operator/runtime must explicitly bind an exact machine/resource/operation/adapter version, run local tests with a full SHA-256 evidence digest, and then activate. Activation is not execution permission; Phonecian grants remain mandatory.

Phonecian's existing `DurableAuthenticatedDiscovery` verifies Ed25519 advertisements and persists per-origin sequence high-water marks before publishing staged cache changes. The Kernel adapter contract consumes only verified peer records; it does not infer physical adjacency from gossip.

A simulated two-node integration test now exercises Node A → Phonecian-signed grant → Node B execution → independent Node C verification, then restarts Node B and proves the same grant cannot execute twice. This is a software simulation, not a physical-node test.

## Verification and remaining gates

CI is configured for Kernel formatting/tests/Clippy; LWeb Rust tests/Clippy; Oracle SRR and Web4 adapter tests; RP13 v1 Python tests; RP13E profile adapter and table-demo tests; Phonecian workspace tests, Supervisor TypeScript typecheck and D1 schema tests.

Still required before a production-connected mesh:
- All GitHub CI workflows must complete with usable logs and passing results; no pass is claimed until observed.
- Deploy the Supervisor migration and configure real keys/worker bindings under operator control.
- Wire the Phonecian peer-discovery contract to the chosen runtime transport and identity provider.
- Bind a real independent verifier and a tested machine adapter; no real hardware adapter is included.
- Perform two-physical-node replay, revocation, fencing, failure-recovery and transport conformance tests.
- Verify storage permissions, backup/recovery, stale-lock recovery and signer-key rotation.
- Configure TLS reverse proxies and bearer authentication for any non-loopback LWeb/SRR exposure.

No service deployment, D1 migration, physical machine operation, or production authorization is performed by this branch.


The Kernel AIC discovery implementation is `AdaptiveInterfaceConstructor` in `src/adapters.rs`: it performs a bounded SRR subject lookup, filters the requested predicate, resolves only LWeb object URIs, enforces an optional schema-version requirement, and returns reported-relationship candidates. Actual adapter binding/testing/activation remains a separate local workflow.


## Risk classification

MissionHost does not accept a caller-supplied risk label. It requires a local `RiskAssessor` for the exact adapter ID and native operation. The `StaticOperationRiskTable` fails closed when no classification exists, and the assessed risk must fit inside the signed Phonecian grant ceiling before the Supervisor consumes the grant. This prevents an untrusted request or a machine's self-declared risk from downgrading an operation.
