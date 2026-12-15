//! Pointer/Echo/Execute/Verify/Receipt protocol validation primitives.
//! Execution itself remains owned by an explicitly integrated machine adapter.
use crate::execution_gate::ExecutionTarget;
use crate::digest::sha256_fields;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer { pub request_id:String, pub requester_node:String, pub target:ExecutionTarget, pub pre_state_digest:String, pub fencing_epoch:u64, pub issued_at:u64, pub expires_at:u64 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Echo { pub request_id:String, pub target:ExecutionTarget, pub pre_state_digest:String, pub fencing_epoch:u64, pub observer_id:String, pub observed_at:u64, pub evidence_digest:String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verification { pub observer_id:String, pub observed_at:u64, pub post_state_digest:String, pub evidence_digest:String, pub passed:bool }
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt { pub request_id:String, pub grant_id:String, pub target:ExecutionTarget, pub fencing_epoch:u64, pub pre_state_digest:String, pub post_state_digest:String, pub adapter_id:String, pub adapter_version:String, pub verification_observer:String, pub verification_evidence:String, pub passed:bool, pub record_digest:String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MepError { InvalidPointer, ExpiredPointer, PointerMismatch, SameObserver, InvalidEvidence, VerificationFailed, MissingGrant }
impl std::fmt::Display for MepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for MepError {}
impl Pointer {
 pub fn validate(&self)->Result<(),MepError>{
  self.target.validate().map_err(|_|MepError::InvalidPointer)?;
  if self.request_id.trim().is_empty()||self.requester_node.trim().is_empty()||!valid_sha256(&self.pre_state_digest)||self.expires_at<=self.issued_at{return Err(MepError::InvalidPointer)} Ok(())
 }
 /// Echo is a read-back acknowledgement, not proof of authorization or truth.
 pub fn validate_echo(&self,e:&Echo,now:u64)->Result<(),MepError>{
  self.validate()?; if now>=self.expires_at{return Err(MepError::ExpiredPointer)}
  if e.request_id!=self.request_id||e.target!=self.target||e.pre_state_digest!=self.pre_state_digest||e.fencing_epoch!=self.fencing_epoch||e.observed_at<self.issued_at||e.observed_at>now{return Err(MepError::PointerMismatch)}
  if e.observer_id.trim().is_empty()||e.observer_id==self.requester_node{return Err(MepError::SameObserver)}
  if !valid_sha256(&e.evidence_digest){return Err(MepError::InvalidEvidence)} Ok(())
 }
}
/// Metadata validation only; signature and durable append-only storage are host responsibilities.
pub fn valid_sha256(value:&str)->bool{
 value.strip_prefix("sha256:").is_some_and(|h|h.len()==64&&h.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()))
}
pub(crate) fn make_receipt(p:&Pointer,grant_id:&str,v:&Verification)->Result<Receipt,MepError>{
 p.validate()?; if grant_id.trim().is_empty(){return Err(MepError::MissingGrant)}
 if v.observer_id.trim().is_empty()||v.observer_id==p.requester_node||v.observed_at<p.issued_at||!valid_sha256(&v.post_state_digest)||!valid_sha256(&v.evidence_digest){return Err(MepError::InvalidEvidence)}
 if !v.passed{return Err(MepError::VerificationFailed)}
 Ok(Receipt{request_id:p.request_id.clone(),grant_id:grant_id.into(),target:p.target.clone(),fencing_epoch:p.fencing_epoch,pre_state_digest:p.pre_state_digest.clone(),post_state_digest:v.post_state_digest.clone(),adapter_id:p.target.adapter_id.clone(),adapter_version:p.target.adapter_version.clone(),verification_observer:v.observer_id.clone(),verification_evidence:v.evidence_digest.clone(),passed:true,record_digest:sha256_fields("mep-receipt-v1", &[&p.request_id,grant_id,&p.target.machine_id,&p.target.resource,&p.target.operation,&p.target.parameters_digest,&p.target.adapter_id,&p.target.adapter_version,&p.pre_state_digest,&v.post_state_digest,&v.observer_id,&v.evidence_digest,&p.fencing_epoch.to_string()])})
}
#[cfg(test)] mod tests{
 use super::*;
 fn pointer()->Pointer{Pointer{request_id:"req-1".into(),requester_node:"node-a".into(),target:ExecutionTarget{machine_id:"m1".into(),resource:"sensor/1".into(),operation:"read".into(),parameters_digest:format!("sha256:{}", "a".repeat(64)),adapter_id:"adapter".into(),adapter_version:"1".into()},pre_state_digest:format!("sha256:{}", "b".repeat(64)),fencing_epoch:4,issued_at:10,expires_at:30}}
 #[test] fn echo_matches_pointer_and_requires_distinct_observer(){let p=pointer();let e=Echo{request_id:"req-1".into(),target:p.target.clone(),pre_state_digest:p.pre_state_digest.clone(),fencing_epoch:4,observer_id:"node-b".into(),observed_at:12,evidence_digest:format!("sha256:{}", "c".repeat(64))};assert!(p.validate_echo(&e,13).is_ok());assert_eq!(p.validate_echo(&e,30),Err(MepError::ExpiredPointer));let mut same=e.clone();same.observer_id="node-a".into();assert_eq!(p.validate_echo(&same,13),Err(MepError::SameObserver));}
 #[test] fn echo_rejects_target_substitution(){let p=pointer();let mut e=Echo{request_id:"req-1".into(),target:p.target.clone(),pre_state_digest:p.pre_state_digest.clone(),fencing_epoch:4,observer_id:"node-b".into(),observed_at:12,evidence_digest:"sha256:e".into()};e.target.operation="erase".into();assert_eq!(p.validate_echo(&e,13),Err(MepError::PointerMismatch));}
 #[test] fn receipt_requires_grant_and_successful_verification(){let p=pointer();let v=Verification{observer_id:"node-b".into(),observed_at:15,post_state_digest:format!("sha256:{}", "d".repeat(64)),evidence_digest:format!("sha256:{}", "e".repeat(64)),passed:true};assert_eq!(make_receipt(&p,"",&v),Err(MepError::MissingGrant));let r=make_receipt(&p,"grant-1",&v).unwrap();assert_eq!(r.adapter_version,"1");assert!(r.passed);let mut failed=v.clone();failed.passed=false;assert_eq!(make_receipt(&p,"grant-1",&failed),Err(MepError::VerificationFailed));let mut same=v;same.observer_id="node-a".into();assert_eq!(make_receipt(&p,"grant-1",&same),Err(MepError::InvalidEvidence));}
}
