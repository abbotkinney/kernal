# CHIRP Dictionary Integration Contract

**Status:** integration boundary for review; not a deployed runtime integration.
**Repository:** `abbotkinney/kernal` (repository spelling is intentional).

## Purpose

Venice Kernel is the later job-placement and execution environment for verified CHIRP work. It is not the CHIRP dictionary, not the human-facing mediator, not the evidence evaluator, and not the permission authority. This contract connects those owners without duplicating them.

## Ownership

| Project | Canonical responsibility | Kernel relationship |
|---|---|---|
| Sigma | One human-facing conversation, task mediation, specialist routing, audit trail | Submits bounded task intents and receives one coherent result |
| Dechirping | Credited CHIRP dictionary, 50-candidate research ledger, experiments, captures, evidence | Supplies versioned candidate/profile references and evidence digests |
| Ghost-SDR / CHIRP OS | Symbol tables, semantic adapters, deterministic CHIRP interchange, synthetic codec and lab tools | Supplies supported deterministic interpretation/encoding capabilities |
| RTT-Ping | Receive-only IQ capture, authenticated frame decoder/encoder, PHY experiments | Supplies signal/PHY capabilities with explicit profile and key requirements |
| Oscar | Evidence quality, resource interviews, eligibility assessment, RIRS records | Evaluates candidate evidence and worker eligibility; does not grant execution permission |
| Phonecian Supervisor | Identity mapping, authorization, grants, leases, revocation, fencing | Sole authority for assignment and privileged execution |
| Venice Kernel | Bounded jobs, worker placement, lifecycle, execution receipts | Places and runs only work admitted by the upstream owners |

## Dictionary lifecycle

1. **Discover:** Sigma or a researcher proposes a candidate. A model may assist with extraction, aliases, and hypotheses, but its output is unverified.
2. **Attribute:** Dechirping records creator/contributor, source, citation, publisher, license, and attribution status. Unknown attribution remains explicitly unknown.
3. **Experiment:** Dechirping preserves the candidate, raw capture or deterministic synthetic source, parameters, decoder revision, conditions, hashes, and results. Unverified candidates remain eligible.
4. **Normalize:** Ghost-SDR maps supported profiles into a typed semantic representation. It must not invent missing wire layouts or reinterpret an unknown profile as a known one.
5. **Evaluate:** Oscar checks provenance, schema, evidence references, digest consistency, test coverage, and the scope of any verification claim. Oscar returns an explainable eligibility decision.
6. **Authorize:** Phonecian Supervisor checks identity, policy, resource grant, lease, replay protection, and operation-specific authority. Oscar's OK is not an authorization token.
7. **Place and execute:** Kernel chooses an eligible worker using a versioned plan and exact workload binding. The worker executes only the authorized operation.
8. **Verify and receipt:** The result is checked against the declared output contract and recorded with source digests, profile/schema versions, worker identity, lease/fencing epoch, and result digest.

## Evidence and status rules

- Attribution and verification are independent dimensions.
- Documented does not mean reproduced; reproduced does not mean physically validated on every medium.
- Synthetic fixtures, known captures, unknown captures, and derived signals remain distinct evidence classes.
- A verification claim is scoped to exact parameters, profile version, test conditions, and evidence.
- Failed experiments remain in history; a failure only refutes the tested hypothesis under those conditions.
- Unverified complex chirps are not deleted, hidden, or treated as rejected.
- Model output cannot promote evidence status or supply a missing citation.

## Runtime and wire boundaries

- The dictionary and research records may be stored as structured records, but this contract does not define a new wire format.
- Existing RP13 13-byte framing, RP13E profiles, RTT-Ping 25-byte MAC frame, and other owner-defined formats remain separate and unchanged.
- Deterministic serializers and profile-specific adapters own bytes. LLMs produce typed proposals, never arbitrary radio payloads.
- No unknown or unverified candidate may be transmitted merely because a model can generate a plausible encoding.
- No new opcode, universal CHIRP frame, or cross-project security root is introduced here.

## Kernel execution boundary

Kernel consumes an approved work description containing the exact dictionary entry/profile digest, adapter and version, input digest, output contract, resource budget, risk classification, and required Phonecian grant/lease. The execution receipt binds those exact values to the result.

Pointer -> Echo -> Execute -> Verify -> Receipt (MEP) is the preferred lifecycle: resolve a bounded reference, confirm the target and expected state, execute under a valid lease, verify the result, and append a receipt. A pointer or capability advertisement is not identity, trust, or permission.

## Implementation order

1. Stabilize the Dechirping credited dictionary and its evidence schema.
2. Add an offline Oscar review adapter that validates records and emits separate decision records.
3. Expose Ghost-SDR deterministic adapters and RTT-Ping signal tools through explicit capability descriptors.
4. Let Sigma route human requests through those specialists while retaining a single conversation.
5. Integrate Kernel worker placement only after its runtime PR is compiled and tested and Phonecian authorization is verified.
6. Add a simulated end-to-end mission with fixed fixtures before any hardware or over-the-air validation.

## Current limitation

This document is a contract only. It does not claim that the Dechirping dictionary has been populated with the unrecovered original 50 names, that Oscar has a live connection to Dechirping, that Kernel PRs are merged, or that a production worker scheduler exists.