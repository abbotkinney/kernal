# Venice Kernel Worker Placement Contract v0.1

**Status:** proposed contract and operator workflow; not a live scheduler or inventory of real machines.

## Purpose

Describe where worker processes belong, what they may do, what resources they require, and how an assignment becomes authorized. A worker is a process/service role; a machine is the host or node that provides compute, storage, transport, or a native interface. Do not conflate a worker role with a machine identity.

The Kernel owns local inventory, candidate scoring, placement plans, lifecycle orchestration, and execution receipts. It does not own identity, grants, semantic truth, resource resolution, or wire-format authority.

## Ownership boundaries

| Concern | Authority | Kernel responsibility |
|---|---|---|
| Worker identity, grants, leases, capacity, revocation and fencing | Phonecian Supervisor | Request/check/consume scoped grants; never mint authority |
| Capability relationships, provenance and reverse lookup | Venice Oracle / SRR | Query assertions as candidate evidence, not truth or permission |
| Resource names, publisher integrity, content resolution | LWeb | Resolve exact resource references; do not duplicate its registry |
| Compact reference framing | RP13 | Decode receiver-local references; never treat a pointer as an operation or grant |
| Extended profile/admission framing | RP13E | Consume only locally selected, conformant profiles |
| Discovery/interview and resource assessment | Oscar / RIRS | Supply evidence and test results; Kernel consumes typed results |
| Placement, local lifecycle and mission orchestration | Venice Kernel | Select candidate host, produce plan, dispatch only after authorization, collect receipts |

## Worker roles and default placement

| Role | Default placement | Why |
|---|---|---|
| Native resource worker | On the machine that owns the resource or a directly attached controller | Lowest-latency access to the real interface; avoids pretending a remote facade is the native device |
| Transport/gateway adapter | At the transport boundary or gateway | Keeps radio/network framing near the link and reusable across workers |
| Discovery probe | On each node, with read-only local access | Reports actual local inventory without central polling assumptions |
| Interview/test runner | Near the candidate resource; results sent to Oscar | Tests the real interface and captures evidence |
| Registry/query client | Near the service consumer; queries Oracle/SRR | Avoids copying semantic authority into each node |
| Supervisor client | With the worker host/runtime | Checks identity, lease, grant, fencing and revocation before work |
| Mission coordinator | Kernel host or designated coordinator node | Coordinates without owning every native operation |
| Independent verifier | A separate failure/trust domain from the executor where practical | Reduces self-attestation; verifier identity and independence must be recorded |
| Receipt writer | At the execution host, with durable append-only storage | Preserves local outcome evidence even when the coordinator disconnects |

These are placement defaults, not fixed machine assignments. If a role must be remote, its transport, latency, failure, authentication and resource-access assumptions must be explicit.

## Lifecycle and admission states

- discovered: a beacon or inventory report was received. Untrusted, unverified, and not schedulable.
- interviewed: Oscar has produced bounded capability/resource evidence.
- eligible: required evidence, interface tests, dependency checks, health and policy checks pass for a specific workload class.
- planned: Kernel has produced a candidate placement plan. No lease or execution permission is implied.
- assigned: Phonecian has registered the worker/resource binding and issued a live, scoped lease/grant for the exact target.
- running: the worker is executing within the assignment and lease.
- draining: no new work; finish or safely stop in-flight work according to the adapter contract.
- unavailable: health/heartbeat/dependency condition failed; do not dispatch new work.
- revoked: Supervisor revoked or fenced the assignment. Reject further execution.
- retired: inventory record retained for audit, no longer eligible.

State transitions must be explicit and auditable. A beacon, SRR assertion, cached description, successful ping, or placement score cannot promote a worker to eligible or assigned by itself.

## Placement decision

For each workload, Kernel evaluates only candidates that satisfy all hard constraints:

1. Exact machine/resource/operation/adapter version exists in the local inventory.
2. Required dependencies are present and eligible.
3. Resource is reachable through the declared interface and a bounded probe succeeds.
4. Capacity reservation is available; capacity is not inferred from advertised totals alone.
5. Worker health and evidence freshness meet the workload policy.
6. Risk classification is local and known; unknown operations fail closed.
7. Required trust domain, locality, latency and verifier-separation constraints are met.
8. Phonecian confirms the worker identity, resource binding, active lease, fencing epoch and grant scope.

Only then may Kernel rank candidates. Ranking is deterministic for a fixed inventory snapshot and policy version. Suggested score inputs: locality/latency, remaining reserved capacity, health, evidence freshness, dependency locality, and cost. Scores never override a failed hard constraint or Supervisor denial.

## Minimal record shape

A placement record contains:

- worker_id, worker_type, machine_id, node_id
- role_version, adapter_id, adapter_version
- resources[]: exact resource IDs and native interface references
- operations[]: operation IDs, input/output schema digests and local risk classifications
- dependencies[]: required worker/resource/version constraints
- capacity: total, reserved, available and units, with observation timestamp/source
- network: transport and locality labels; never use a human-readable location as identity
- evidence[]: issuer, evidence type, digest, observed_at, expires_at, verification state
- health: state, last_seen, probe result and freshness window
- lifecycle: state, state_version and transition timestamp
- assignment: lease_id, grant_id, fencing_epoch, exact target and expiry; null before assignment
- verifier_policy: required independence domain and verifier role
- provenance: source system and immutable record references

