//! Concrete and typed adapters for LWeb, RP13, RP13E and Venice Oracle/SRR.
//!
//! These adapters return resource references, relationship assertions and
//! parsed intents. None of them grants permission or executes an operation.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::Read;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LWebResourceDescriptor {
    pub uri: String,
    pub content_id: String,
    pub schema_version: String,
    pub publisher_id: String,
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LWebResolveResponse {
    uri:String, content_id:String, schema_version:String, publisher_id:String,
    generation:u64, expires_at:u64,
}

/// HTTP client for a local loopback lwebd instance or an HTTPS reverse proxy.
pub struct LWebHttpClient { base_url:String, bearer:Option<String>, agent:ureq::Agent }
impl LWebHttpClient {
    pub fn new(base_url:&str)->Result<Self,AdapterError>{Self::build(base_url,None)}
    pub fn new_with_bearer(base_url:&str,token:impl Into<String>)->Result<Self,AdapterError>{
        let token=token.into();if token.len()<32{return Err(AdapterError::InvalidReference)}
        Self::build(base_url,Some(token))
    }
    fn build(base_url:&str,bearer:Option<String>)->Result<Self,AdapterError>{
        let base=base_url.trim_end_matches('/');
        validate_local_or_https_origin(base)?;
        let agent=ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(3))
            .timeout_read(Duration::from_secs(3)).timeout_write(Duration::from_secs(3)).build();
        Ok(Self{base_url:base.to_owned(),bearer,agent})
    }
}
impl LWebResolver for LWebHttpClient {
    fn resolve(&self,uri:&str,now:u64)->Result<LWebResourceDescriptor,AdapterError>{
        if !uri.starts_with("lweb://")||uri.len()>512{return Err(AdapterError::InvalidReference)}
        let url=format!("{}/v1/resolve?uri={}&now={}",self.base_url,encode_query_component(uri),now);
        let mut request=self.agent.get(&url).set("Accept","application/json");
        if let Some(token)=&self.bearer{request=request.set("Authorization",&format!("Bearer {token}"));}
        let response=match request.call(){
            Ok(r)=>r,
            Err(ureq::Error::Status(404,_))=>return Err(AdapterError::NotFound),
            Err(ureq::Error::Status(410,_))=>return Err(AdapterError::Expired),
            Err(ureq::Error::Status(409,_))=>return Err(AdapterError::InvalidReference),
            Err(ureq::Error::Status(400,_))=>return Err(AdapterError::InvalidReference),
            Err(_)=>return Err(AdapterError::RegistryUnavailable),
        };
        let value:LWebResolveResponse=read_json_bounded(response,16*1024)?;
        if value.uri!=uri||!valid_sha256(&value.content_id)||value.expires_at<=now
            ||value.publisher_id.is_empty()||value.schema_version.is_empty(){
            return Err(AdapterError::IntegrityFailure)
        }
        Ok(LWebResourceDescriptor{uri:value.uri,content_id:value.content_id,
            schema_version:value.schema_version,publisher_id:value.publisher_id,
            generation:value.generation,expires_at:value.expires_at})
    }
}
fn validate_local_or_https_origin(base:&str)->Result<(),AdapterError>{
    let rest=if let Some(v)=base.strip_prefix("https://"){v}
        else if let Some(v)=base.strip_prefix("http://"){v}
        else{return Err(AdapterError::InvalidReference)};
    let authority=rest.split('/').next().unwrap_or("");
    let local=authority=="localhost"||authority.starts_with("localhost:")
        ||authority=="127.0.0.1"||authority.starts_with("127.0.0.1:")
        ||authority=="[::1]"||authority.starts_with("[::1]:");
    if authority.is_empty()||authority.contains('@')||authority.contains('?')||authority.contains('#')
        ||authority.bytes().any(|b|b.is_ascii_whitespace())||rest.contains('?')||rest.contains('#')
        ||(base.starts_with("http://")&&!local)||rest.contains('/'){
        return Err(AdapterError::InvalidReference)
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SrrTerm {
    Iri(String),
    Literal { value: String, datatype: Option<String>, language: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SrrProvenance {
    pub asserted_by: String,
    pub asserted_at: u64,
    pub source_ref: String,
    pub schema_version: String,
    pub evidence_digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SrrQueryResponse { assertions: Vec<SrrAssertion> }

/// Read-only HTTP adapter for the Oracle SRR loopback/HTTPS query API.
pub struct SrrHttpClient {
    base_url: String,
    bearer: Option<String>,
    agent: ureq::Agent,
}
impl SrrHttpClient {
    pub fn new(base_url:&str)->Result<Self,AdapterError>{Self::build(base_url,None)}
    pub fn new_with_bearer(base_url:&str,token:impl Into<String>)->Result<Self,AdapterError>{
        let token=token.into();if token.len()<32{return Err(AdapterError::InvalidReference)}
        Self::build(base_url,Some(token))
    }
    fn build(base_url:&str,bearer:Option<String>)->Result<Self,AdapterError>{
        let base=base_url.trim_end_matches('/');
        validate_local_or_https_origin(base)?;
        let agent=ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(3))
            .timeout_read(Duration::from_secs(3)).timeout_write(Duration::from_secs(3)).build();
        Ok(Self{base_url:base.to_owned(),bearer,agent})
    }
    fn query(&self,direction:&str,term:&SrrTerm,limit:usize)->Result<Vec<SrrAssertion>,AdapterError>{
        if !(1..=100).contains(&limit)||term_text_len(term)>1024{return Err(AdapterError::QueryLimitExceeded)}
        let mut pairs=Vec::new();
        match term{
            SrrTerm::Iri(value)=>{pairs.push(("kind","iri".to_owned()));pairs.push(("value",value.clone()));}
            SrrTerm::Literal{value,datatype,language}=>{
                pairs.push(("kind","literal".to_owned()));pairs.push(("value",value.clone()));
                if let Some(v)=datatype{pairs.push(("datatype",v.clone()));}
                if let Some(v)=language{pairs.push(("language",v.clone()));}
            }
        }
        pairs.push(("limit",limit.to_string()));
        let query=pairs.iter().map(|(k,v)|format!("{k}={}",encode_query_component(v))).collect::<Vec<_>>().join("&");
        let url=format!("{}/v1/srr/{direction}?{query}",self.base_url);
        let mut request=self.agent.get(&url).set("Accept","application/json");
        if let Some(token)=&self.bearer{request=request.set("Authorization",&format!("Bearer {token}"));}
        let response=match request.call(){
            Ok(r)=>r,
            Err(ureq::Error::Status(404,_))=>return Err(AdapterError::NotFound),
            Err(ureq::Error::Status(400,_))=>return Err(AdapterError::InvalidReference),
            Err(_)=>return Err(AdapterError::RegistryUnavailable),
        };
        let body:SrrQueryResponse=read_json_bounded(response,2*1024*1024)?;
        if body.assertions.len()>limit{return Err(AdapterError::QueryLimitExceeded)}
        Ok(body.assertions)
    }
}
impl SrrRelationshipRegistry for SrrHttpClient {
    fn by_subject(&self,t:&SrrTerm,l:usize)->Result<Vec<SrrAssertion>,AdapterError>{self.query("subject",t,l)}
    fn by_object(&self,t:&SrrTerm,l:usize)->Result<Vec<SrrAssertion>,AdapterError>{self.query("object",t,l)}
    fn by_predicate(&self,t:&SrrTerm,l:usize)->Result<Vec<SrrAssertion>,AdapterError>{self.query("predicate",t,l)}
}
fn read_json_bounded<T:DeserializeOwned>(response:ureq::Response,max:usize)->Result<T,AdapterError>{
    let mut reader=response.into_reader();let mut bytes=Vec::new();
    reader.take((max+1) as u64).read_to_end(&mut bytes).map_err(|_|AdapterError::RegistryUnavailable)?;
    if bytes.len()>max{return Err(AdapterError::QueryLimitExceeded)}
    serde_json::from_slice(&bytes).map_err(|_|AdapterError::RegistryUnavailable)
}
fn term_text_len(term:&SrrTerm)->usize{match term{SrrTerm::Iri(v)=>v.len(),SrrTerm::Literal{value,datatype,language}=>value.len()+datatype.as_ref().map_or(0,String::len)+language.as_ref().map_or(0,String::len)}}
fn encode_query_component(value:&str)->String{
    let mut out=String::new();
    for b in value.bytes(){
        if b.is_ascii_alphanumeric()||b"-._~".contains(&b){out.push(b as char)}
        else{out.push_str(&format!("%{b:02X}"))}
    }
    out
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rp13Anchor { pub latitude_e7:i32, pub longitude_e7:i32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rp13StateBinding {
    pub machine_id:String,pub resource_id:String,pub state_digest:String,
    pub schema_version:String,pub generation:u64,
}
pub trait Rp13ReferenceAdapter: Send + Sync {
    /// Resolve state_id only through the receiver's explicit local state table.
    fn resolve_state_reference(&self, frame: &[u8]) -> Result<Rp13StateReference, AdapterError>;
}
pub struct LocalRp13Adapter {
    anchors:Vec<Rp13Anchor>,
    state_registry:BTreeMap<u16,Rp13StateBinding>,
}
impl LocalRp13Adapter {
    pub fn new(anchors:Vec<Rp13Anchor>,state_registry:BTreeMap<u16,Rp13StateBinding>)->Self{
        Self{anchors,state_registry}
    }
}
impl Rp13ReferenceAdapter for LocalRp13Adapter {
    fn resolve_state_reference(&self,frame:&[u8])->Result<Rp13StateReference,AdapterError>{
        if frame.len()!=13{return Err(AdapterError::InvalidReference)}
        let mode=frame[0]>>4;let node_id=frame[0]&0x0f;
        if mode!=2{return Err(AdapterError::InvalidProfile)}
        let u16_at=|i:usize|u16::from_be_bytes([frame[i],frame[i+1]]);
        let i16_at=|i:usize|i16::from_be_bytes([frame[i],frame[i+1]]) as i32;
        let anchor_index=u16_at(1);let dx=i16_at(3);let dy=i16_at(5);let state_id=u16_at(7);
        let anchor=self.anchors.get(anchor_index as usize).ok_or(AdapterError::InvalidReference)?;
        let binding=self.state_registry.get(&state_id).ok_or(AdapterError::UnknownState)?;
        if !valid_sha256(&binding.state_digest)||binding.machine_id.is_empty()
            ||binding.resource_id.is_empty()||binding.schema_version.is_empty(){
            return Err(AdapterError::IntegrityFailure)
        }
        let latitude_e7=anchor.latitude_e7.checked_add(dy).ok_or(AdapterError::InvalidReference)?;
        let longitude_e7=anchor.longitude_e7.checked_add(dx).ok_or(AdapterError::InvalidReference)?;
        if !(-900_000_000..=900_000_000).contains(&latitude_e7)
            ||!(-1_800_000_000..=1_800_000_000).contains(&longitude_e7){
            return Err(AdapterError::InvalidReference)
        }
        Ok(Rp13StateReference{node_id,anchor_index,state_id,latitude_e7,longitude_e7,
            machine_id:binding.machine_id.clone(),resource_id:binding.resource_id.clone(),
            state_digest:binding.state_digest.clone(),schema_version:binding.schema_version.clone(),
            generation:binding.generation})
    }
}
fn valid_sha256(value:&str)->bool{
    value.strip_prefix("sha256:").is_some_and(|h|h.len()==64
        &&h.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rp13eIntent {
    Opaque { sender_id: u16, template_id: u8, button_id: u8, args: [u8; 8] },
    Anycast { sender_id: u16, template_id: u8, button_id: u8, destination_id: u16, sub_args: [u8; 6] },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rp13eRoute { LocalHandler, ForwardOriginalUnchanged, RejectPrerequisiteMismatch }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rp13eProfile { OpaqueArgV1, AnycastActionV1 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rp13eActionSchema { pub template_id:u8,pub button_id:u8,pub profile:Rp13eProfile }
pub trait Rp13eActionAdapter: Send + Sync {
    /// The local (template,button) schema selects the profile; never sniff bytes.
    fn parse_action(&self, sender_id: u16, template_id: u8, button_id: u8,
                    args: [u8; 8]) -> Result<Rp13eIntent, AdapterError>;
    fn route_action(&self, intent: &Rp13eIntent) -> Result<Rp13eRoute, AdapterError>;
}
pub struct LocalRp13eAdapter {
    schemas:BTreeMap<(u8,u8),Rp13eProfile>,
    handlers:BTreeSet<u16>,
    relay_eligible:bool,
}
impl LocalRp13eAdapter {
    pub fn new(schemas:Vec<Rp13eActionSchema>,handlers:BTreeSet<u16>,relay_eligible:bool)->Self{
        Self{schemas:schemas.into_iter().map(|s|((s.template_id,s.button_id),s.profile)).collect(),
            handlers,relay_eligible}
    }
}
impl Rp13eActionAdapter for LocalRp13eAdapter {
    fn parse_action(&self,sender_id:u16,template_id:u8,button_id:u8,args:[u8;8])->Result<Rp13eIntent,AdapterError>{
        if !(0x0001..=0xFEFF).contains(&sender_id){return Err(AdapterError::InvalidReference)}
        let profile=self.schemas.get(&(template_id,button_id)).ok_or(AdapterError::InvalidProfile)?;
        match profile{
            Rp13eProfile::OpaqueArgV1=>Ok(Rp13eIntent::Opaque{sender_id,template_id,button_id,args}),
            Rp13eProfile::AnycastActionV1=>{
                let destination_id=u16::from_be_bytes([args[0],args[1]]);
                if !(0xFF00..=0xFFFE).contains(&destination_id){return Err(AdapterError::InvalidReference)}
                let mut sub_args=[0u8;6];sub_args.copy_from_slice(&args[2..]);
                Ok(Rp13eIntent::Anycast{sender_id,template_id,button_id,destination_id,sub_args})
            }
        }
    }
    fn route_action(&self,intent:&Rp13eIntent)->Result<Rp13eRoute,AdapterError>{
        let Rp13eIntent::Anycast{destination_id,..}=intent else{return Err(AdapterError::InvalidProfile)};
        if self.handlers.contains(destination_id){Ok(Rp13eRoute::LocalHandler)}
        else if self.relay_eligible{Ok(Rp13eRoute::ForwardOriginalUnchanged)}
        else{Ok(Rp13eRoute::RejectPrerequisiteMismatch)}
    }
}

/// Output of Phonecian's SignedAdvertisement + DurableAuthenticatedDiscovery path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedPeerAdvertisement {
    pub node_key: [u8;16],
    pub sequence: u64,
    pub lease_ticks: u32,
    pub service_hints: Vec<(u16,u8)>,
    pub learned_from: [u8;16],
    pub received_at_tick: u64,
    pub evidence_class: &'static str,
}
impl VerifiedPeerAdvertisement {
    pub fn validate(&self)->Result<(),AdapterError>{
        if self.node_key==[0;16]||self.sequence==0||self.lease_ticks==0
            ||self.service_hints.len()>32
            ||self.service_hints.windows(2).any(|w|w[0].0>=w[1].0){
            return Err(AdapterError::InvalidReference)
        }
        Ok(())
    }
}
/// Kernel consumes only advertisements already authenticated and replay-checked
/// by Phonecian DurableAuthenticatedDiscovery. This is not a direct-link API.
pub trait PhonecianPeerDiscovery:Send+Sync{
    fn verified_remote_advertisements(&self,now_tick:u64)->Result<Vec<VerifiedPeerAdvertisement>,AdapterError>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityRequest {
    pub subject:SrrTerm,
    pub predicate:SrrTerm,
    pub required_schema_version:Option<String>,
    pub limit:usize,
}
/// AIC discovery phase: joins SRR relationship assertions to verified LWeb
/// descriptors. It creates candidates only; it never grants permission or runs code.
pub struct AdaptiveInterfaceConstructor<'a> {
    lweb:&'a dyn LWebResolver,
    srr:&'a dyn SrrRelationshipRegistry,
}
impl<'a> AdaptiveInterfaceConstructor<'a> {
    pub fn new(lweb:&'a dyn LWebResolver,srr:&'a dyn SrrRelationshipRegistry)->Self{Self{lweb,srr}}
    pub fn discover(&self,request:&CapabilityRequest,now:u64)->Result<Vec<CapabilityCandidate>,AdapterError>{
        if !(1..=100).contains(&request.limit){return Err(AdapterError::QueryLimitExceeded)}
        if !matches!(&request.subject,SrrTerm::Iri(_))||!matches!(&request.predicate,SrrTerm::Iri(_))
            ||request.required_schema_version.as_ref().is_some_and(|v|v.is_empty()||v.len()>128){
            return Err(AdapterError::InvalidReference)
        }
        let assertions=self.srr.by_subject(&request.subject,request.limit)?;
        let mut candidates=Vec::new();
        for assertion in assertions {
            if assertion.lifecycle!="asserted"||assertion.predicate!=request.predicate{continue}
            let SrrTerm::Iri(uri)=&assertion.object else{continue};
            if !uri.starts_with("lweb://"){continue}
            match self.lweb.resolve(uri,now){
                Ok(resource)=>{
                    if resource.uri!=*uri||resource.expires_at<=now||!valid_sha256(&resource.content_id)
                        ||resource.publisher_id.is_empty()||resource.schema_version.is_empty(){
                        return Err(AdapterError::IntegrityFailure)
                    }
                    if request.required_schema_version.as_ref().is_some_and(|v|v!=&resource.schema_version){continue}
                    candidates.push(CapabilityCandidate::new(resource,assertion));
                }
                Err(AdapterError::NotFound|AdapterError::Expired)=>continue,
                Err(error)=>return Err(error),
            }
        }
        Ok(candidates)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapabilityCandidate {
    pub resource: LWebResourceDescriptor,
    pub relationship: SrrAssertion,
    /// Discovery is not proof of health, reachability, authorization or safety.
    pub evidence_class: &'static str,
}
impl CapabilityCandidate {
    pub fn new(resource:LWebResourceDescriptor,relationship:SrrAssertion)->Self{
        Self{resource,relationship,evidence_class:"reported-relationship"}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn resource()->LWebResourceDescriptor{
        LWebResourceDescriptor{uri:"lweb://mesh/capabilities/1/4".into(),
            content_id:format!("sha256:{}", "a".repeat(64)),schema_version:"capability/1".into(),
            publisher_id:"node-a".into(),generation:1,expires_at:99}
    }
    fn assertion()->SrrAssertion{
        SrrAssertion{assertion_id:"assertion-1".into(),subject:SrrTerm::Iri("node:a".into()),
            predicate:SrrTerm::Iri("provides".into()),object:SrrTerm::Iri("resource:4".into()),
            provenance:SrrProvenance{asserted_by:"node-a".into(),asserted_at:1,
                source_ref:"lweb://mesh/evidence/1/1".into(),schema_version:"srr/0.1".into(),
                evidence_digest:None},lifecycle:"asserted".into()}
    }
    fn decode_hex(value:&str)->Vec<u8>{
        value.as_bytes().chunks_exact(2).map(|pair|{
            let s=std::str::from_utf8(pair).unwrap();u8::from_str_radix(s,16).unwrap()
        }).collect()
    }
    #[test]fn rust_rp13_adapter_conforms_to_shared_python_javascript_vectors(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../tests/fixtures/rp13_reverse_pointer_v1.json")).unwrap();
        let anchors=fixture["anchors"].as_array().unwrap().iter().map(|a|Rp13Anchor{
            latitude_e7:a["lat_e7"].as_i64().unwrap() as i32,
            longitude_e7:a["lon_e7"].as_i64().unwrap() as i32,
        }).collect::<Vec<_>>();
        for case in fixture["cases"].as_array().unwrap(){
            let frame=decode_hex(case["frame_hex"].as_str().unwrap());
            let expected_error=case.get("expected_error").and_then(|v|v.as_str());
            let state_id=case.get("expected").and_then(|v|v.get("state_id")).and_then(|v|v.as_u64()).unwrap_or(17) as u16;
            let states=BTreeMap::from([(state_id,Rp13StateBinding{
                machine_id:"node-a".into(),resource_id:"sensor-a".into(),
                state_digest:format!("sha256:{}", "a".repeat(64)),schema_version:"state/1".into(),generation:1
            })]);
            let adapter=LocalRp13Adapter::new(anchors.clone(),states);
            let result=adapter.resolve_state_reference(&frame);
            if let Some(error)=expected_error{
                let expected=if error.contains("not a reverse-pointer"){AdapterError::InvalidProfile}else{AdapterError::InvalidReference};
                assert_eq!(result,Err(expected),"{}",case["id"]);
                continue;
            }
            let decoded=result.unwrap();
            let expected=&case["expected"];
            assert_eq!(decoded.node_id,expected["node"].as_u64().unwrap() as u8);
            assert_eq!(decoded.anchor_index,expected["rev_ptr"].as_u64().unwrap() as u16);
            assert_eq!(decoded.state_id,expected["state_id"].as_u64().unwrap() as u16);
            assert_eq!(decoded.latitude_e7,expected["lat_e7"].as_i64().unwrap() as i32);
            assert_eq!(decoded.longitude_e7,expected["lon_e7"].as_i64().unwrap() as i32);
        }
    }
    #[test]fn rust_rp13e_adapter_conforms_to_shared_python_javascript_c_vectors(){
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../tests/fixtures/rp13e_anycast_v1.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap(){
            let tpl=case["tpl_id"].as_u64().unwrap() as u8;
            let btn=case["btn_id"].as_u64().unwrap() as u8;
            let profile=match case["profile"].as_str(){
                Some("opaque-arg-v1")=>Some(Rp13eProfile::OpaqueArgV1),
                Some("anycast-action-v1")=>Some(Rp13eProfile::AnycastActionV1),
                _=>None,
            };
            let schemas=profile.map(|p|vec![Rp13eActionSchema{template_id:tpl,button_id:btn,profile:p}]).unwrap_or_default();
            let handlers=case["handlers"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u16).collect();
            let adapter=LocalRp13eAdapter::new(schemas,handlers,case["relay_eligible"].as_bool().unwrap());
            let raw=decode_hex(case["args_hex"].as_str().unwrap());
            let args:[u8;8]=raw.try_into().unwrap();
            let result=adapter.parse_action(case["sender_id"].as_u64().unwrap() as u16,tpl,btn,args);
            if let Some(error)=case.get("expected_error").and_then(|v|v.as_str()){
                let expected=if error=="DROP_BAD_ID"{AdapterError::InvalidReference}else{AdapterError::InvalidProfile};
                assert_eq!(result,Err(expected),"{}",case["id"]);
                continue;
            }
            let intent=result.unwrap();
            let expected=&case["expected"];
            match (&intent,expected["kind"].as_str().unwrap()){
                (Rp13eIntent::Opaque{args,..},"opaque")=>{
                    assert_eq!(args.to_vec(),decode_hex(expected["opaque_arg_hex"].as_str().unwrap()));
                }
                (Rp13eIntent::Anycast{destination_id,sub_args,..},"anycast")=>{
                    assert_eq!(*destination_id,expected["destination"].as_u64().unwrap() as u16);
                    assert_eq!(sub_args.to_vec(),decode_hex(expected["sub_arg_hex"].as_str().unwrap()));
                    let route=adapter.route_action(&intent).unwrap();
                    let route_name=match route{Rp13eRoute::LocalHandler=>"local-handler",
                        Rp13eRoute::ForwardOriginalUnchanged=>"forward-unchanged",
                        Rp13eRoute::RejectPrerequisiteMismatch=>"drop-prereq-mismatch"};
                    assert_eq!(route_name,expected["route"].as_str().unwrap());
                }
                _=>panic!("intent/profile mismatch for {}",case["id"]),
            }
        }
    }
    #[test]fn verified_gossip_is_not_promoted_to_direct_link_evidence(){
        let peer=VerifiedPeerAdvertisement{node_key:[2;16],sequence:8,lease_ticks:20,
            service_hints:vec![(1,2),(7,1)],learned_from:[3;16],received_at_tick:10,
            evidence_class:"ed25519-authenticated-advertisement"};
        assert!(peer.validate().is_ok());
        assert_eq!(peer.evidence_class,"ed25519-authenticated-advertisement");
        // No direct-neighbor or reachability field exists in this data type.
    }
    #[test]
    fn lweb_http_client_parses_verified_local_descriptor(){
        use std::io::{Read,Write};
        use std::net::TcpListener;
        use std::thread;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();
        let address=listener.local_addr().unwrap();
        let body=format!(r#"{{"uri":"lweb://mesh/capabilities/1/4","content_id":"sha256:{}","schema_version":"capability/1","publisher_id":"node-a","generation":1,"expires_at":99}}"#,"a".repeat(64));
        let expected=body.clone();
        let server=thread::spawn(move||{
            let (mut stream,_)=listener.accept().unwrap();let mut request=[0u8;2048];
            let n=stream.read(&mut request).unwrap();let request=String::from_utf8_lossy(&request[..n]).to_string();
            let response=format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",expected.len(),expected);
            stream.write_all(response.as_bytes()).unwrap();request
        });
        let client=LWebHttpClient::new(&format!("http://{address}")).unwrap();
        let resolved=client.resolve("lweb://mesh/capabilities/1/4",10).unwrap();
        assert_eq!(resolved.generation,1);assert_eq!(resolved.publisher_id,"node-a");
        assert!(server.join().unwrap().contains("/v1/resolve?uri=lweb%3A%2F%2Fmesh%2Fcapabilities%2F1%2F4"));
    }

    #[test]
    fn srr_http_client_deserializes_all_three_term_directions(){
        use std::io::{Read,Write};
        use std::net::TcpListener;
        use std::thread;
        let listener=TcpListener::bind("127.0.0.1:0").unwrap();let address=listener.local_addr().unwrap();
        let body=r#"{"assertions":[{"assertion_id":"a1","subject":{"Iri":"node:1"},"predicate":{"Iri":"provides"},"object":{"Literal":{"value":"ok","datatype":null,"language":null}},"provenance":{"asserted_by":"node-a","asserted_at":10,"source_ref":"lweb://mesh/evidence/1/1","schema_version":"srr/0.1","evidence_digest":null},"lifecycle":"asserted"}]}"#.to_owned();
        let expected=body.clone();
        let server=thread::spawn(move||{
            let (mut stream,_)=listener.accept().unwrap();let mut request=[0u8;2048];
            let n=stream.read(&mut request).unwrap();let request=String::from_utf8_lossy(&request[..n]).to_string();
            let response=format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",expected.len(),expected);
            stream.write_all(response.as_bytes()).unwrap();request
        });
        let client=SrrHttpClient::new(&format!("http://{address}")).unwrap();
        let rows=client.by_subject(&SrrTerm::Iri("node:1".into()),10).unwrap();
        assert_eq!(rows.len(),1);assert_eq!(rows[0].object,SrrTerm::Literal{value:"ok".into(),datatype:None,language:None});
        assert!(server.join().unwrap().contains("/v1/srr/subject?kind=iri&value=node%3A1&limit=10"));
    }
    struct MockLWeb;
    impl LWebResolver for MockLWeb {
        fn resolve(&self,uri:&str,now:u64)->Result<LWebResourceDescriptor,AdapterError>{
            if now>=99{return Err(AdapterError::Expired)}
            Ok(LWebResourceDescriptor{uri:uri.into(),content_id:format!("sha256:{}", "a".repeat(64)),
                schema_version:"capability/1".into(),publisher_id:"node-a".into(),generation:1,expires_at:99})
        }
    }
    struct MockSrr(Vec<SrrAssertion>);
    impl SrrRelationshipRegistry for MockSrr {
        fn by_subject(&self,_:&SrrTerm,limit:usize)->Result<Vec<SrrAssertion>,AdapterError>{Ok(self.0.iter().take(limit).cloned().collect())}
        fn by_object(&self,_:&SrrTerm,_:usize)->Result<Vec<SrrAssertion>,AdapterError>{Ok(vec![])}
        fn by_predicate(&self,_:&SrrTerm,_:usize)->Result<Vec<SrrAssertion>,AdapterError>{Ok(vec![])}
    }
    #[test]fn aic_joins_srr_relationships_to_verified_lweb_descriptors_without_authorizing(){
        let mut rel=assertion();rel.object=SrrTerm::Iri("lweb://mesh/capabilities/1/4".into());
        let lweb=MockLWeb;let srr=MockSrr(vec![rel]);
        let aic=AdaptiveInterfaceConstructor::new(&lweb,&srr);
        let request=CapabilityRequest{subject:SrrTerm::Iri("node:a".into()),
            predicate:SrrTerm::Iri("provides".into()),required_schema_version:Some("capability/1".into()),limit:10};
        let candidates=aic.discover(&request,10).unwrap();
        assert_eq!(candidates.len(),1);
        assert_eq!(candidates[0].evidence_class,"reported-relationship");
    }
    #[test]fn candidate_is_only_reported_evidence_not_permission(){
        let c=CapabilityCandidate::new(resource(),assertion());
        assert_eq!(c.evidence_class,"reported-relationship");assert!(!c.resource.uri.is_empty());
    }
    #[test]fn srr_literal_and_iri_terms_remain_distinct(){
        assert_ne!(SrrTerm::Iri("42".into()),SrrTerm::Literal{value:"42".into(),datatype:None,language:None});
        assert_eq!(serde_json::to_value(SrrTerm::Iri("node:1".into())).unwrap(),serde_json::json!({"Iri":"node:1"}));
    }
    #[test]fn srr_http_client_restricts_plain_http_to_loopback(){
        assert!(SrrHttpClient::new("http://remote.example").is_err());
        assert!(SrrHttpClient::new("http://127.0.0.1:8765").is_ok());
        assert!(SrrHttpClient::new("https://srr.example").is_ok());
    }
    #[test]fn lweb_http_client_restricts_plain_http_to_loopback(){
        assert!(LWebHttpClient::new("http://remote.example:8766").is_err());
        assert!(LWebHttpClient::new("http://127.0.0.1:8766").is_ok());
        assert!(LWebHttpClient::new("https://lweb.example").is_ok());
    }
    #[test]fn query_components_are_percent_encoded(){
        assert_eq!(encode_query_component("node:a /"),"node%3Aa%20%2F");
    }
    #[test]fn rp13_decoder_uses_receiver_state_table_not_guesses(){
        let adapter=LocalRp13Adapter::new(vec![Rp13Anchor{latitude_e7:339_911_000,longitude_e7:-1_184_695_000}],
            BTreeMap::from([(17,Rp13StateBinding{machine_id:"node-7".into(),resource_id:"sensor/temp-1".into(),
                state_digest:format!("sha256:{}", "a".repeat(64)),schema_version:"sensor-state/1".into(),generation:4})]));
        let frame=[0x23,0,0,0,2,0xff,0xfd,0,17,0,0,0,0];
        let decoded=adapter.resolve_state_reference(&frame).unwrap();
        assert_eq!(decoded.latitude_e7,339_910_997);assert_eq!(decoded.longitude_e7,-1_184_694_998);
        let unknown=[0x23,0,0,0,0,0,0,0,18,0,0,0,0];
        assert_eq!(adapter.resolve_state_reference(&unknown),Err(AdapterError::UnknownState));
    }
    #[test]fn rp13e_profile_is_schema_selected_and_opaque_bytes_are_preserved(){
        let adapter=LocalRp13eAdapter::new(vec![
            Rp13eActionSchema{template_id:4,button_id:2,profile:Rp13eProfile::AnycastActionV1},
            Rp13eActionSchema{template_id:4,button_id:3,profile:Rp13eProfile::OpaqueArgV1}],
            BTreeSet::from([0xFF02]),false);
        let args=[0xff,0x02,1,2,3,4,5,6];
        let any=adapter.parse_action(0x0102,4,2,args).unwrap();
        assert!(matches!(any,Rp13eIntent::Anycast{destination_id:0xFF02,..}));
        assert_eq!(adapter.route_action(&any),Ok(Rp13eRoute::LocalHandler));
        let opaque=adapter.parse_action(0x0102,4,3,args).unwrap();
        assert_eq!(opaque,Rp13eIntent::Opaque{sender_id:0x0102,template_id:4,button_id:3,args});
        assert_eq!(adapter.route_action(&opaque),Err(AdapterError::InvalidProfile));
    }
}
