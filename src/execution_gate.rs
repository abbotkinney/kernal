//! Fail-closed execution authorization primitives.
//!
//! This module enforces a locally authenticated grant after the host has
//! verified its Phonecian signature and authoritative revocation state.
//! It does not itself authenticate signatures or operate hardware.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk { Low, Medium, High }

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionTarget {
    pub machine_id: String,
    pub resource: String,
    pub operation: String,
    pub parameters_digest: String,
    pub adapter_id: String,
    pub adapter_version: String,
}

impl ExecutionTarget {
    pub fn validate(&self) -> Result<(), GateError> {
        let digest = self.parameters_digest.strip_prefix("sha256:");
        if [&self.machine_id, &self.resource, &self.operation,
            &self.parameters_digest, &self.adapter_id, &self.adapter_version]
            .iter().any(|v| v.trim().is_empty())
            || !digest.is_some_and(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())) {
            return Err(GateError::InvalidTarget);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionGrant {
    pub grant_id: String,
    pub issuer: String,
    pub subject_node: String,
    pub target: ExecutionTarget,
    pub risk_ceiling: Risk,
    /// Exclusive expiry: authorization is invalid when now >= expires_at.
    pub expires_at: u64,
    pub fencing_epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateError {
    MissingGrant, InvalidGrant, InvalidTarget, GrantMismatch, RiskTooHigh,
    GrantExpired, StaleEpoch, ReplayedGrant, RevokedGrant,
    ClockMovedBackwards, EpochMovedBackwards,
}

impl std::fmt::Display for GateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for GateError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permit {
    pub grant_id: String,
    pub target: ExecutionTarget,
    pub risk: Risk,
    pub fencing_epoch: u64,
}

/// A single-process, fail-closed grant consumer. Persist consumed IDs and the
/// fencing epoch in the host's durable store before relying on restart safety.
pub struct ExecutionGate {
    node_id: String,
    current_epoch: u64,
    last_tick: Option<u64>,
    consumed: BTreeSet<String>,
    revoked: BTreeSet<String>,
}

impl ExecutionGate {
    pub fn new(node_id: impl Into<String>) -> Self {
        Self { node_id: node_id.into(), current_epoch: 0, last_tick: None,
            consumed: BTreeSet::new(), revoked: BTreeSet::new() }
    }

    pub fn node_id(&self) -> &str { &self.node_id }

    pub fn advance_epoch(&mut self, epoch: u64) -> Result<(), GateError> {
        if epoch < self.current_epoch { return Err(GateError::EpochMovedBackwards); }
        self.current_epoch = epoch;
        Ok(())
    }

    pub fn revoke(&mut self, grant_id: impl Into<String>) {
        self.revoked.insert(grant_id.into());
    }

    pub fn authorize(
        &mut self, target: &ExecutionTarget, risk: Risk, now: u64,
        grant: Option<&ExecutionGrant>,
    ) -> Result<Permit, GateError> {
        if self.last_tick.is_some_and(|last| now < last) {
            return Err(GateError::ClockMovedBackwards);
        }
        self.last_tick = Some(now);
        target.validate()?;
        let grant = grant.ok_or(GateError::MissingGrant)?;
        if self.node_id.trim().is_empty() || grant.grant_id.trim().is_empty()
            || grant.issuer.trim().is_empty() || grant.subject_node != self.node_id {
            return Err(GateError::InvalidGrant);
        }
        if self.revoked.contains(&grant.grant_id) { return Err(GateError::RevokedGrant); }
        if self.consumed.contains(&grant.grant_id) { return Err(GateError::ReplayedGrant); }
        if grant.target != *target { return Err(GateError::GrantMismatch); }
        if risk > grant.risk_ceiling { return Err(GateError::RiskTooHigh); }
        if now >= grant.expires_at { return Err(GateError::GrantExpired); }
        if grant.fencing_epoch != self.current_epoch { return Err(GateError::StaleEpoch); }
        // Consume before returning a permit. Failed/aborted execution still
        // burns this one-shot grant; callers must request a fresh grant.
        self.consumed.insert(grant.grant_id.clone());
        Ok(Permit { grant_id: grant.grant_id.clone(), target: target.clone(),
            risk, fencing_epoch: self.current_epoch })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target() -> ExecutionTarget {
        ExecutionTarget { machine_id:"motor-01".into(), resource:"coil:10".into(),
            operation:"motor.start".into(), parameters_digest:format!("sha256:{}", "a".repeat(64)),
            adapter_id:"motor-adapter".into(), adapter_version:"1.2.0".into() }
    }
    fn grant() -> ExecutionGrant {
        ExecutionGrant { grant_id:"grant-1".into(), issuer:"phonecian-supervisor".into(),
            subject_node:"node-a".into(), target:target(), risk_ceiling:Risk::High,
            expires_at:50, fencing_epoch:7 }
    }
    fn gate() -> ExecutionGate { let mut g=ExecutionGate::new("node-a"); g.advance_epoch(7).unwrap(); g }
    #[test] fn default_denies_ungranted_execution() {
        assert_eq!(ExecutionGate::new("node-a").authorize(&target(),Risk::Low,1,None),Err(GateError::MissingGrant));
    }
    #[test] fn exact_target_and_adapter_are_bound() {
        let mut g=gate(); let mut changed=target(); changed.adapter_version="2.0.0".into();
        assert_eq!(g.authorize(&changed,Risk::High,2,Some(&grant())),Err(GateError::GrantMismatch));
    }
    #[test] fn grant_is_single_use_even_after_permit_return() {
        let mut g=gate(); let grant=grant();
        assert!(g.authorize(&target(),Risk::High,2,Some(&grant)).is_ok());
        assert_eq!(g.authorize(&target(),Risk::High,3,Some(&grant)),Err(GateError::ReplayedGrant));
    }
    #[test] fn revocation_is_checked_before_consumption() {
        let mut g=gate(); g.revoke("grant-1");
        assert_eq!(g.authorize(&target(),Risk::Low,2,Some(&grant())),Err(GateError::RevokedGrant));
    }
    #[test] fn expiry_is_exclusive() {
        let mut g=gate();
        assert_eq!(g.authorize(&target(),Risk::Low,50,Some(&grant())),Err(GateError::GrantExpired));
    }
    #[test] fn subject_and_issuer_are_required() {
        let mut g=gate(); let mut x=grant(); x.subject_node="node-b".into();
        assert_eq!(g.authorize(&target(),Risk::Low,2,Some(&x)),Err(GateError::InvalidGrant));
        x=grant(); x.issuer.clear();
        assert_eq!(g.authorize(&target(),Risk::Low,3,Some(&x)),Err(GateError::InvalidGrant));
    }
    #[test] fn epoch_and_risk_are_enforced() {
        let mut g=gate(); let mut x=grant(); x.fencing_epoch=6;
        assert_eq!(g.authorize(&target(),Risk::Low,2,Some(&x)),Err(GateError::StaleEpoch));
        x=grant(); x.risk_ceiling=Risk::Low;
        assert_eq!(g.authorize(&target(),Risk::Medium,3,Some(&x)),Err(GateError::RiskTooHigh));
    }
    #[test] fn backwards_clock_and_epoch_are_rejected() {
        let mut g=gate(); let _=g.authorize(&target(),Risk::Low,10,None);
        assert_eq!(g.authorize(&target(),Risk::Low,9,None),Err(GateError::ClockMovedBackwards));
        assert_eq!(g.advance_epoch(6),Err(GateError::EpochMovedBackwards));
    }
    #[test] fn malformed_target_is_rejected() {
        let mut g=gate(); let mut x=target(); x.adapter_id.clear();
        assert_eq!(g.authorize(&x,Risk::Low,1,Some(&grant())),Err(GateError::InvalidTarget));
    }
}
