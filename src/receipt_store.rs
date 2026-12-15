//! Durable, signed, append-only MEP receipt journal.
//!
//! The journal is single-writer, fsynced before success, idempotent by
//! request_id, and rejects tampered/corrupt records on reopen.
use crate::digest::sha256_fields;
use crate::mep::Receipt;
use crate::mission::ReceiptSink;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MAX_JOURNAL_BYTES: u64 = 128 * 1024 * 1024;
const MAX_RECORD_BYTES: usize = 32 * 1024;
const MAX_RECORDS: usize = 1_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedReceiptRecord {
    pub signer_id: String,
    pub public_key: Vec<u8>,
    pub receipt: Receipt,
    pub signature: String,
}

#[derive(Debug)]
pub enum ReceiptStoreError {
    Io(std::io::Error),
    Locked,
    Corrupt,
    InvalidReceipt,
    ConflictingRequest,
    CapacityFull,
}
impl From<std::io::Error> for ReceiptStoreError {
    fn from(value: std::io::Error) -> Self { Self::Io(value) }
}
impl std::fmt::Display for ReceiptStoreError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        match self {
            Self::Io(e)=>write!(f,"receipt journal I/O error: {e}"),
            Self::Locked=>write!(f,"receipt journal is already open by another process"),
            Self::Corrupt=>write!(f,"receipt journal is corrupt or has an unsupported signer"),
            Self::InvalidReceipt=>write!(f,"receipt digest or evidence metadata is invalid"),
            Self::ConflictingRequest=>write!(f,"request_id already has a different receipt"),
            Self::CapacityFull=>write!(f,"receipt journal capacity is full"),
        }
    }
}
impl std::error::Error for ReceiptStoreError {}

pub struct FileReceiptSink {
    path: PathBuf,
    signer_id: String,
    signing_key: SigningKey,
    file: Mutex<File>,
    records: Mutex<BTreeMap<String,String>>,
    lock_path: PathBuf,
    _lock_file: File,
}

impl FileReceiptSink {
    pub fn open(path:impl AsRef<Path>,signer_id:impl Into<String>,signing_key:SigningKey)->Result<Self,ReceiptStoreError>{
        let path=path.as_ref().to_path_buf();
        let signer_id=signer_id.into();
        if signer_id.is_empty()||signer_id.len()>64{return Err(ReceiptStoreError::Corrupt)}
        let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut lock_name=path.as_os_str().to_os_string();lock_name.push(".lock");
        let lock_path=PathBuf::from(lock_name);
        let mut lock_file=match OpenOptions::new().write(true).create_new(true).open(&lock_path){
            Ok(f)=>f,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>return Err(ReceiptStoreError::Locked),
            Err(e)=>return Err(ReceiptStoreError::Io(e)),
        };
        if let Err(error)=writeln!(lock_file,"pid={}",std::process::id()).and_then(|_|lock_file.sync_all()) {
            drop(lock_file);let _=fs::remove_file(&lock_path);return Err(ReceiptStoreError::Io(error));
        }
        let loaded=Self::load(&path,&signer_id,&signing_key);
        let records=match loaded{
            Ok(v)=>v,Err(e)=>{drop(lock_file);let _=fs::remove_file(&lock_path);return Err(e);}
        };
        let file=match OpenOptions::new().create(true).append(true).read(true).open(&path){
            Ok(f)=>f,Err(e)=>{drop(lock_file);let _=fs::remove_file(&lock_path);return Err(ReceiptStoreError::Io(e));}
        };
        Ok(Self{path,signer_id,signing_key,file:Mutex::new(file),records:Mutex::new(records),
            lock_path,_lock_file:lock_file})
    }

    fn load(path:&Path,signer_id:&str,signing_key:&SigningKey)->Result<BTreeMap<String,String>,ReceiptStoreError>{
        if !path.exists(){return Ok(BTreeMap::new())}
        let mut file=File::open(path)?;let mut bytes=Vec::new();
        file.take(MAX_JOURNAL_BYTES+1).read_to_end(&mut bytes)?;
        if bytes.len() as u64>MAX_JOURNAL_BYTES||(!bytes.is_empty()&&!bytes.ends_with(b"\n")){return Err(ReceiptStoreError::Corrupt)}
        let mut records=BTreeMap::new();
        for line in bytes.split(|b|*b==b'\n').filter(|l|!l.is_empty()){
            if line.len()>MAX_RECORD_BYTES{return Err(ReceiptStoreError::Corrupt)}
            let record:SignedReceiptRecord=serde_json::from_slice(line).map_err(|_|ReceiptStoreError::Corrupt)?;
            if record.signer_id!=signer_id||record.public_key!=signing_key.verifying_key().to_bytes()
                ||!verify_record(&record){return Err(ReceiptStoreError::Corrupt)}
            if records.insert(record.receipt.request_id.clone(),record.receipt.record_digest.clone()).is_some()
                ||records.len()>MAX_RECORDS{return Err(ReceiptStoreError::Corrupt)}
        }
        Ok(records)
    }

