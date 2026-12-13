//! Conservative worker inventory, eligibility filtering and placement planning.
//!
//! This module does not install workers or authorize execution. Assignment
//! requires an external Phonecian-backed verifier and a matching reservation.

use crate::execution_gate::Risk;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_WORKERS: usize = 4096;
pub const MAX_RESOURCES_PER_WORKER: usize = 128;
pub const MAX_OPERATIONS_PER_WORKER: usize = 128;
pub const MAX_DEPENDENCIES_PER_WORKER: usize = 128;
pub const MAX_EVIDENCE_PER_WORKER: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterRef { pub id: String, pub version: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResourceBinding { pub resource_id: String, pub interface: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationBinding {
    pub id: String,
    pub schema_digest: String,
    pub risk: Risk,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency { pub worker_id: String, pub minimum_role_version: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    pub total: u32,
    pub reserved: u32,
    pub unit: String,
    pub observed_at: u64,
    pub source: String,
}
impl Capacity {
    pub fn available(&self) -> u32 { self.total.saturating_sub(self.reserved) }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthState { Unknown, Healthy, Degraded, Unavailable }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Health {
    pub state: HealthState,
    pub last_seen: Option<u64>,
    pub probe_passed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub issuer: String,
    pub evidence_type: String,
    pub digest: String,
    pub observed_at: u64,
    pub expires_at: u64,
    pub verified: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerState {
    Discovered, Interviewed, Eligible, Planned, Assigned, Running,
    Draining, Unavailable, Revoked, Retired,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lifecycle { pub state: WorkerState, pub state_version: u64, pub changed_at: u64 }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub reservation_id: String,
    pub grant_id: String,
    pub lease_id: String,
    pub fencing_epoch: u64,
    pub expires_at: u64,
    pub resource_id: String,
    pub operation_id: String,
    pub parameters_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifierPolicy {
    pub required: bool,
    pub separate_failure_domain: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkInfo { pub transport: String, pub failure_domain: String, pub locality: String }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance { pub source: String, pub record_ref: Option<String> }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerRecord {
    pub worker_id: String,
    pub worker_type: String,
    pub machine_id: String,
    pub node_id: String,
    pub role_version: String,
    pub adapter: AdapterRef,
    pub resources: Vec<ResourceBinding>,
    pub operations: Vec<OperationBinding>,
    pub dependencies: Vec<Dependency>,
    pub capacity: Capacity,
    pub network: NetworkInfo,
    pub evidence: Vec<Evidence>,
    pub health: Health,
    pub lifecycle: Lifecycle,
    pub assignment: Option<Assignment>,
    pub verifier_policy: VerifierPolicy,
    pub provenance: Provenance,
}
impl WorkerRecord {
    pub fn validate(&self) -> Result<(), PlacementError> {
        for (field, value, max) in [
            ("worker_id", self.worker_id.as_str(), 128usize),
            ("worker_type", self.worker_type.as_str(), 64),
            ("machine_id", self.machine_id.as_str(), 128),
            ("node_id", self.node_id.as_str(), 128),
            ("role_version", self.role_version.as_str(), 64),
            ("adapter.id", self.adapter.id.as_str(), 128),
            ("adapter.version", self.adapter.version.as_str(), 64),
            ("capacity.unit", self.capacity.unit.as_str(), 32),
            ("capacity.source", self.capacity.source.as_str(), 128),
            ("network.transport", self.network.transport.as_str(), 32),
            ("network.failure_domain", self.network.failure_domain.as_str(), 128),
            ("network.locality", self.network.locality.as_str(), 128),
            ("provenance.source", self.provenance.source.as_str(), 128),
        ] {
            if value.trim().is_empty() || value.len() > max {
                return Err(PlacementError::InvalidField(field.to_owned()));
            }
        }
        if self.capacity.reserved != 0 || self.resources.is_empty() || self.resources.len() > MAX_RESOURCES_PER_WORKER
            || self.operations.is_empty() || self.operations.len() > MAX_OPERATIONS_PER_WORKER
            || self.dependencies.len() > MAX_DEPENDENCIES_PER_WORKER
            || self.evidence.len() > MAX_EVIDENCE_PER_WORKER
            || self.capacity.reserved > self.capacity.total
        { return Err(PlacementError::InvalidShape); }

        let mut ids = std::collections::BTreeSet::new();
        for r in &self.resources {
            if r.resource_id.trim().is_empty() || r.resource_id.len() > 128
                || r.interface.trim().is_empty() || r.interface.len() > 128
                || !ids.insert(r.resource_id.as_str()) {
                return Err(PlacementError::InvalidShape);
            }
        }
        ids.clear();
        for op in &self.operations {
            if op.id.trim().is_empty() || op.id.len() > 128
                || !op.schema_digest.starts_with("sha256:")
                || op.schema_digest.len() != 71
                || !op.schema_digest[7..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                || !ids.insert(op.id.as_str()) {
                return Err(PlacementError::InvalidShape);
            }
        }
        for e in &self.evidence {
            if e.issuer.trim().is_empty() || e.evidence_type.trim().is_empty()
                || e.digest.trim().is_empty() || e.expires_at <= e.observed_at {
                return Err(PlacementError::InvalidEvidence);
            }
        }
        if self.assignment.is_some() || matches!(&self.lifecycle.state, WorkerState::Assigned | WorkerState::Running | WorkerState::Draining | WorkerState::Revoked) {
            return Err(PlacementError::InvalidAssignment);
        }
        if let Some(a) = &self.assignment {
            if a.reservation_id.trim().is_empty() || a.grant_id.trim().is_empty()
                || a.lease_id.trim().is_empty() { return Err(PlacementError::InvalidAssignment); }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlacementError {
    InvalidField(String), InvalidShape, InvalidEvidence, InvalidAssignment, EvidenceRejected(String),
    DuplicateWorker(String), RegistryFull, WorkerNotFound(String),
    StaleStateVersion, InvalidTransition, NotEligible, CapacityExhausted,
    ReservationNotFound, ReservationExpired, AssignmentMismatch, SupervisorDenied(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkloadRequest {
    pub workload_id: String,
    pub resource_id: String,
    pub operation_id: String,
    pub adapter: AdapterRef,
    pub parameters_digest: String,
    pub max_risk: Risk,
    pub now: u64,
    pub max_heartbeat_age: u64,
    pub max_evidence_age: u64,
    pub required_locality: Option<String>,
    pub require_independent_verifier: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CandidateRejection { pub worker_id: String, pub reasons: Vec<String> }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacementPlan {
    workload_id: String,
    inventory_version: u64,
    candidates: Vec<String>,
    rejected: Vec<CandidateRejection>,
    resource_id: String,
    operation_id: String,
    adapter: AdapterRef,
    parameters_digest: String,
    request: WorkloadRequest,
}
impl PlacementPlan {
    pub fn workload_id(&self) -> &str { &self.workload_id }
    pub fn inventory_version(&self) -> u64 { self.inventory_version }
    pub fn candidates(&self) -> &[String] { &self.candidates }
    pub fn rejected(&self) -> &[CandidateRejection] { &self.rejected }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapacityReservation {
    pub reservation_id: String,
    pub workload_id: String,
    pub worker_id: String,
    pub expires_at: u64,
    pub resource_id: String,
    pub operation_id: String,
    pub adapter: AdapterRef,
    pub parameters_digest: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupervisorAssignment {
    pub reservation_id: String,
    pub worker_id: String,
    pub machine_id: String,
    pub node_id: String,
    pub resource_id: String,
    pub operation_id: String,
    pub adapter: AdapterRef,
    pub parameters_digest: String,
    pub grant_id: String,
    pub lease_id: String,
    pub fencing_epoch: u64,
    pub expires_at: u64,
}

pub trait EvidenceVerifier {
    /// Verify issuer identity, signature, scope, worker binding, digest and validity.
    /// Implementations should delegate to Oscar's trusted evidence contract.
    fn verify_evidence(&self, evidence: &Evidence, worker: &WorkerRecord) -> Result<(), String>;
}

pub trait AssignmentAuthorizer {
    /// Must verify the Phonecian signature and authoritative live lease/grant status.
    fn verify_assignment(&self, proof: &SupervisorAssignment, worker: &WorkerRecord, now: u64) -> Result<(), String>;
}

fn version_at_least(current: &str, minimum: &str) -> bool {
    fn parse(value: &str) -> Option<Vec<u64>> {
        let parts: Vec<u64> = value.split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
        if parts.is_empty() || parts.len() > 4 { return None; }
        Some(parts)
    }
    match (parse(current), parse(minimum)) {
        (Some(mut a), Some(mut b)) => {
            let len = a.len().max(b.len());
            a.resize(len, 0);
            b.resize(len, 0);
            a >= b
        }
        _ => false,
    }
}

#[derive(Default)]
pub struct WorkerPlacementRegistry {
    workers: BTreeMap<String, WorkerRecord>,
    reservations: BTreeMap<String, CapacityReservation>,
    version: u64,
}
impl WorkerPlacementRegistry {
    pub fn new() -> Self { Self::default() }
    pub fn version(&self) -> u64 { self.version }
    pub fn get(&self, worker_id: &str) -> Option<&WorkerRecord> { self.workers.get(worker_id) }
    pub fn list(&self) -> Vec<WorkerRecord> { self.workers.values().cloned().collect() }

    pub fn register(&mut self, worker: WorkerRecord) -> Result<(), PlacementError> {
        worker.validate()?;
        if worker.lifecycle.state != WorkerState::Discovered || !worker.evidence.is_empty() {
            return Err(PlacementError::InvalidTransition);
        }
        if self.workers.contains_key(&worker.worker_id) {
            return Err(PlacementError::DuplicateWorker(worker.worker_id));
        }
        if self.workers.len() >= MAX_WORKERS { return Err(PlacementError::RegistryFull); }
        self.workers.insert(worker.worker_id.clone(), worker);
        self.version = self.version.saturating_add(1);
        Ok(())
    }

    pub fn record_interview(&mut self, worker_id: &str, evidence: Vec<Evidence>, now: u64, verifier: &dyn EvidenceVerifier) -> Result<(), PlacementError> {
        if evidence.is_empty() || evidence.len() > MAX_EVIDENCE_PER_WORKER {
            return Err(PlacementError::InvalidEvidence);
        }
        let worker = self.workers.get(worker_id).ok_or_else(|| PlacementError::WorkerNotFound(worker_id.to_owned()))?;
        if !matches!(worker.lifecycle.state, WorkerState::Discovered | WorkerState::Unavailable) {
            return Err(PlacementError::InvalidTransition);
        }
        for item in &evidence {
            if !item.verified || item.observed_at > now || item.expires_at <= now
                || item.issuer.trim().is_empty() || item.evidence_type.trim().is_empty()
                || item.digest.trim().is_empty() {
                return Err(PlacementError::InvalidEvidence);
            }
            verifier.verify_evidence(item, worker).map_err(PlacementError::EvidenceRejected)?;
        }
        let worker = self.workers.get_mut(worker_id).expect("worker validated above");
        worker.evidence = evidence;
        worker.lifecycle.state = WorkerState::Interviewed;
        worker.lifecycle.state_version = worker.lifecycle.state_version.saturating_add(1);
        worker.lifecycle.changed_at = now;
        self.version = self.version.saturating_add(1);
        Ok(())
    }

    pub fn transition(&mut self, worker_id: &str, expected_version: u64, next: WorkerState, now: u64) -> Result<(), PlacementError> {
        let worker = self.workers.get_mut(worker_id).ok_or_else(|| PlacementError::WorkerNotFound(worker_id.to_owned()))?;
        if worker.lifecycle.state_version != expected_version { return Err(PlacementError::StaleStateVersion); }
        let current = &worker.lifecycle.state;
        if next == WorkerState::Eligible && !worker.evidence.iter().any(|e| e.verified && e.observed_at <= now && e.expires_at > now) {
            return Err(PlacementError::InvalidEvidence);
        }
        let allowed = matches!((current, &next),
            (WorkerState::Discovered, WorkerState::Interviewed)
            | (WorkerState::Interviewed, WorkerState::Eligible)
            | (WorkerState::Eligible, WorkerState::Planned)
            | (WorkerState::Planned, WorkerState::Eligible)
            | (WorkerState::Assigned, WorkerState::Running)
            | (WorkerState::Assigned, WorkerState::Draining)
            | (WorkerState::Running, WorkerState::Draining)
            | (WorkerState::Draining, WorkerState::Retired)
            | (WorkerState::Unavailable, WorkerState::Interviewed)
            | (WorkerState::Revoked, WorkerState::Retired)
            | (WorkerState::Discovered, WorkerState::Unavailable)
            | (WorkerState::Interviewed, WorkerState::Unavailable)
            | (WorkerState::Eligible, WorkerState::Unavailable)
            | (WorkerState::Planned, WorkerState::Unavailable)
            | (WorkerState::Assigned, WorkerState::Revoked)
            | (WorkerState::Running, WorkerState::Revoked)
            | (WorkerState::Unavailable, WorkerState::Retired)
        );
        // Assignment/running may not be entered through a generic state update.
        if !allowed || matches!(&next, WorkerState::Assigned) {
            return Err(PlacementError::InvalidTransition);
        }
        let releases_assignment = matches!(next, WorkerState::Revoked | WorkerState::Retired);
        worker.lifecycle.state = next;
        worker.lifecycle.state_version = worker.lifecycle.state_version.saturating_add(1);
        worker.lifecycle.changed_at = now;
        if releases_assignment && worker.assignment.take().is_some() {
            // An assigned/running worker occupies one capacity slot until it is
            // drained, retired, or revoked. Revocation must release that slot too.
            worker.capacity.reserved = worker.capacity.reserved.saturating_sub(1);
        }
        self.version = self.version.saturating_add(1);
        Ok(())
    }

    pub fn plan(&self, request: &WorkloadRequest) -> PlacementPlan {
        let mut candidates = Vec::new();
        let mut rejected = Vec::new();
        for worker in self.workers.values() {
            let mut reasons = Vec::new();
            if worker.lifecycle.state != WorkerState::Eligible { reasons.push("worker is not eligible".into()); }
            if worker.health.state != HealthState::Healthy || !worker.health.probe_passed {
                reasons.push("health probe is not healthy".into());
            }
            if worker.health.last_seen.map_or(true, |t| request.now < t || request.now - t > request.max_heartbeat_age) {
                reasons.push("heartbeat is missing, stale, or from the future".into());
            }
            if worker.capacity.available() == 0 { reasons.push("capacity exhausted".into()); }
            if request.now < worker.capacity.observed_at || request.now - worker.capacity.observed_at > request.max_heartbeat_age {
                reasons.push("capacity observation is stale or from the future".into());
            }
            if request.workload_id.trim().is_empty() || request.resource_id.trim().is_empty()
                || request.operation_id.trim().is_empty() || !request.parameters_digest.starts_with("sha256:")
                || request.parameters_digest.len() != 71
                || !request.parameters_digest[7..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
                reasons.push("workload target or parameters digest is invalid".into());
            }
            if worker.adapter != request.adapter { reasons.push("adapter identity/version mismatch".into()); }
            if !worker.resources.iter().any(|r| r.resource_id == request.resource_id) {
                reasons.push("required resource is absent".into());
            }
            match worker.operations.iter().find(|o| o.id == request.operation_id) {
                None => reasons.push("operation is not advertised".into()),
                Some(op) if op.risk > request.max_risk => reasons.push("operation risk exceeds workload ceiling".into()),
                _ => {}
            }
            if request.required_locality.as_ref().is_some_and(|l| l != &worker.network.locality) {
                reasons.push("required locality does not match".into());
            }
            if request.require_independent_verifier && !worker.verifier_policy.separate_failure_domain {
                reasons.push("independent verifier is not supported by policy".into());
            }
            let fresh_evidence = worker.evidence.iter().any(|e| e.verified
                && e.expires_at > request.now
                && e.observed_at <= request.now
                && request.now - e.observed_at <= request.max_evidence_age);
            if !fresh_evidence { reasons.push("no verified, fresh evidence".into()); }
            for dependency in &worker.dependencies {
                match self.workers.get(&dependency.worker_id) {
                    Some(dep) if dep.lifecycle.state == WorkerState::Eligible
                        && version_at_least(&dep.role_version, &dependency.minimum_role_version) => {}
                    _ => reasons.push(format!("dependency unavailable: {}", dependency.worker_id)),
                }
            }
            if reasons.is_empty() { candidates.push(worker.worker_id.clone()); }
            else { rejected.push(CandidateRejection { worker_id: worker.worker_id.clone(), reasons }); }
        }
        // BTreeMap iteration makes the candidate order deterministic.
        PlacementPlan { workload_id: request.workload_id.clone(), inventory_version: self.version, candidates, rejected, resource_id: request.resource_id.clone(), operation_id: request.operation_id.clone(), adapter: request.adapter.clone(), parameters_digest: request.parameters_digest.clone(), request: request.clone() }
    }

    pub fn reserve(&mut self, plan: &PlacementPlan, worker_id: &str, reservation_id: &str, now: u64, expires_at: u64) -> Result<CapacityReservation, PlacementError> {
        if reservation_id.trim().is_empty() || plan.workload_id.trim().is_empty() || expires_at <= now
            || !plan.parameters_digest.starts_with("sha256:") || plan.parameters_digest.len() != 71
            || !plan.parameters_digest[7..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
            return Err(PlacementError::InvalidAssignment);
        }
        if plan.inventory_version != self.version { return Err(PlacementError::StaleStateVersion); }
        if now < plan.request.now { return Err(PlacementError::InvalidAssignment); }
        // Re-evaluate time-sensitive evidence, heartbeat and capacity observations
        // at reservation time; a previously valid plan is not a time-bound grant.
        let mut current_request = plan.request.clone();
        current_request.now = now;
        let refreshed = self.plan(&current_request);
        if !refreshed.candidates.iter().any(|id| id == worker_id) { return Err(PlacementError::NotEligible); }
        if self.reservations.contains_key(reservation_id) { return Err(PlacementError::InvalidAssignment); }
        let worker = self.workers.get_mut(worker_id).ok_or_else(|| PlacementError::WorkerNotFound(worker_id.to_owned()))?;
        if worker.lifecycle.state != WorkerState::Eligible { return Err(PlacementError::NotEligible); }
        if worker.capacity.available() == 0 { return Err(PlacementError::CapacityExhausted); }
        if !plan.candidates.iter().any(|id| id == worker_id) { return Err(PlacementError::NotEligible); }
        worker.capacity.reserved += 1;
        let reservation = CapacityReservation {
            reservation_id: reservation_id.to_owned(), workload_id: plan.workload_id.clone(),
            worker_id: worker_id.to_owned(), expires_at, resource_id: plan.resource_id.clone(),
            operation_id: plan.operation_id.clone(), adapter: plan.adapter.clone(),
            parameters_digest: plan.parameters_digest.clone(),
        };
        self.reservations.insert(reservation_id.to_owned(), reservation.clone());
        self.version = self.version.saturating_add(1);
        Ok(reservation)
    }

    pub fn expire_reservations(&mut self, now: u64) -> usize {
        let expired: Vec<String> = self.reservations.iter()
            .filter(|(_, reservation)| reservation.expires_at <= now)
            .map(|(id, _)| id.clone()).collect();
        for id in &expired {
            if let Some(reservation) = self.reservations.remove(id) {
                if let Some(worker) = self.workers.get_mut(&reservation.worker_id) {
                    worker.capacity.reserved = worker.capacity.reserved.saturating_sub(1);
                }
            }
        }
        if !expired.is_empty() { self.version = self.version.saturating_add(1); }
        expired.len()
    }

    pub fn release_reservation(&mut self, reservation_id: &str) -> Result<(), PlacementError> {
        let reservation = self.reservations.remove(reservation_id).ok_or(PlacementError::ReservationNotFound)?;
        if let Some(worker) = self.workers.get_mut(&reservation.worker_id) {
            worker.capacity.reserved = worker.capacity.reserved.saturating_sub(1);
        }
        self.version = self.version.saturating_add(1);
        Ok(())
    }

    pub fn assign(&mut self, proof: SupervisorAssignment, now: u64, authorizer: &dyn AssignmentAuthorizer) -> Result<(), PlacementError> {
        let reservation = self.reservations.get(&proof.reservation_id).ok_or(PlacementError::ReservationNotFound)?;
        if reservation.expires_at <= now || proof.expires_at <= now { return Err(PlacementError::ReservationExpired); }
        if proof.grant_id.trim().is_empty() || proof.lease_id.trim().is_empty() || proof.fencing_epoch == 0 {
            return Err(PlacementError::InvalidAssignment);
        }
        if reservation.worker_id != proof.worker_id || reservation.resource_id != proof.resource_id
            || reservation.operation_id != proof.operation_id || reservation.adapter != proof.adapter
            || reservation.parameters_digest != proof.parameters_digest
            || proof.expires_at > reservation.expires_at {
            return Err(PlacementError::AssignmentMismatch);
        }
        let worker = self.workers.get(&proof.worker_id).ok_or_else(|| PlacementError::WorkerNotFound(proof.worker_id.clone()))?;
        if worker.machine_id != proof.machine_id || worker.node_id != proof.node_id || worker.adapter != proof.adapter
            || !worker.resources.iter().any(|r| r.resource_id == proof.resource_id)
            || !worker.operations.iter().any(|o| o.id == proof.operation_id)
            || worker.lifecycle.state != WorkerState::Eligible
            || !proof.parameters_digest.starts_with("sha256:") || proof.parameters_digest.len() != 71
            || !proof.parameters_digest[7..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) {
            return Err(PlacementError::AssignmentMismatch);
        }
        authorizer.verify_assignment(&proof, worker, now).map_err(PlacementError::SupervisorDenied)?;
        let worker = self.workers.get_mut(&proof.worker_id).expect("worker validated above");
        worker.lifecycle.state = WorkerState::Assigned;
        worker.lifecycle.state_version = worker.lifecycle.state_version.saturating_add(1);
        worker.lifecycle.changed_at = now;
        worker.assignment = Some(Assignment {
            reservation_id: proof.reservation_id.clone(), grant_id: proof.grant_id,
            lease_id: proof.lease_id, fencing_epoch: proof.fencing_epoch, expires_at: proof.expires_at,
            resource_id: proof.resource_id, operation_id: proof.operation_id, parameters_digest: proof.parameters_digest,
        });
        self.reservations.remove(&proof.reservation_id);
        self.version = self.version.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worker() -> WorkerRecord {
        WorkerRecord {
            worker_id: "worker-a".into(), worker_type: "native-resource".into(),
            machine_id: "machine-a".into(), node_id: "node-a".into(), role_version: "1.0.0".into(),
            adapter: AdapterRef { id: "sensor-adapter".into(), version: "1.0.0".into() },
            resources: vec![ResourceBinding { resource_id: "sensor-1".into(), interface: "native.local".into() }],
            operations: vec![OperationBinding { id: "sensor.read".into(), schema_digest: format!("sha256:{}", "a".repeat(64)), risk: Risk::Low }],
            dependencies: vec![],
            capacity: Capacity { total: 2, reserved: 0, unit: "slots".into(), observed_at: 10, source: "probe".into() },
            network: NetworkInfo { transport: "local".into(), failure_domain: "node-a".into(), locality: "venice".into() },
            evidence: vec![],
            health: Health { state: HealthState::Healthy, last_seen: Some(10), probe_passed: true },
            lifecycle: Lifecycle { state: WorkerState::Discovered, state_version: 0, changed_at: 10 },
            assignment: None, verifier_policy: VerifierPolicy { required: true, separate_failure_domain: true },
            provenance: Provenance { source: "test".into(), record_ref: None },
        }
    }
    fn request() -> WorkloadRequest {
        WorkloadRequest { workload_id: "job-1".into(), resource_id: "sensor-1".into(),
            operation_id: "sensor.read".into(), adapter: AdapterRef { id: "sensor-adapter".into(), version: "1.0.0".into() },
            parameters_digest: format!("sha256:{}", "b".repeat(64)), max_risk: Risk::Low, now: 20, max_heartbeat_age: 30, max_evidence_age: 30,
            required_locality: Some("venice".into()), require_independent_verifier: true }
    }
    struct TestEvidenceVerifier;
    impl EvidenceVerifier for TestEvidenceVerifier {
        fn verify_evidence(&self, evidence: &Evidence, worker: &WorkerRecord) -> Result<(), String> {
            if evidence.issuer == "oscar" && evidence.digest.starts_with("sha256:")
                && evidence.observed_at <= 20 && evidence.expires_at > 20
                && !worker.worker_id.is_empty() { Ok(()) }
            else { Err("evidence verification failed".into()) }
        }
    }
    fn verifier() -> TestEvidenceVerifier { TestEvidenceVerifier }
    fn evidence_at(observed_at: u64) -> Evidence {
        Evidence { issuer: "oscar".into(), evidence_type: "interview".into(), digest: "sha256:evidence".into(), observed_at, expires_at: 100, verified: true }
    }
    fn registry_with(mut w: WorkerRecord, evidence: Evidence) -> WorkerPlacementRegistry {
        w.lifecycle.state = WorkerState::Discovered;
        w.lifecycle.state_version = 0;
        w.evidence.clear();
        let mut r=WorkerPlacementRegistry::new();
        r.register(w).unwrap();
        r.record_interview("worker-a", vec![evidence], 10, &verifier()).unwrap();
        r.transition("worker-a", 1, WorkerState::Eligible, 11).unwrap();
        r
    }
    fn eligible_registry() -> WorkerPlacementRegistry {
        registry_with(worker(), evidence_at(10))
    }

    struct AllowSupervisor;
    impl AssignmentAuthorizer for AllowSupervisor {
        fn verify_assignment(&self, proof: &SupervisorAssignment, worker: &WorkerRecord, _: u64) -> Result<(), String> {
            if proof.grant_id.is_empty() || proof.lease_id.is_empty() || proof.worker_id != worker.worker_id {
                Err("invalid supervisor proof".into())
            } else { Ok(()) }
        }
    }
    #[test] fn unverified_interview_cannot_advance_worker_to_eligible() {
        let mut r=WorkerPlacementRegistry::new(); r.register(worker()).unwrap();
        let mut evidence=evidence_at(10); evidence.verified=false;
        assert_eq!(r.record_interview("worker-a",vec![evidence],10,&verifier()),Err(PlacementError::InvalidEvidence));
        assert_eq!(r.get("worker-a").unwrap().lifecycle.state,WorkerState::Discovered);
    }
    #[test] fn stale_placement_plan_cannot_reserve_capacity() {
        let mut r=eligible_registry(); let plan=r.plan(&request());
        r.transition("worker-a",2,WorkerState::Unavailable,21).unwrap();
        assert_eq!(r.reserve(&plan,"worker-a","stale-plan",21,40),Err(PlacementError::StaleStateVersion));
    }
    #[test] fn unavailable_worker_can_be_reinterviewed_before_eligibility() {
        let mut r=eligible_registry();
        r.transition("worker-a",2,WorkerState::Unavailable,12).unwrap();
        r.record_interview("worker-a",vec![evidence_at(10)],15,&verifier()).unwrap();
        let worker=r.get("worker-a").unwrap();
        assert_eq!(worker.lifecycle.state,WorkerState::Interviewed);
        assert_eq!(worker.lifecycle.state_version,4);
    }
    #[test] fn registration_rejects_duplicate_worker_ids() {
        let mut r=eligible_registry();
        assert_eq!(r.register(worker()),Err(PlacementError::DuplicateWorker("worker-a".into())));
    }
    #[test] fn plans_only_eligible_fresh_healthy_matching_workers() {
        let mut r=eligible_registry();
        assert_eq!(r.plan(&request()).candidates,vec!["worker-a"]);
    }
    #[test] fn stale_health_and_evidence_are_explained_as_rejections() {
        let mut w=worker(); w.health.last_seen=Some(1);
        let mut r=registry_with(w, evidence_at(1));
        let mut req=request(); req.max_heartbeat_age=5; req.max_evidence_age=5;
        let p=r.plan(&req); assert!(p.candidates.is_empty());
        assert!(p.rejected[0].reasons.iter().any(|s|s.contains("stale")));
    }
    #[test] fn dependencies_must_be_present_and_eligible() {
        let mut w=worker();
        w.dependencies.push(Dependency{worker_id:"missing".into(),minimum_role_version:"1.0.0".into()});
        let r=registry_with(w, evidence_at(10)); assert!(r.plan(&request()).candidates.is_empty());
    }
    #[test] fn reservation_accounts_capacity_and_prevents_overbooking() {
        let mut r=eligible_registry();
        let p1=r.plan(&request()); r.reserve(&p1,"worker-a","res-1",20,40).unwrap();
        let p2=r.plan(&request()); r.reserve(&p2,"worker-a","res-2",20,40).unwrap();
        let p3=r.plan(&request()); assert_eq!(r.reserve(&p3,"worker-a","res-3",20,40),Err(PlacementError::CapacityExhausted));
    }
    #[test] fn expired_reservation_cannot_be_assigned() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-1",20,25).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-1".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)), grant_id:"g".into(),lease_id:"l".into(),fencing_epoch:1,expires_at:50};
        assert_eq!(r.assign(proof,25,&AllowSupervisor),Err(PlacementError::ReservationExpired));
    }
    #[test] fn valid_supervisor_proof_is_required_to_enter_assigned_state() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-assign",20,40).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-assign".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)),grant_id:"grant-1".into(),lease_id:"lease-1".into(),fencing_epoch:1,expires_at:50};
        r.assign(proof,21,&AllowSupervisor).unwrap();
        assert_eq!(r.get("worker-a").unwrap().lifecycle.state,WorkerState::Assigned);
        assert!(r.get("worker-a").unwrap().assignment.is_some());
        assert_eq!(r.get("worker-a").unwrap().capacity.available(),1);
    }
    #[test] fn reservation_rechecks_time_sensitive_evidence_at_reservation_time() {
        let mut r=eligible_registry();
        let plan=r.plan(&request());
        // The plan is current at t=20, but the heartbeat/evidence are stale at t=100.
        assert_eq!(r.reserve(&plan,"worker-a","res-stale-time",100,120),Err(PlacementError::NotEligible));
        assert_eq!(r.get("worker-a").unwrap().capacity.reserved,0);
    }
    #[test] fn assignment_cannot_outlive_its_capacity_reservation() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-bounded",20,40).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-bounded".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)),grant_id:"grant-1".into(),lease_id:"lease-1".into(),fencing_epoch:1,expires_at:41};
        assert_eq!(r.assign(proof,21,&AllowSupervisor),Err(PlacementError::AssignmentMismatch));
        assert_eq!(r.get("worker-a").unwrap().lifecycle.state,WorkerState::Eligible);
        assert_eq!(r.get("worker-a").unwrap().capacity.reserved,1);
    }
    #[test] fn expired_reservations_release_capacity() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-exp",20,25).unwrap();
        assert_eq!(r.expire_reservations(25),1);
        assert_eq!(r.get("worker-a").unwrap().capacity.available(),2);
    }
    #[test] fn running_transition_is_allowed_only_after_assignment() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-run",20,40).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-run".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)),grant_id:"grant-1".into(),lease_id:"lease-1".into(),fencing_epoch:1,expires_at:50};
        r.assign(proof,21,&AllowSupervisor).unwrap();
        assert_eq!(r.transition("worker-a",3,WorkerState::Running,22),Ok(()));
    }
    #[test] fn assignment_requires_supervisor_authorization_and_exact_binding() {
        struct Deny;
        impl AssignmentAuthorizer for Deny {
            fn verify_assignment(&self,_:&SupervisorAssignment,_:&WorkerRecord,_:u64)->Result<(),String>{Err("denied".into())}
        }
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-1",20,40).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-1".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)), grant_id:"g".into(),lease_id:"l".into(),fencing_epoch:1,expires_at:50};
        assert_eq!(r.assign(proof,21,&Deny),Err(PlacementError::SupervisorDenied("denied".into())));
        assert_eq!(r.get("worker-a").unwrap().lifecycle.state,WorkerState::Eligible);
    }
    #[test] fn revoking_assigned_worker_releases_capacity() {
        let mut r=eligible_registry();
        let plan=r.plan(&request()); r.reserve(&plan,"worker-a","res-revoke",20,40).unwrap();
        let proof=SupervisorAssignment{reservation_id:"res-revoke".into(),worker_id:"worker-a".into(),machine_id:"machine-a".into(),node_id:"node-a".into(),
            resource_id:"sensor-1".into(),operation_id:"sensor.read".into(),adapter:worker().adapter,
            parameters_digest:format!("sha256:{}", "b".repeat(64)),grant_id:"grant-1".into(),lease_id:"lease-1".into(),fencing_epoch:1,expires_at:50};
        r.assign(proof,21,&AllowSupervisor).unwrap();
        assert_eq!(r.get("worker-a").unwrap().capacity.available(),1);
        r.transition("worker-a",3,WorkerState::Revoked,22).unwrap();
        assert_eq!(r.get("worker-a").unwrap().capacity.available(),2);
        assert!(r.get("worker-a").unwrap().assignment.is_none());
    }
    #[test] fn generic_transition_cannot_assign_worker() {
        let mut r=eligible_registry();
        assert_eq!(r.transition("worker-a",2,WorkerState::Assigned,21),Err(PlacementError::InvalidTransition));
    }
}
