//! Typed integration seams for LWeb, RP13, RP13E and Venice Oracle/SRR.
//!
//! Adapters return references and evidence only. They never issue grants or
//! imply that an asserted relationship proves a resource is operational.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LWebResourceDescriptor {
    pub uri: String,
    pub content_id: String,
    pub schema_version: String,
    pub publisher_id: String,
    pub publisher_key_id: String,
    pub generation: u64,
    pub expires_at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdapterError {
    InvalidReference,
    NotFound,
    Expired,
    IntegrityFailure,
    UntrustedPublisher,
    RegistryUnavailable,
    QueryLimitExceeded,
    InvalidProfile,
    UnknownState,
}

pub trait LWebResolver: Send + Sync {
    /// Resolve from a local cache after manifest, publisher and CID checks.
    fn resolve(&self, uri: &str, now: u64) -> Result<LWebResourceDescriptor, AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SrrTerm {
    Iri(String),
    Literal { value: String, datatype: Option<String>, language: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrrProvenance {
    pub asserted_by: String,
    pub asserted_at: u64,
    pub source_ref: String,
    pub schema_version: String,
    pub evidence_digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SrrAssertion {
    pub assertion_id: String,
    pub subject: SrrTerm,
    pub predicate: SrrTerm,
    pub object: SrrTerm,
    pub provenance: SrrProvenance,
    pub lifecycle: String,
}

/// The concrete SRR adapter implements all three derived lookup directions.
pub trait SrrRelationshipRegistry: Send + Sync {
    fn by_subject(&self, subject: &SrrTerm, limit: usize) -> Result<Vec<SrrAssertion>, AdapterError>;
    fn by_object(&self, object: &SrrTerm, limit: usize) -> Result<Vec<SrrAssertion>, AdapterError>;
    fn by_predicate(&self, predicate: &SrrTerm, limit: usize) -> Result<Vec<SrrAssertion>, AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rp13StateReference {
    pub node_id: u8,
    pub anchor_index: u16,
    pub state_id: u16,
    pub latitude_e7: i32,
    pub longitude_e7: i32,
    pub machine_id: String,
    pub resource_id: String,
    pub state_digest: String,
    pub schema_version: String,
    pub generation: u64,
}

pub trait Rp13ReferenceAdapter: Send + Sync {
    /// Resolve state_id only through the receiver's explicit local state table.
    fn resolve_state_reference(&self, frame: &[u8]) -> Result<Rp13StateReference, AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rp13eIntent {
    Opaque { sender_id: u16, template_id: u8, button_id: u8, args: [u8; 8] },
    Anycast { sender_id: u16, template_id: u8, button_id: u8, destination_id: u16, sub_args: [u8; 6] },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rp13eRoute {
    LocalHandler,
    ForwardOriginalUnchanged,
    RejectPrerequisiteMismatch,
}

pub trait Rp13eActionAdapter: Send + Sync {
    /// The local (template,button) schema selects the profile; never sniff bytes.
    fn parse_action(&self, sender_id: u16, template_id: u8, button_id: u8,
                    args: [u8; 8]) -> Result<Rp13eIntent, AdapterError>;
    fn route_action(&self, intent: &Rp13eIntent) -> Result<Rp13eRoute, AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityCandidate {
    pub resource: LWebResourceDescriptor,
    pub relationship: SrrAssertion,
    /// Discovery is not proof of health, reachability, authorization or safety.
    pub evidence_class: &'static str,
}

impl CapabilityCandidate {
    pub fn new(resource: LWebResourceDescriptor, relationship: SrrAssertion) -> Self {
        Self { resource, relationship, evidence_class: "reported-relationship" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn resource() -> LWebResourceDescriptor {
        LWebResourceDescriptor { uri:"lweb://mesh/capabilities/1/4".into(),
            content_id:format!("sha256:{}", "a".repeat(64)),schema_version:"capability/1".into(),
            publisher_id:"node-a".into(),publisher_key_id:"key-a".into(),generation:1,expires_at:99 }
    }
    fn assertion() -> SrrAssertion {
        SrrAssertion { assertion_id:"assertion-1".into(),subject:SrrTerm::Iri("node:a".into()),
            predicate:SrrTerm::Iri("provides".into()),object:SrrTerm::Iri("resource:4".into()),
            provenance:SrrProvenance{asserted_by:"node-a".into(),asserted_at:1,
                source_ref:"lweb://mesh/evidence/1/1".into(),schema_version:"srr/0.1".into(),
                evidence_digest:None},lifecycle:"asserted".into() }
    }
    #[test] fn candidate_is_only_reported_evidence_not_permission() {
        let c=CapabilityCandidate::new(resource(),assertion());
        assert_eq!(c.evidence_class,"reported-relationship");
        assert!(!c.resource.uri.is_empty());
    }
    #[test] fn srr_literal_and_iri_terms_remain_distinct() {
        assert_ne!(SrrTerm::Iri("42".into()),SrrTerm::Literal{value:"42".into(),datatype:None,language:None});
    }
}