    pub fn len(&self)->usize{self.records.lock().map(|r|r.len()).unwrap_or(MAX_RECORDS)}
    pub fn is_empty(&self)->bool{self.len()==0}
    pub fn path(&self)->&Path{&self.path}
}

impl ReceiptSink for FileReceiptSink {
    fn preflight(&mut self) -> Result<(), String> {
        let records = self.records.lock().map_err(|_| ReceiptStoreError::Corrupt.to_string())?;
        let file = self.file.lock().map_err(|_| ReceiptStoreError::Corrupt.to_string())?;
        let metadata = file.metadata().map_err(|error| error.to_string())?;
        if metadata.len().saturating_add(MAX_RECORD_BYTES as u64) > MAX_JOURNAL_BYTES || records.len() >= MAX_RECORDS {
            return Err(ReceiptStoreError::CapacityFull.to_string());
        }
        file.sync_all().map_err(|error| error.to_string())
    }

    fn append(&mut self,receipt:&Receipt)->Result<(),String>{
        if !valid_receipt(receipt){return Err(ReceiptStoreError::InvalidReceipt.to_string())}
        let mut records=self.records.lock().map_err(|_|ReceiptStoreError::Corrupt.to_string())?;
        if let Some(existing)=records.get(&receipt.request_id){
            return if existing==&receipt.record_digest{Ok(())}
                else{Err(ReceiptStoreError::ConflictingRequest.to_string())};
        }
        if records.len()>=MAX_RECORDS{return Err(ReceiptStoreError::CapacityFull.to_string())}
        let public_key=self.signing_key.verifying_key().to_bytes().to_vec();
        let signature=self.signing_key.sign(&signature_bytes(&self.signer_id,&receipt.record_digest));
        let record=SignedReceiptRecord{signer_id:self.signer_id.clone(),public_key,
            receipt:receipt.clone(),signature:URL_SAFE_NO_PAD.encode(signature.to_bytes())};
        let mut bytes=serde_json::to_vec(&record).map_err(|e|e.to_string())?;
        if bytes.len()>MAX_RECORD_BYTES{return Err(ReceiptStoreError::InvalidReceipt.to_string())}
        bytes.push(b'\n');
        let mut file=self.file.lock().map_err(|_|ReceiptStoreError::Corrupt.to_string())?;
        let current=file.metadata().map_err(|e|e.to_string())?.len();
        if current.saturating_add(bytes.len() as u64)>MAX_JOURNAL_BYTES{return Err(ReceiptStoreError::CapacityFull.to_string())}
        file.write_all(&bytes).map_err(|e|e.to_string())?;
        file.sync_all().map_err(|e|e.to_string())?;
        records.insert(receipt.request_id.clone(),receipt.record_digest.clone());
        Ok(())
    }
}

impl Drop for FileReceiptSink{
    fn drop(&mut self){let _=fs::remove_file(&self.lock_path);}
}

pub fn recompute_receipt_digest(r:&Receipt)->String{
    sha256_fields("mep-receipt-v1",&[&r.request_id,&r.grant_id,&r.target.machine_id,&r.target.resource,
        &r.target.operation,&r.target.parameters_digest,&r.target.adapter_id,&r.target.adapter_version,
        &r.pre_state_digest,&r.post_state_digest,&r.verification_observer,&r.verification_evidence,
        &r.fencing_epoch.to_string()])
}

