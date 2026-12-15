//! Durable, single-process grant replay protection.
//!
//! The append-only grant-ID journal is fsynced before execution is permitted.
//! A create_new lock file enforces one process per journal. A stale lock after
//! a crash intentionally fails closed and requires operator inspection/removal.
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MAX_LOG_BYTES: u64 = 64 * 1024 * 1024;
const MAX_GRANTS: usize = 1_000_000;
const MAX_ID_BYTES: usize = 128;

#[derive(Debug)]
pub enum ReplayStoreError {
    Io(std::io::Error),
    Locked,
    Corrupt,
    InvalidId,
    CapacityFull,
    Replay,
}
impl From<std::io::Error> for ReplayStoreError {
    fn from(value: std::io::Error) -> Self { Self::Io(value) }
}
impl std::fmt::Display for ReplayStoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "grant replay journal I/O error: {e}"),
            Self::Locked => write!(f, "grant replay journal is already open by another process"),
            Self::Corrupt => write!(f, "grant replay journal is corrupt or unsupported"),
            Self::InvalidId => write!(f, "grant ID is invalid"),
            Self::CapacityFull => write!(f, "grant replay journal capacity is full"),
            Self::Replay => write!(f, "grant ID has already been consumed"),
        }
    }
}
impl std::error::Error for ReplayStoreError {}

pub trait GrantReplayStore: Send + Sync {
    /// Durably consume the ID or reject it. Must complete before machine execution.
    fn consume_once(&self, grant_id: &str) -> Result<(), ReplayStoreError>;
}

pub struct FileGrantReplayStore {
    file: Mutex<File>,
    consumed: Mutex<BTreeSet<String>>,
    lock_path: PathBuf,
    _lock_file: File,
}

impl FileGrantReplayStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ReplayStoreError> {
        let path = path.as_ref().to_path_buf();
        let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut lock_name = path.as_os_str().to_os_string();
        lock_name.push(".lock");
        let lock_path = PathBuf::from(lock_name);
        let mut lock_file = match OpenOptions::new().write(true).create_new(true).open(&lock_path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => return Err(ReplayStoreError::Locked),
            Err(e) => return Err(ReplayStoreError::Io(e)),
        };
        if let Err(error)=writeln!(lock_file, "pid={}", std::process::id()).and_then(|_|lock_file.sync_all()) {
            drop(lock_file);let _=fs::remove_file(&lock_path);return Err(ReplayStoreError::Io(error));
        }

        let loaded = Self::load(&path);
        let consumed = match loaded {
            Ok(value) => value,
            Err(error) => {
                drop(lock_file);
                let _ = fs::remove_file(&lock_path);
                return Err(error);
            }
        };
        let file = match OpenOptions::new().create(true).append(true).read(true).open(&path) {
            Ok(file) => file,
            Err(error) => {
                drop(lock_file);
                let _ = fs::remove_file(&lock_path);
                return Err(ReplayStoreError::Io(error));
            }
        };
        Ok(Self {
            file: Mutex::new(file),
            consumed: Mutex::new(consumed),
            lock_path,
            _lock_file: lock_file,
        })
    }

    fn load(path: &Path) -> Result<BTreeSet<String>, ReplayStoreError> {
        if !path.exists() { return Ok(BTreeSet::new()); }
        let mut file = File::open(path)?;
        let mut bytes = Vec::new();
        file.take(MAX_LOG_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_LOG_BYTES || (!bytes.is_empty() && !bytes.ends_with(b"\n")) {
            return Err(ReplayStoreError::Corrupt);
        }
        let mut consumed = BTreeSet::new();
        for line in bytes.split(|b| *b == b'\n').filter(|line| !line.is_empty()) {
            let id = std::str::from_utf8(line).map_err(|_| ReplayStoreError::Corrupt)?;
            if !valid_id(id) || !consumed.insert(id.to_owned()) {
                return Err(ReplayStoreError::Corrupt);
            }
            if consumed.len() > MAX_GRANTS { return Err(ReplayStoreError::Corrupt); }
        }
        Ok(consumed)
    }

    pub fn len(&self) -> usize {
        self.consumed.lock().map(|set| set.len()).unwrap_or(MAX_GRANTS)
    }

    pub fn is_empty(&self) -> bool { self.len() == 0 }
}

impl GrantReplayStore for FileGrantReplayStore {
    fn consume_once(&self, grant_id: &str) -> Result<(), ReplayStoreError> {
        if !valid_id(grant_id) { return Err(ReplayStoreError::InvalidId); }
        let mut consumed = self.consumed.lock().map_err(|_| ReplayStoreError::Corrupt)?;
        if consumed.contains(grant_id) { return Err(ReplayStoreError::Replay); }
        if consumed.len() >= MAX_GRANTS { return Err(ReplayStoreError::CapacityFull); }
        let mut file = self.file.lock().map_err(|_| ReplayStoreError::Corrupt)?;
        let line_bytes=grant_id.len() as u64+1;
        if file.metadata()?.len().saturating_add(line_bytes)>MAX_LOG_BYTES{return Err(ReplayStoreError::CapacityFull)}
        file.write_all(grant_id.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        consumed.insert(grant_id.to_owned());
        Ok(())
    }
}

impl Drop for FileGrantReplayStore {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.len() <= MAX_ID_BYTES
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn path() -> PathBuf {
        let n=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("venice-grants-{n}.log"))
    }
    fn cleanup(path:&Path) {
        let _=fs::remove_file(path);
        let mut lock=path.as_os_str().to_os_string();lock.push(".lock");
        let _=fs::remove_file(PathBuf::from(lock));
    }

    #[test] fn one_shot_consumption_rejects_replay() {
        let p=path();let store=FileGrantReplayStore::open(&p).unwrap();
        assert!(store.consume_once("grant-1").is_ok());
        assert!(matches!(store.consume_once("grant-1"),Err(ReplayStoreError::Replay)));
        drop(store);cleanup(&p);
    }
    #[test] fn consumption_survives_restart() {
        let p=path();
        { let store=FileGrantReplayStore::open(&p).unwrap();store.consume_once("grant-1").unwrap(); }
        let store=FileGrantReplayStore::open(&p).unwrap();
        assert!(matches!(store.consume_once("grant-1"),Err(ReplayStoreError::Replay)));
        drop(store);cleanup(&p);
    }
    #[test] fn second_process_cannot_open_same_journal() {
        let p=path();let first=FileGrantReplayStore::open(&p).unwrap();
        assert!(matches!(FileGrantReplayStore::open(&p),Err(ReplayStoreError::Locked)));
        drop(first);
        let second=FileGrantReplayStore::open(&p).unwrap();drop(second);cleanup(&p);
    }
    #[test] fn corrupt_or_partial_journal_fails_closed() {
        let p=path();fs::write(&p,b"grant-1").unwrap();
        assert!(matches!(FileGrantReplayStore::open(&p),Err(ReplayStoreError::Corrupt)));
        cleanup(&p);
    }
    #[test] fn invalid_grant_ids_are_rejected() {
        let p=path();let store=FileGrantReplayStore::open(&p).unwrap();
        assert!(matches!(store.consume_once("bad\nid"),Err(ReplayStoreError::InvalidId)));
        drop(store);cleanup(&p);
    }
}
