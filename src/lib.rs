//! Venice Kernel local runtime and bounded mission orchestration foundation.
//!
//! Capability descriptions, authenticated Phonecian grants, deterministic risk
//! classification, MEP lifecycle control, durable replay protection and signed
//! receipts are separate explicit boundaries. Hardware adapters remain opt-in.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static INSTANCE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeIdentity {
    /// Runtime-unique instance label; not a cryptographic identity.
    pub instance_id: String,
}

impl NodeIdentity {
    pub fn generate() -> Self {
        let ticks = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let sequence = INSTANCE_COUNTER.fetch_add(1, Ordering::Relaxed);
        Self {
            instance_id: format!("node-{}-{ticks}-{sequence}", std::process::id()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Capability {
    pub id: String,
    pub version: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub dependencies: Vec<String>,
}

impl Capability {
    pub fn new(id: &str, version: &str, inputs: &[&str], outputs: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            version: version.to_owned(),
            inputs: inputs.iter().map(|v| (*v).to_owned()).collect(),
            outputs: outputs.iter().map(|v| (*v).to_owned()).collect(),
            dependencies: Vec::new(),
        }
    }

    fn validate(&self) -> Result<(), KernelError> {
        if self.id.trim().is_empty() || self.version.trim().is_empty() {
            return Err(KernelError::InvalidCapability(
                "capability id and version must be non-empty".to_owned(),
            ));
        }
        if self.id.len() > 128 || self.version.len() > 64
            || self.inputs.len() > 64 || self.outputs.len() > 64 || self.dependencies.len() > 64
            || self.inputs.iter().chain(self.outputs.iter()).chain(self.dependencies.iter())
                .any(|v| v.trim().is_empty() || v.len() > 128)
        {
            return Err(KernelError::InvalidCapability(
                "capability fields exceed limits or contain empty names".to_owned(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beacon {
    pub sender: NodeIdentity,
    pub capabilities: Vec<Capability>,
}

impl Beacon {
    /// Structural validation only. This does not authenticate the sender.
    pub fn validate(&self) -> Result<(), KernelError> {
        if self.sender.instance_id.trim().is_empty() || self.sender.instance_id.len() > 128 {
            return Err(KernelError::InvalidBeacon("invalid sender label".to_owned()));
        }
        if self.capabilities.len() > 128 {
            return Err(KernelError::BeaconTooLarge);
        }
        let mut ids = std::collections::BTreeSet::new();
        for capability in &self.capabilities {
            capability.validate()?;
            if !ids.insert(capability.id.as_str()) {
                return Err(KernelError::InvalidBeacon("duplicate capability id".to_owned()));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KernelError {
    InvalidCapability(String),
    DuplicateCapability(String),
    InvalidBeacon(String),
    BeaconTooLarge,
    PeerCacheFull,
}

#[derive(Default, Debug)]
pub struct CapabilityRegistry {
    entries: BTreeMap<String, Capability>,
}

impl CapabilityRegistry {
    pub fn register(&mut self, capability: Capability) -> Result<(), KernelError> {
        capability.validate()?;
        if self.entries.len() >= 256 {
            return Err(KernelError::InvalidCapability("registry capacity exceeded".to_owned()));
        }
        if self.entries.contains_key(&capability.id) {
            return Err(KernelError::DuplicateCapability(capability.id));
        }
        self.entries.insert(capability.id.clone(), capability);
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&Capability> {
        self.entries.get(id)
    }

    pub fn list(&self) -> Vec<Capability> {
        self.entries.values().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[derive(Debug)]
pub struct Node {
    pub identity: NodeIdentity,
    pub capabilities: CapabilityRegistry,
    /// Descriptions learned from peers. Cached descriptions are data only.
    peer_cache: BTreeMap<String, Vec<Capability>>,
}

impl Node {
    pub fn new() -> Self {
        Self {
            identity: NodeIdentity::generate(),
            capabilities: CapabilityRegistry::default(),
            peer_cache: BTreeMap::new(),
        }
    }

    pub fn beacon(&self) -> Beacon {
        Beacon {
            sender: self.identity.clone(),
            capabilities: self.capabilities.list(),
        }
    }

    pub fn receive_beacon(&mut self, beacon: Beacon) -> Result<(), KernelError> {
        beacon.validate()?;
        if !self.peer_cache.contains_key(&beacon.sender.instance_id) && self.peer_cache.len() >= 256 {
            return Err(KernelError::PeerCacheFull);
        }
        self.peer_cache.insert(beacon.sender.instance_id, beacon.capabilities);
        Ok(())
    }

    pub fn peer_count(&self) -> usize {
        self.peer_cache.len()
    }

    pub fn cached_capability(&self, peer_id: &str, capability_id: &str) -> Option<&Capability> {
        self.peer_cache
            .get(peer_id)?
            .iter()
            .find(|capability| capability.id == capability_id)
    }
}

impl Default for Node {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_receive_distinct_instance_ids() {
        let a = Node::new();
        let b = Node::new();
        assert_ne!(a.identity.instance_id, b.identity.instance_id);
    }

    #[test]
    fn registry_accepts_valid_capability_and_rejects_duplicate() {
        let mut registry = CapabilityRegistry::default();
        let capability = Capability::new("math.multiply", "1.0.0", &["a", "b"], &["product"]);
        assert!(registry.register(capability.clone()).is_ok());
        assert_eq!(registry.get("math.multiply"), Some(&capability));
        assert_eq!(
            registry.register(capability),
            Err(KernelError::DuplicateCapability("math.multiply".to_owned()))
        );
    }

    #[test]
    fn registry_rejects_empty_identifiers() {
        let mut registry = CapabilityRegistry::default();
        let invalid = Capability::new("", "1.0.0", &[], &[]);
        assert!(matches!(
            registry.register(invalid),
            Err(KernelError::InvalidCapability(_))
        ));
    }

    #[test]
    fn peer_can_discover_and_cache_capability_description() {
        let mut provider = Node::new();
        provider
            .capabilities
            .register(Capability::new(
                "math.multiply",
                "1.0.0",
                &["a", "b"],
                &["product"],
            ))
            .unwrap();

        let beacon = provider.beacon();
        let provider_id = provider.identity.instance_id.clone();
        let mut peer = Node::new();
        peer.receive_beacon(beacon).unwrap();

        let discovered = peer
            .cached_capability(&provider_id, "math.multiply")
            .expect("capability description should be cached");
        assert_eq!(discovered.outputs, vec!["product"]);
    }

    #[test]
    fn beacon_rejects_duplicate_capability_ids() {
        let beacon = Beacon {
            sender: NodeIdentity { instance_id: "peer-1".to_owned() },
            capabilities: vec![
                Capability::new("same.id", "1", &[], &[]),
                Capability::new("same.id", "2", &[], &[]),
            ],
        };
        assert!(matches!(beacon.validate(), Err(KernelError::InvalidBeacon(_))));
    }

    #[test]
    fn beacon_rejects_oversized_capability_list() {
        let beacon = Beacon {
            sender: NodeIdentity { instance_id: "peer-1".to_owned() },
            capabilities: (0..129).map(|i| Capability::new(&format!("cap.{i}"), "1", &[], &[])).collect(),
        };
        assert_eq!(beacon.validate(), Err(KernelError::BeaconTooLarge));
    }

    #[test]
    fn receive_beacon_rejects_empty_sender_label() {
        let mut node = Node::new();
        let beacon = Beacon { sender: NodeIdentity { instance_id: String::new() }, capabilities: vec![] };
        assert!(matches!(node.receive_beacon(beacon), Err(KernelError::InvalidBeacon(_))));
    }

    #[test]
    fn unknown_capability_is_reported_as_absent() {
        let node = Node::new();
        assert!(node.capabilities.get("not.installed").is_none());
    }
}

impl std::fmt::Display for KernelError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KernelError::InvalidCapability(message) => write!(formatter, "invalid capability: {message}"),
            KernelError::DuplicateCapability(id) => write!(formatter, "duplicate capability: {id}"),
            KernelError::InvalidBeacon(message) => write!(formatter, "invalid beacon: {message}"),
            KernelError::BeaconTooLarge => write!(formatter, "beacon exceeds capacity limit"),
            KernelError::PeerCacheFull => write!(formatter, "peer cache capacity exceeded"),
        }
    }
}

impl std::error::Error for KernelError {}

/// Fail-closed authorization primitives; host integration remains explicit.
pub mod execution_gate;
/// Domain-separated SHA-256 helpers.
pub mod digest;
/// Pointer/Echo/Receipt protocol validation primitives.
pub mod mep;
/// Explicit mission execution and verification orchestration.
pub mod mission;

/// Typed LWeb, RP13, RP13E and SRR adapter contracts.
pub mod adapters;
/// Phonecian Supervisor Ed25519 execution-grant verifier.
pub mod phonecian;
/// Durable one-shot execution-grant replay protection.
pub mod replay_store;

/// Durable signed receipt journal.
pub mod receipt_store;

/// Strict signed data-only ability packages and explicit resource binding.
pub mod ability_package;

/// Worker inventory, eligibility checks, capacity reservations and placement plans.
pub mod worker_placement;
