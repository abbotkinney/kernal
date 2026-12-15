# Project map: what is runtime, what is reference

This file is the source-of-truth map for the consolidated `main` tree. It deliberately distinguishes executable code from proposals and simulations.

## Keep in the runtime

| Path | Keep because | Actual boundary |
|---|---|---|
| `src/lib.rs` | Node identity label, bounded capability registry, peer-description cache | Labels are not cryptographic identities; beacons are not authorization |
| `src/mep.rs`, `src/mission.rs` | Pointer/Echo/Execute/Verify/Receipt data model and injected mission orchestration | Requires concrete adapter, authority, verifier, clock, replay store, and receipt sink |
| `src/bin/mission-demo.rs` | Runnable end-to-end MEP dry run with signed demo grant and durable journals | Ephemeral demo authority and no-op adapter only; no hardware or production Supervisor |
| `src/execution_gate.rs` | Default-deny exact-target gate | Does not verify signatures or operate hardware |
| `src/phonecian.rs` | Phonecian Ed25519 grant and live-status verification boundary | Supervisor remains sole grant/lease/revocation authority |
| `src/replay_store.rs`, `src/receipt_store.rs` | Durable one-shot replay protection and signed receipt journal | Local journals are not a distributed consensus system |
| `src/ability_package.rs` | Strict signed data-only package and explicit binding checks | Does not load arbitrary executable code |
| `src/adapters.rs` | Typed LWeb, RP13, RP13E, and Oracle/SRR interfaces | Does not replace the owning project's registry, wire format, or authority |
| `src/worker_placement.rs` | Bounded in-memory worker inventory and deterministic placement planning | No persistent inventory, remote dispatch, installer, or live machine assignment |
| `tests/` | Regression and simulated multi-process fixtures | Passing simulations do not establish production or hardware readiness |

## Keep as supporting contracts

- `docs/CROSS_PROJECT_INTEGRATION.md`: ownership and integration contracts.
- `docs/WORKER_PLACEMENT_V0.1.md`: worker placement model and lifecycle.
- `docs/EXPERIMENTAL_KERNEL_SAFETY_REPAIR.md`: rationale and limitations of the fail-closed safety layer.

## Preserve as non-runtime design material

The following are retained under `docs/vision/`. They may inform later product work, but they do not define executable opcodes, permissions, or runtime behavior:

- Constitution and identity/lineage principles.
- Economy/prudence and token motivation model.
- School, Bus Stop, Sleep, and federation concepts.
- Semantic dictionary.
- Table scheme, standing, epochs, and simulation contract.
- Scripture corpus manifest and its comparative-study references.

The HTML fast-forward life game is retained under `archive/simulations/` and is explicitly not a live runtime.

## Park outside this task

The CHIRP dictionary integration plan is preserved under `archive/out-of-scope/`. This Kernel consolidation does not implement a CHIRP dictionary UI, recover chirp research, connect an LLM, or change Sigma/Dechirping/Oscar responsibilities.

## Retained seed demo

The original loopback TCP capability-discovery demo is moved to `src/bin/seed-demo.rs`. It remains a small transport exercise, not the Kernel's MEP execution engine. `src/bin/mission-demo.rs` drives the actual MEP coordinator through a no-op adapter and durable journals. The default `venice-kernel status` command reports what is actually present and what remains disabled.

## Safe integration order

1. Keep the library execution path default-deny.
2. Test the complete MEP lifecycle with deterministic fake adapters and fixed grant fixtures.
3. Add one concrete non-hardware adapter and prove exact target binding, replay rejection, independent verification, and receipt durability.
4. Connect live Phonecian status and worker assignment only after contract fixtures match the Supervisor.
5. Add persistence/dispatch only after the single-node lifecycle is proven.
6. Keep physical/RF operations disabled until separately reviewed and explicitly authorized.

Do not turn a proposal, fixture, beacon, simulation, or successful unit test into a claim of production readiness.
