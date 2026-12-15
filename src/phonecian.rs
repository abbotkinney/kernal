//! Phonecian Supervisor signed execution-grant verification.
//!
//! The signature authenticates the exact canonical JSON payload. A separate
//! status provider must query the Supervisor's live revocation/lease endpoint;
//! signature validity alone does not prove that a grant remains active.
use crate::execution_gate::{ExecutionGrant, ExecutionTarget, Risk};
use base64::{engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD}, Engine as _};
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::Duration;
use std::io::Read;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionGrantPayload {
    pub grant_id: String,
    pub issuer: String,
    pub subject_node: String,
    pub target: ExecutionTarget,
    pub risk_ceiling: Risk,
    pub expires_at: u64,
    pub fencing_epoch: u64,
    pub lease_id: String,
    pub worker_id: String,
}

impl ExecutionGrantPayload {
    pub fn validate(&self, now: u64) -> Result<(), GrantVerificationError> {
        if self.issuer != "phonecian-supervisor"
            || !valid_id(&self.grant_id)
            || !valid_id(&self.worker_id)
            || !valid_id(&self.lease_id)
            || !valid_id(&self.subject_node)
            || self.expires_at <= now
            || self.fencing_epoch == 0
            || self.risk_ceiling != Risk::Low
            || self.target.machine_id != self.subject_node
        {
            return Err(GrantVerificationError::InvalidPayload);
        }
        self.target.validate().map_err(|_| GrantVerificationError::InvalidPayload)?;
        Ok(())
    }

    pub fn to_execution_grant(&self) -> ExecutionGrant {
        ExecutionGrant {
            grant_id: self.grant_id.clone(),
            issuer: self.issuer.clone(),
            subject_node: self.subject_node.clone(),
            target: self.target.clone(),
            risk_ceiling: self.risk_ceiling,
            expires_at: self.expires_at,
            fencing_epoch: self.fencing_epoch,
        }
    }