Do not store private keys, bearer tokens, signing secrets, or raw credentials in inventory records.

## Example: role placement topology

```text
                    Venice Kernel coordinator
                              |
                 placement plan / mission graph
                              |
                 Phonecian authorization gate
                              |
       +----------------------+----------------------+
       |                      |                      |
   Node A                  Gateway B              Node C
 discovery +              transport              independent
 native worker            adapter                verifier
 resource access          RP13/RP13E             receipt check
       |                      |
       +---------- LWeb / Oracle SRR -------------+
                  resource + relationship lookup

Oscar interviews candidates and records evidence.
Phonecian owns identity, leases, grants, fencing and revocation.
Kernel owns candidate placement and execution orchestration.
```

## Example record (illustrative only)

```json
{
  "schema": "venice.worker-placement",
  "schema_version": "0.1.0",
  "worker_id": "worker.example.native-sensor",
  "worker_type": "native-resource",
  "machine_id": "machine.example.node-a",
  "node_id": "phonecian-bound-node-id",
  "role_version": "1.0.0",
  "adapter": {"id": "adapter.example.sensor", "version": "1.0.0"},
  "resources": [{"resource_id": "resource.example.sensor-1", "interface": "native.local"}],
  "operations": [{"id": "sensor.read", "schema_digest": "sha256:REPLACE_WITH_REAL_DIGEST", "risk": "low"}],
  "dependencies": [],
  "capacity": {"total": 1, "reserved": 0, "available": 1, "unit": "worker-slot", "observed_at": "REPLACE_WITH_TIMESTAMP"},
  "network": {"transport": "local", "failure_domain": "node-a"},
  "evidence": [],
  "health": {"state": "unknown", "last_seen": null, "probe": "not-run"},
  "lifecycle": {"state": "discovered", "state_version": 1},
  "assignment": null,
  "verifier_policy": {"required": true, "separate_failure_domain": true},
  "provenance": {"source": "local-discovery", "record_ref": null}
}
```

The example is deliberately unassigned and unverified. Placeholder identifiers and timestamps must be replaced by measured, issuer-bound values. It is not a real machine inventory.

## First implementation sequence

1. Add typed Rust structs/enums with strict deserialization and bounded collections.
2. Add an in-memory inventory with duplicate-ID rejection and versioned state transitions.
3. Add candidate filtering that returns explanations for rejection; do not implement speculative scoring before hard constraints.
4. Add placement-plan output only; no dispatch.
5. Add Phonecian lease/grant binding and atomic consume as the only transition to assigned.
6. Add capacity reservation/release, heartbeat expiry, draining and revocation.
7. Add deterministic simulated two-node tests for stale evidence, missing dependencies, over-capacity, wrong target, expired lease, fencing, duplicate assignment and verifier separation.
8. Add persistent storage only after the state model and recovery semantics are tested.

## Safety invariants

- Discovery is not trust; trust is not authorization; authorization is not proof of execution.
- No worker can self-assign, self-upgrade its risk classification, or choose a broader target than its grant.
- No dispatch without a current Supervisor grant bound to exact worker, machine, resource, operation, adapter version and parameters digest.
- A stale heartbeat or expired evidence makes a candidate unavailable for new work.
- Revocation/fencing wins over cached state.
- A verifier must not share the executor's process identity; stronger independence is required by policy for high-impact operations.
- A failed or uncertain operation is not automatically retried on another machine unless the operation is explicitly declared idempotent and a new grant is issued.
- Placement plans and rejection reasons are auditable; plans are not execution receipts.

## Explicit non-goals for v0.1

No live cluster scheduler, remote worker installation, arbitrary code download/execution, automatic failover, geographic placement, physical device operation, or production inventory is implemented by this document.


## Rust implementation status

The Kernel now has an in-memory implementation in `src/worker_placement.rs`:

- Bounded worker inventory with duplicate-ID rejection and strict record validation.
- Registration begins in `discovered`; workers must pass a verified Oscar interview before `interviewed`, then an explicit versioned transition to `eligible`.
- Candidate plans reject stale heartbeat/evidence, unhealthy probes, missing resources/operations, adapter mismatches, risk ceilings, unavailable dependencies, locality mismatches, missing independent-verifier policy and exhausted capacity. Rejection reasons are returned per worker.
- Plans are tied to an inventory version and exact resource, operation, adapter and parameter digest. Stale plans cannot reserve capacity.
- Reservations account for capacity and can be released or expired.
- Assignment requires a matching reservation and an injected `AssignmentAuthorizer`; the production implementation must verify Phonecian's signature and authoritative live lease/grant status. The Kernel does not mint or infer permission.
- Assignment/running states cannot be entered through generic lifecycle transitions. Capacity is released when an assigned worker reaches `retired`.

The registry is currently in-memory only. It is not a live machine inventory, persistent scheduler, remote installer, or dispatch engine. Oscar evidence verification and Phonecian assignment verification are explicit adapter interfaces; test doubles are not production verifiers.