fn valid_sha256(value:&str)->bool{
    value.strip_prefix("sha256:").is_some_and(|h|h.len()==64&&h.bytes().all(|b|b.is_ascii_hexdigit()&&!b.is_ascii_uppercase()))
}
fn valid_receipt(r:&Receipt)->bool{
    r.passed&&!r.request_id.is_empty()&&!r.grant_id.is_empty()
        &&r.adapter_id==r.target.adapter_id&&r.adapter_version==r.target.adapter_version
        &&r.record_digest==recompute_receipt_digest(r)
        &&valid_sha256(&r.pre_state_digest)
        &&valid_sha256(&r.post_state_digest)
        &&valid_sha256(&r.verification_evidence)
        &&!r.verification_observer.is_empty()
}
fn signature_bytes(signer_id:&str,digest:&str)->Vec<u8>{
    let mut out=b"VENICE-RECEIPT-SIGNATURE-V1\0".to_vec();
    out.extend_from_slice(&(signer_id.len() as u32).to_be_bytes());out.extend_from_slice(signer_id.as_bytes());
    out.extend_from_slice(&(digest.len() as u32).to_be_bytes());out.extend_from_slice(digest.as_bytes());out
}
fn verify_record(record:&SignedReceiptRecord)->bool{
    if !valid_receipt(&record.receipt){return false}
    let Ok(public_bytes):Result<[u8;32],_>=record.public_key.clone().try_into() else{return false};
    let Ok(key)=VerifyingKey::from_bytes(&public_bytes) else{return false};
    let Ok(decoded_signature)=URL_SAFE_NO_PAD.decode(&record.signature) else{return false};
    let Ok(signature_array):Result<[u8;64],_>=decoded_signature.try_into() else{return false};
    key.verify(&signature_bytes(&record.signer_id,&record.receipt.record_digest),
        &Signature::from_bytes(&signature_array)).is_ok()
}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::execution_gate::ExecutionTarget;
    use std::time::{SystemTime,UNIX_EPOCH};
    fn path()->PathBuf{let n=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("venice-receipts-{n}.jsonl"))}
    fn key()->SigningKey{SigningKey::from_bytes(&[9;32])}
    fn receipt()->Receipt{
        let mut r=Receipt{request_id:"req-1".into(),grant_id:"grant-1".into(),
            target:ExecutionTarget{machine_id:"node-a".into(),resource:"sensor-1".into(),
                operation:"sensor.read".into(),parameters_digest:format!("sha256:{}", "a".repeat(64)),
                adapter_id:"adapter".into(),adapter_version:"1".into()},
            fencing_epoch:2,pre_state_digest:format!("sha256:{}", "a".repeat(64)),post_state_digest:format!("sha256:{}", "b".repeat(64)),
            adapter_id:"adapter".into(),adapter_version:"1".into(),verification_observer:"node-b".into(),
            verification_evidence:format!("sha256:{}", "c".repeat(64)),passed:true,record_digest:String::new()};
        r.record_digest=recompute_receipt_digest(&r);r
    }
    fn cleanup(p:&Path){let _=fs::remove_file(p);let mut l=p.as_os_str().to_os_string();l.push(".lock");let _=fs::remove_file(PathBuf::from(l));}
    #[test]fn signed_receipt_is_durable_and_idempotent(){
        let p=path();let mut sink=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();let r=receipt();
        sink.append(&r).unwrap();sink.append(&r).unwrap();assert_eq!(sink.len(),1);drop(sink);
        let sink=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();assert_eq!(sink.len(),1);drop(sink);cleanup(&p);
    }
    #[test]fn conflicting_request_receipt_is_rejected(){
        let p=path();let mut sink=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();let r=receipt();sink.append(&r).unwrap();
        let mut other=r.clone();other.post_state_digest="sha256:other".into();other.record_digest=recompute_receipt_digest(&other);
        assert!(sink.append(&other).is_err());drop(sink);cleanup(&p);
    }
    #[test]fn tampered_journal_fails_closed_on_reopen(){
        let p=path();{let mut sink=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();sink.append(&receipt()).unwrap();}
        let mut bytes=fs::read(&p).unwrap();let i=bytes.iter().position(|b|*b==b'g').unwrap();bytes[i]=b'X';fs::write(&p,bytes).unwrap();
        assert!(matches!(FileReceiptSink::open(&p,"kernel-node-a",key()),Err(ReceiptStoreError::Corrupt)));cleanup(&p);
    }
    #[test]fn one_process_owns_receipt_journal(){
        let p=path();let first=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();
        assert!(matches!(FileReceiptSink::open(&p,"kernel-node-a",key()),Err(ReceiptStoreError::Locked)));
        drop(first);let second=FileReceiptSink::open(&p,"kernel-node-a",key()).unwrap();drop(second);cleanup(&p);
    }
}