    /// serde struct field order is the canonical signing order shared with the
    /// Supervisor worker's insertion-ordered JSON.stringify(payload).
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, GrantVerificationError> {
        serde_json::to_vec(self).map_err(|_| GrantVerificationError::InvalidPayload)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedExecutionGrant {
    pub key_id: String,
    pub payload: ExecutionGrantPayload,
    /// Base64url without padding, as returned by the Phonecian Worker.
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GrantVerificationError {
    InvalidPayload,
    UnknownKey,
    InvalidSignatureEncoding,
    InvalidSignature,
    RevokedOrInactive,
    StatusUnavailable,
}
impl std::fmt::Display for GrantVerificationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for GrantVerificationError {}

/// Decode the public key returned by /.well-known/phonecian-execution-key.
pub fn decode_supervisor_public_key(encoded:&str)->Result<VerifyingKey,GrantVerificationError>{
    let bytes=STANDARD.decode(encoded).or_else(|_|STANDARD_NO_PAD.decode(encoded))
        .or_else(|_|URL_SAFE.decode(encoded)).or_else(|_|URL_SAFE_NO_PAD.decode(encoded))
        .map_err(|_|GrantVerificationError::InvalidSignatureEncoding)?;
    let raw:[u8;32]=bytes.try_into().map_err(|_|GrantVerificationError::InvalidSignatureEncoding)?;
    VerifyingKey::from_bytes(&raw).map_err(|_|GrantVerificationError::InvalidSignatureEncoding)
}

pub fn keyring_from_public_keys<I>(entries:I)->Result<BTreeMap<String,VerifyingKey>,GrantVerificationError>
where I:IntoIterator<Item=(String,String)> {
    let mut keys=BTreeMap::new();
    for (key_id,encoded) in entries {
        if !valid_id(&key_id)||keys.insert(key_id,decode_supervisor_public_key(&encoded)?).is_some(){
            return Err(GrantVerificationError::UnknownKey)
        }
    }
    Ok(keys)
}

pub trait RevocationStatus: Send + Sync {
    /// Must query the authoritative Supervisor status endpoint. Return false
    /// for revoked, expired, released, disabled, or superseded grants.
    fn is_active(
        &self,
        grant_id: &str,
        worker_id: &str,
        lease_id: &str,
        now: u64,
    ) -> Result<bool, String>;
    /// Atomically consume the grant at the authoritative Supervisor before execution.
    fn consume_once(&self, grant_id:&str, worker_id:&str, lease_id:&str, now:u64)->Result<bool,String>;
}

pub trait GrantAuthority: Send + Sync {
    fn verify(&self, grant: &SignedExecutionGrant, now: u64) -> Result<(), GrantVerificationError>;
    fn consume_once(&self, grant:&SignedExecutionGrant, now:u64)->Result<(),GrantVerificationError>;
}

pub struct PhonecianGrantAuthority<R: RevocationStatus> {
    keys: BTreeMap<String, VerifyingKey>,
    status: R,
}

impl<R: RevocationStatus> PhonecianGrantAuthority<R> {
    pub fn new(keys: BTreeMap<String, VerifyingKey>, status: R) -> Self {
        Self { keys, status }
    }
}

impl<R: RevocationStatus> GrantAuthority for PhonecianGrantAuthority<R> {
    fn verify(&self, grant: &SignedExecutionGrant, now: u64) -> Result<(), GrantVerificationError> {
        grant.payload.validate(now)?;
        if !valid_id(&grant.key_id) {
            return Err(GrantVerificationError::UnknownKey);
        }
        let key = self.keys.get(&grant.key_id).ok_or(GrantVerificationError::UnknownKey)?;
        let signature_bytes = URL_SAFE_NO_PAD.decode(&grant.signature)
            .map_err(|_| GrantVerificationError::InvalidSignatureEncoding)?;
        let signature_array: [u8; 64] = signature_bytes.try_into()
            .map_err(|_| GrantVerificationError::InvalidSignatureEncoding)?;
        let signature = Signature::from_bytes(&signature_array);
        let canonical = grant.payload.canonical_bytes()?;
        key.verify(&canonical, &signature)
            .map_err(|_| GrantVerificationError::InvalidSignature)?;
        match self.status.is_active(
            &grant.payload.grant_id,
            &grant.payload.worker_id,
            &grant.payload.lease_id,
            now,
        ) {
            Ok(true) => Ok(()),
            Ok(false) => Err(GrantVerificationError::RevokedOrInactive),
            Err(_) => Err(GrantVerificationError::StatusUnavailable),
        }
    }
    fn consume_once(&self,grant:&SignedExecutionGrant,now:u64)->Result<(),GrantVerificationError>{
        self.verify(grant,now)?;
        match self.status.consume_once(&grant.payload.grant_id,&grant.payload.worker_id,&grant.payload.lease_id,now){
            Ok(true)=>Ok(()),Ok(false)=>Err(GrantVerificationError::RevokedOrInactive),
            Err(_)=>Err(GrantVerificationError::StatusUnavailable),
        }
    }
}


/// HTTPS client for the Supervisor's live grant-status endpoint.
/// The worker token is a least-privilege Phonecian worker credential, not an admin token.
pub struct SupervisorHttpStatusClient {
    base_url: String,
    worker_token: String,
    agent: ureq::Agent,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StatusResponse {
    grant_id: String,
    worker_id: String,
    lease_id: String,
    active: bool,
    expires_at: u64,
    fencing_epoch: u64,
    current_epoch: Option<u64>,
    #[serde(rename = "reason")]
    _reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsumeResponse { grant_id:String, worker_id:String, consumed:bool, #[serde(rename="consumed_at")] _consumed_at:String }
\nimpl SupervisorHttpStatusClient {
    pub fn new(base_url: &str, worker_token: impl Into<String>) -> Result<Self, String> {
        let base = base_url.trim_end_matches('/');
        let authority = base.strip_prefix("https://").ok_or_else(|| "Supervisor URL must use HTTPS".to_owned())?;
        if authority.is_empty() || authority.contains('@') || authority.bytes().any(|b| b.is_ascii_whitespace())
            || authority.contains('?') || authority.contains('#') || authority.contains('/') {
            return Err("Supervisor URL must be an HTTPS origin without credentials or path".into());
        }
        let token = worker_token.into();
        if token.len() < 32 { return Err("Phonecian worker token is too short".into()); }
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(3))
            .timeout_read(Duration::from_secs(3))
            .timeout_write(Duration::from_secs(3))
            .build();
        Ok(Self { base_url: base.to_owned(), worker_token: token, agent })
    }
}

impl RevocationStatus for SupervisorHttpStatusClient {
    fn is_active(&self, grant_id: &str, worker_id: &str, lease_id: &str, now: u64) -> Result<bool, String> {
        if !valid_id(grant_id) || !valid_id(worker_id) || !valid_id(lease_id) {
            return Ok(false);
        }
        let url = format!("{}/v1/supervisor/execution-grants/{}/status", self.base_url, grant_id);
        let response = match self.agent.get(&url)
            .set("Authorization", &format!("Bearer {}", self.worker_token))
            .set("Accept", "application/json")
            .call() {
                Ok(response) => response,
                Err(ureq::Error::Status(404, _)) => return Ok(false),
                Err(error) => return Err(format!("Supervisor status request failed: {error}")),
            };
        let mut reader=response.into_reader();
        let mut bytes=Vec::new();
        reader.take(8193).read_to_end(&mut bytes).map_err(|error|format!("Supervisor status response read failed: {error}"))?;
        if bytes.len()>8192{return Err("Supervisor status response exceeds size limit".into())}
        let status: StatusResponse=serde_json::from_slice(&bytes)
            .map_err(|error|format!("Supervisor status response invalid: {error}"))?;
        Ok(status.grant_id == grant_id && status.worker_id == worker_id
            && status.lease_id == lease_id && status.active
            && status.expires_at > now && status.current_epoch == Some(status.fencing_epoch))
    }

    fn consume_once(&self,grant_id:&str,worker_id:&str,lease_id:&str,_now:u64)->Result<bool,String>{
        if !valid_id(grant_id)||!valid_id(worker_id)||!valid_id(lease_id){return Ok(false)}
        let url=format!("{}/v1/supervisor/execution-grants/{}/consume",self.base_url,grant_id);
        let response=match self.agent.post(&url)
            .set("Authorization",&format!("Bearer {}",self.worker_token))
            .set("Accept","application/json").set("Content-Type","application/json")
            .send_string("{}"){
                Ok(response)=>response,
                Err(ureq::Error::Status(404,_))|Err(ureq::Error::Status(409,_))=>return Ok(false),
                Err(error)=>return Err(format!("Supervisor grant-consume request failed: {error}")),
            };
        let mut reader=response.into_reader();let mut bytes=Vec::new();
        reader.take(8193).read_to_end(&mut bytes).map_err(|error|format!("Supervisor consume response read failed: {error}"))?;
        if bytes.len()>8192{return Err("Supervisor consume response exceeds size limit".into())}
        let consumed:ConsumeResponse=serde_json::from_slice(&bytes)
            .map_err(|error|format!("Supervisor consume response invalid: {error}"))?;
        Ok(consumed.consumed&&consumed.grant_id==grant_id&&consumed.worker_id==worker_id)
    }
}
fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    struct Status(bool);
    impl RevocationStatus for Status {
        fn is_active(&self, _: &str, _: &str, _: &str, _: u64) -> Result<bool, String> { Ok(self.0) }
        fn consume_once(&self,_:&str,_:&str,_:&str,_:u64)->Result<bool,String>{Ok(self.0)}
    }
    fn payload() -> ExecutionGrantPayload {
        ExecutionGrantPayload {
            grant_id: "grant-1".into(), issuer: "phonecian-supervisor".into(),
            subject_node: "node-a".into(),
            target: ExecutionTarget { machine_id:"node-a".into(), resource:"resource-a".into(),
                operation:"sensor.read".into(), parameters_digest:format!("sha256:{}", "a".repeat(64)),
                adapter_id:"adapter".into(), adapter_version:"1".into() },
            risk_ceiling:Risk::Low, expires_at:100, fencing_epoch:7,
            lease_id:"lease-1".into(), worker_id:"worker-1".into(),
        }
    }
    fn envelope(key: &SigningKey) -> SignedExecutionGrant {
        let payload=payload();
        let signature=key.sign(&payload.canonical_bytes().unwrap());
        SignedExecutionGrant { key_id:"key-1".into(), payload,
            signature:URL_SAFE_NO_PAD.encode(signature.to_bytes()) }
    }
    fn authority(key: &SigningKey, active: bool) -> PhonecianGrantAuthority<Status> {
        PhonecianGrantAuthority::new(
            BTreeMap::from([("key-1".into(), key.verifying_key())]), Status(active))
    }
    #[test] fn node_webcrypto_json_fixture_matches_rust_canonical_signature() {
        #[derive(Deserialize)]
        struct Fixture {
            key_id: String,
            public_key: String,
            payload: ExecutionGrantPayload,
            signature: String,
            canonical_json: String,
        }
        let fixture: Fixture = serde_json::from_str(include_str!("../tests/fixtures/phonecian_execution_grant_v1.json")).unwrap();
        assert_eq!(String::from_utf8(fixture.payload.canonical_bytes().unwrap()).unwrap(), fixture.canonical_json);
        let public: [u8;32] = URL_SAFE_NO_PAD.decode(fixture.public_key).unwrap().try_into().unwrap();
        let key = VerifyingKey::from_bytes(&public).unwrap();
        let authority = PhonecianGrantAuthority::new(
            BTreeMap::from([(fixture.key_id.clone(), key)]), Status(true));
        let signed = SignedExecutionGrant {
            key_id: fixture.key_id, payload: fixture.payload, signature: fixture.signature,
        };
        assert!(authority.verify(&signed, 1).is_ok());
    }
    #[test] fn valid_signature_and_live_status_are_both_required() {
        let key=SigningKey::from_bytes(&[7;32]);
        assert!(authority(&key,true).verify(&envelope(&key),10).is_ok());
        assert_eq!(authority(&key,false).verify(&envelope(&key),10),Err(GrantVerificationError::RevokedOrInactive));
    }
    #[test] fn tampered_payload_is_rejected() {
        let key=SigningKey::from_bytes(&[7;32]);let mut grant=envelope(&key);
        grant.payload.target.operation="motor.start".into();
        assert_eq!(authority(&key,true).verify(&grant,10),Err(GrantVerificationError::InvalidSignature));
    }
    #[test] fn expired_or_non_low_risk_grants_are_rejected() {
        let key=SigningKey::from_bytes(&[7;32]);let mut grant=envelope(&key);
        assert_eq!(authority(&key,true).verify(&grant,100),Err(GrantVerificationError::InvalidPayload));
        grant=envelope(&key);grant.payload.risk_ceiling=Risk::High;
        assert_eq!(authority(&key,true).verify(&grant,10),Err(GrantVerificationError::InvalidPayload));
    }
    #[test] fn unknown_key_and_bad_signature_encoding_fail_closed() {
        let key=SigningKey::from_bytes(&[7;32]);let mut grant=envelope(&key);
        grant.key_id="unknown".into();
        assert_eq!(authority(&key,true).verify(&grant,10),Err(GrantVerificationError::UnknownKey));
        grant=envelope(&key);grant.signature="%%%".into();
        assert_eq!(authority(&key,true).verify(&grant,10),Err(GrantVerificationError::InvalidSignatureEncoding));
    }
    #[test] fn supervisor_public_key_loader_accepts_standard_and_urlsafe_base64() {
        let key=SigningKey::from_bytes(&[7;32]);
        let standard=base64::engine::general_purpose::STANDARD.encode(key.verifying_key().to_bytes());
        let urlsafe=URL_SAFE_NO_PAD.encode(key.verifying_key().to_bytes());
        assert_eq!(decode_supervisor_public_key(&standard).unwrap(),key.verifying_key());
        assert_eq!(decode_supervisor_public_key(&urlsafe).unwrap(),key.verifying_key());
        assert!(keyring_from_public_keys(vec![("key-1".into(),urlsafe)]).is_ok());
    }
    #[test] fn supervisor_status_client_requires_https_and_worker_token() {
        assert!(SupervisorHttpStatusClient::new("http://supervisor.example", "x".repeat(40)).is_err());
        assert!(SupervisorHttpStatusClient::new("https://supervisor.example", "short").is_err());
        assert!(SupervisorHttpStatusClient::new("https://user@supervisor.example", "x".repeat(40)).is_err());
        assert!(SupervisorHttpStatusClient::new("https://supervisor.example", "x".repeat(40)).is_ok());
    }
    #[test] fn unavailable_status_service_is_not_treated_as_active() {
        struct Offline;
        impl RevocationStatus for Offline {
            fn is_active(&self,_:&str,_:&str,_:&str,_:u64)->Result<bool,String>{Err("offline".into())}
            fn consume_once(&self,_:&str,_:&str,_:&str,_:u64)->Result<bool,String>{Err("offline".into())}
        }
        let key=SigningKey::from_bytes(&[7;32]);
        let auth=PhonecianGrantAuthority::new(BTreeMap::from([("key-1".into(),key.verifying_key())]),Offline);
        assert_eq!(auth.verify(&envelope(&key),10),Err(GrantVerificationError::StatusUnavailable));
    }
}
