//! Fail-closed execution authorization primitives.
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)] pub enum Risk { Low, Medium, High }
#[derive(Clone, Debug, PartialEq, Eq)] pub struct ExecutionTarget { pub machine_id:String, pub resource:String, pub operation:String, pub parameters_digest:String }
#[derive(Clone, Debug, PartialEq, Eq)] pub struct ExecutionGrant { pub grant_id:String, pub subject_node:String, pub target:ExecutionTarget, pub expires_at:u64, pub fencing_epoch:u64 }
#[derive(Clone, Debug, PartialEq, Eq)] pub enum GateError { AutomaticExecutionDisabled, RiskTooHigh, MissingGrant, GrantMismatch, GrantExpired, StaleEpoch, ReplayedGrant, RevokedGrant, ClockMovedBackwards, InvalidGrant }
#[derive(Clone, Debug, PartialEq, Eq)] pub struct Permit { pub grant_id:Option<String>, pub target:ExecutionTarget, pub fencing_epoch:u64 }
/// Local enforcement only. The host MUST authenticate Supervisor grants and check revocation before passing them here.
pub struct ExecutionGate { node_id:String, automatic_enabled:bool, max_automatic_risk:Risk, current_epoch:u64, last_tick:u64, consumed:BTreeSet<String>, revoked:BTreeSet<String> }
impl ExecutionGate {
 pub fn new(node_id:impl Into<String>)->Self { Self { node_id:node_id.into(), automatic_enabled:false, max_automatic_risk:Risk::Low, current_epoch:0, last_tick:0, consumed:BTreeSet::new(), revoked:BTreeSet::new() } }
 pub fn configure_automatic(&mut self,enabled:bool,max_risk:Risk){self.automatic_enabled=enabled;self.max_automatic_risk=max_risk;}
 pub fn set_epoch(&mut self,epoch:u64){self.current_epoch=epoch;}
 pub fn revoke(&mut self,id:impl Into<String>){self.revoked.insert(id.into());}
 pub fn authorize(&mut self,target:&ExecutionTarget,risk:Risk,now:u64,grant:Option<&ExecutionGrant>)->Result<Permit,GateError>{
  if now<self.last_tick{return Err(GateError::ClockMovedBackwards)} self.last_tick=now;
  if self.automatic_enabled && risk<=self.max_automatic_risk{return Ok(Permit{grant_id:None,target:target.clone(),fencing_epoch:self.current_epoch})}
  let g=grant.ok_or(GateError::MissingGrant)?;
  if g.grant_id.trim().is_empty()||g.subject_node!=self.node_id{return Err(GateError::InvalidGrant)}
  if self.revoked.contains(&g.grant_id){return Err(GateError::RevokedGrant)}
  if self.consumed.contains(&g.grant_id){return Err(GateError::ReplayedGrant)}
  if g.target!=*target{return Err(GateError::GrantMismatch)}
  if now>g.expires_at{return Err(GateError::GrantExpired)}
  if g.fencing_epoch!=self.current_epoch{return Err(GateError::StaleEpoch)}
  self.consumed.insert(g.grant_id.clone());
  Ok(Permit{grant_id:Some(g.grant_id.clone()),target:target.clone(),fencing_epoch:self.current_epoch})
 }
}
#[cfg(test)] mod tests { use super::*;
 fn target()->ExecutionTarget{ExecutionTarget{machine_id:"motor-01".into(),resource:"coil:10".into(),operation:"motor.start".into(),parameters_digest:"sha256:abc".into()}}
 fn grant()->ExecutionGrant{ExecutionGrant{grant_id:"grant-1".into(),subject_node:"node-a".into(),target:target(),expires_at:50,fencing_epoch:7}}
 #[test] fn default_denies_ungranted_execution(){let mut g=ExecutionGate::new("node-a");assert_eq!(g.authorize(&target(),Risk::Low,1,None),Err(GateError::MissingGrant));}
 #[test] fn grant_is_exact_and_single_use(){let mut gate=ExecutionGate::new("node-a");gate.set_epoch(7);let grant=grant();assert!(gate.authorize(&target(),Risk::High,2,Some(&grant)).is_ok());assert_eq!(gate.authorize(&target(),Risk::High,3,Some(&grant)),Err(GateError::ReplayedGrant));}
 #[test] fn target_and_revocation_are_enforced(){let mut gate=ExecutionGate::new("node-a");gate.set_epoch(7);let grant=grant();let mut other=target();other.machine_id="motor-02".into();assert_eq!(gate.authorize(&other,Risk::High,2,Some(&grant)),Err(GateError::GrantMismatch));gate.revoke("grant-1");assert_eq!(gate.authorize(&target(),Risk::High,2,Some(&grant)),Err(GateError::RevokedGrant));}
 #[test] fn expiry_subject_and_epoch_are_enforced(){let mut gate=ExecutionGate::new("node-a");gate.set_epoch(7);let mut grant=grant();assert_eq!(gate.authorize(&target(),Risk::High,51,Some(&grant)),Err(GateError::GrantExpired));grant.expires_at=80;grant.subject_node="node-b".into();assert_eq!(gate.authorize(&target(),Risk::High,52,Some(&grant)),Err(GateError::InvalidGrant));grant.subject_node="node-a".into();grant.fencing_epoch=6;assert_eq!(gate.authorize(&target(),Risk::High,53,Some(&grant)),Err(GateError::StaleEpoch));}
 #[test] fn automatic_execution_is_explicit_and_risk_limited(){let mut gate=ExecutionGate::new("node-a");gate.configure_automatic(true,Risk::Low);assert!(gate.authorize(&target(),Risk::Low,1,None).is_ok());assert_eq!(gate.authorize(&target(),Risk::Medium,2,None),Err(GateError::MissingGrant));}
 #[test] fn backwards_clock_is_rejected(){let mut gate=ExecutionGate::new("node-a");assert_eq!(gate.authorize(&target(),Risk::Low,10,None),Err(GateError::MissingGrant));assert_eq!(gate.authorize(&target(),Risk::Low,9,None),Err(GateError::ClockMovedBackwards));}
}
