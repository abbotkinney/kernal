//! Strict, signed, data-only ability package codec and explicit binding.
//!
//! Packages contain descriptors and schemas, never executable code. Import
//! creates an unbound candidate. Binding is always explicit; activation
//! requires local test evidence. Execution still requires a Phonecian grant.
use crate::execution_gate::Risk;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const MAX_PACKAGE_BYTES: usize = 64 * 1024;
const MAX_ABILITIES: usize = 256;
const MAX_FIELDS: usize = 64;
const MAX_FIELD_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityTarget {
    /// None means the publisher did not constrain the machine identity.
    /// The importer must still explicitly bind a concrete machine.
    pub machine_id: Option<String>,
    pub resource: String,
    pub operation: String,
    pub adapter_id: String,
    pub adapter_version: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AbilityManifest {
    pub package_version: String,
    pub ability_id: String,
    pub ability_version: String,
    pub publisher_id: String,
    pub target: AbilityTarget,
    pub risk_ceiling: Risk,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub dependencies: Vec<String>,
    pub schema_version: String,
}

impl AbilityManifest {
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, AbilityPackageError> {
        serde_json::to_vec(self).map_err(|_| AbilityPackageError::InvalidManifest)
    }
    pub fn validate(&self) -> Result<(), AbilityPackageError> {
        let t=&self.target;
        if self.package_version!="venice-ability/1"
            || !valid_id(&self.ability_id) || !valid_id(&self.ability_version)
            || !valid_id(&self.publisher_id) || !valid_id(&self.schema_version)
            || !valid_id(&t.resource) || !valid_id(&t.operation)
            || !valid_id(&t.adapter_id) || !valid_id(&t.adapter_version)
            || t.machine_id.as_ref().is_some_and(|id| !valid_id(id))
            || self.inputs.len()>MAX_FIELDS || self.outputs.len()>MAX_FIELDS
            || self.dependencies.len()>MAX_FIELDS
            || self.inputs.iter().chain(self.outputs.iter()).chain(self.dependencies.iter())
                .any(|v| v.is_empty() || v.len()>MAX_FIELD_BYTES || !v.is_ascii())
        {
            return Err(AbilityPackageError::InvalidManifest);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedAbilityPackage {
    pub manifest: AbilityManifest,
    /// Base64url without padding.
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineBinding {
    pub machine_id: String,
    pub resource: String,
    pub operation: String,
    pub adapter_id: String,
    pub adapter_version: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityLifecycle { Candidate, Bound, Tested, Active, Demoted, Retired }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbilityRecord {
    pub manifest: AbilityManifest,
    pub lifecycle: AbilityLifecycle,
    pub binding: Option<MachineBinding>,
    pub test_evidence_digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbilityPackageError {
    TooLarge,
    InvalidEncoding,
    InvalidManifest,
    UnknownPublisher,
    InvalidSignature,
    DuplicateAbility,
    CapacityFull,
    UnknownAbility,
    BindingMismatch,
    InvalidLifecycle,
    InvalidEvidence,
}

pub struct AbilityCatalog {
    publishers: BTreeMap<String, VerifyingKey>,
    abilities: BTreeMap<String, AbilityRecord>,
}

impl AbilityCatalog {
    pub fn new(publishers: BTreeMap<String, VerifyingKey>) -> Self {
        Self { publishers, abilities: BTreeMap::new() }
    }

    pub fn import_json(&mut self, bytes: &[u8]) -> Result<&AbilityRecord, AbilityPackageError> {
        if bytes.len()>MAX_PACKAGE_BYTES { return Err(AbilityPackageError::TooLarge); }
        let package:SignedAbilityPackage=serde_json::from_slice(bytes)
            .map_err(|_|AbilityPackageError::InvalidEncoding)?;
        package.manifest.validate()?;
        if self.abilities.len()>=MAX_ABILITIES { return Err(AbilityPackageError::CapacityFull); }
        if self.abilities.contains_key(&package.manifest.ability_id) {
            return Err(AbilityPackageError::DuplicateAbility);
        }
        let key=self.publishers.get(&package.manifest.publisher_id)
            .ok_or(AbilityPackageError::UnknownPublisher)?;
        let signature_bytes=URL_SAFE_NO_PAD.decode(&package.signature)
            .map_err(|_|AbilityPackageError::InvalidSignature)?;
        let signature_array:[u8;64]=signature_bytes.try_into()
            .map_err(|_|AbilityPackageError::InvalidSignature)?;
        key.verify(&package.manifest.canonical_bytes()?,&Signature::from_bytes(&signature_array))
            .map_err(|_|AbilityPackageError::InvalidSignature)?;
        let id=package.manifest.ability_id.clone();
        self.abilities.insert(id.clone(),AbilityRecord {
            manifest:package.manifest,lifecycle:AbilityLifecycle::Candidate,
            binding:None,test_evidence_digest:None,
        });
        self.abilities.get(&id).ok_or(AbilityPackageError::UnknownAbility)
    }

    pub fn bind_explicit(&mut self, ability_id:&str, binding:MachineBinding)
        ->Result<(),AbilityPackageError>{
        let record=self.abilities.get_mut(ability_id).ok_or(AbilityPackageError::UnknownAbility)?;
        if record.lifecycle!=AbilityLifecycle::Candidate{return Err(AbilityPackageError::InvalidLifecycle)}
        let target=&record.manifest.target;
        if !valid_id(&binding.machine_id)
            || target.machine_id.as_ref().is_some_and(|id| id!=&binding.machine_id)
            || target.resource!=binding.resource || target.operation!=binding.operation
            || target.adapter_id!=binding.adapter_id || target.adapter_version!=binding.adapter_version {
            return Err(AbilityPackageError::BindingMismatch);
        }
        record.binding=Some(binding);
        record.lifecycle=AbilityLifecycle::Bound;
        Ok(())
    }

    pub fn mark_tested(&mut self,ability_id:&str,evidence_digest:&str)->Result<(),AbilityPackageError>{
        if !valid_digest(evidence_digest){return Err(AbilityPackageError::InvalidEvidence)}
        let record=self.abilities.get_mut(ability_id).ok_or(AbilityPackageError::UnknownAbility)?;
        if record.lifecycle!=AbilityLifecycle::Bound || record.binding.is_none(){
            return Err(AbilityPackageError::InvalidLifecycle)
        }
        record.test_evidence_digest=Some(evidence_digest.to_owned());
        record.lifecycle=AbilityLifecycle::Tested;
        Ok(())
    }

    /// Active means locally tested and eligible for consideration, not authorized.
    pub fn activate(&mut self,ability_id:&str)->Result<(),AbilityPackageError>{
        let record=self.abilities.get_mut(ability_id).ok_or(AbilityPackageError::UnknownAbility)?;
        if record.lifecycle!=AbilityLifecycle::Tested{return Err(AbilityPackageError::InvalidLifecycle)}
        record.lifecycle=AbilityLifecycle::Active;
        Ok(())
    }

    pub fn demote(&mut self,ability_id:&str)->Result<(),AbilityPackageError>{
        let record=self.abilities.get_mut(ability_id).ok_or(AbilityPackageError::UnknownAbility)?;
        if record.lifecycle!=AbilityLifecycle::Active{return Err(AbilityPackageError::InvalidLifecycle)}
        record.lifecycle=AbilityLifecycle::Demoted;Ok(())
    }

    pub fn retire(&mut self,ability_id:&str)->Result<(),AbilityPackageError>{
        let record=self.abilities.get_mut(ability_id).ok_or(AbilityPackageError::UnknownAbility)?;
        record.lifecycle=AbilityLifecycle::Retired;Ok(())
    }

    pub fn get(&self,ability_id:&str)->Option<&AbilityRecord>{self.abilities.get(ability_id)}
    pub fn len(&self)->usize{self.abilities.len()}
    pub fn is_empty(&self)->bool{self.abilities.is_empty()}
}

fn valid_id(v:&str)->bool{
    !v.is_empty()&&v.len()<=128&&v.is_ascii()
        &&v.bytes().all(|b|b.is_ascii_alphanumeric()||b"._:-/".contains(&b))
}
fn valid_digest(v:&str)->bool{
    v.strip_prefix("sha256:").is_some_and(|h|h.len()==64
        &&h.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()))
}

#[cfg(test)]
mod tests{
    use super::*;
    use ed25519_dalek::{Signer,SigningKey};
    fn signing()->SigningKey{SigningKey::from_bytes(&[6;32])}
    fn manifest()->AbilityManifest{
        AbilityManifest{package_version:"venice-ability/1".into(),ability_id:"sensor.read".into(),
            ability_version:"1.0.0".into(),publisher_id:"publisher-a".into(),
            target:AbilityTarget{machine_id:Some("node-a".into()),resource:"sensor-1".into(),
                operation:"sensor.read".into(),adapter_id:"sensor-adapter".into(),adapter_version:"1.0.0".into()},
            risk_ceiling:Risk::Low,inputs:vec!["channel".into()],outputs:vec!["reading".into()],
            dependencies:vec![],schema_version:"capability/1".into()}
    }
    fn package(key:&SigningKey)->Vec<u8>{
        let manifest=manifest();let sig=key.sign(&manifest.canonical_bytes().unwrap());
        serde_json::to_vec(&SignedAbilityPackage{manifest,signature:URL_SAFE_NO_PAD.encode(sig.to_bytes())}).unwrap()
    }
    fn catalog(key:&SigningKey)->AbilityCatalog{
        AbilityCatalog::new(BTreeMap::from([("publisher-a".into(),key.verifying_key())]))
    }
    fn binding()->MachineBinding{
        MachineBinding{machine_id:"node-a".into(),resource:"sensor-1".into(),operation:"sensor.read".into(),
            adapter_id:"sensor-adapter".into(),adapter_version:"1.0.0".into()}
    }
    #[test]fn import_is_verified_and_remains_unbound_candidate(){
        let key=signing();let mut c=catalog(&key);let record=c.import_json(&package(&key)).unwrap();
        assert_eq!(record.lifecycle,AbilityLifecycle::Candidate);assert!(record.binding.is_none());
    }
    #[test]fn signature_tampering_and_unknown_publisher_are_rejected(){
        let key=signing();let mut c=catalog(&key);let mut bytes=package(&key);
        let marker=b"\\"signature\\":\\"";let start=bytes.windows(marker.len()).position(|w|w==marker).unwrap()+marker.len();bytes[start]=if bytes[start]==b'A'{b'B'}else{b'A'};
        assert!(c.import_json(&bytes).is_err());
        let mut unknown=AbilityCatalog::new(BTreeMap::new());
        assert_eq!(unknown.import_json(&package(&key)),Err(AbilityPackageError::UnknownPublisher));
    }
    #[test]fn duplicate_and_unknown_json_fields_are_rejected(){
        let key=signing();let mut c=catalog(&key);
        let duplicate=br#"{"manifest":{},"manifest":{},"signature":"x"}"#;
        assert_eq!(c.import_json(duplicate),Err(AbilityPackageError::InvalidEncoding));
        let mut m=manifest();let sig=key.sign(&m.canonical_bytes().unwrap());
        let mut value=serde_json::to_value(SignedAbilityPackage{manifest:m.clone(),signature:URL_SAFE_NO_PAD.encode(sig.to_bytes())}).unwrap();
        value["unexpected"]=serde_json::json!(true);
        assert_eq!(c.import_json(&serde_json::to_vec(&value).unwrap()),Err(AbilityPackageError::InvalidEncoding));
    }
    #[test]fn explicit_binding_is_required_and_must_match_exact_resource_and_adapter(){
        let key=signing();let mut c=catalog(&key);c.import_json(&package(&key)).unwrap();
        assert!(c.get("sensor.read").unwrap().binding.is_none());
        let mut wrong=binding();wrong.resource="sensor-2".into();
        assert_eq!(c.bind_explicit("sensor.read",wrong),Err(AbilityPackageError::BindingMismatch));
        c.bind_explicit("sensor.read",binding()).unwrap();
        assert_eq!(c.get("sensor.read").unwrap().lifecycle,AbilityLifecycle::Bound);
    }
    #[test]fn activation_requires_test_evidence_and_is_not_permission(){
        let key=signing();let mut c=catalog(&key);c.import_json(&package(&key)).unwrap();
        assert_eq!(c.activate("sensor.read"),Err(AbilityPackageError::InvalidLifecycle));
        c.bind_explicit("sensor.read",binding()).unwrap();
        assert_eq!(c.mark_tested("sensor.read","weak"),Err(AbilityPackageError::InvalidEvidence));
        c.mark_tested("sensor.read",&format!("sha256:{}", "b".repeat(64))).unwrap();
        c.activate("sensor.read").unwrap();
        assert_eq!(c.get("sensor.read").unwrap().lifecycle,AbilityLifecycle::Active);
        // No method in AbilityCatalog issues a grant or invokes a machine.
    }
    #[test]fn package_size_is_bounded(){
        let key=signing();let mut c=catalog(&key);
        assert_eq!(c.import_json(&vec![0;MAX_PACKAGE_BYTES+1]),Err(AbilityPackageError::TooLarge));
    }
}
