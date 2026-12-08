//! Durable records for future workers. No record authorizes external execution.
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::Path,
};
#[path = "../../vendor/archon/crates/archon-distro/src/image.rs"]
mod image;
pub use image::ImageTransactionState as State;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub id: String,
    pub state: State,
    pub candidate_digest: Option<String>,
    pub boot_id: Option<String>,
    pub detail: String,
}
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
/// Each revision is immutable and exclusively created. A competing transition
/// cannot overwrite an existing journal entry; incomplete writes fail closed.
pub fn append(root: &Path, record: &Record, revision: u64) -> Result<(), String> {
    if !valid_id(&record.id) || record.detail.len() > 8192 {
        return Err("invalid record".into());
    }
    let metadata = fs::symlink_metadata(root).map_err(|e| e.to_string())?;
    if !metadata.is_dir() || metadata.permissions().mode() & 0o077 != 0 {
        return Err("journal must be a private directory".into());
    }
    if revision == 0 {
        if record.state != State::Created {
            return Err("initial state must be Created".into());
        }
    } else {
        let previous = read(root, &record.id, revision - 1)?;
        if !previous.state.can_transition(record.state) {
            return Err("illegal transition".into());
        }
    }
    let bytes = serde_json::to_vec(record).map_err(|e| e.to_string())?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(root.join(format!("{}-{revision}.json", record.id)))
        .map_err(|e| e.to_string())?;
    file.write_all(&bytes)
        .and_then(|_| file.sync_all())
        .map_err(|e| e.to_string())?;
    fs::File::open(root)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())
}
pub fn read(root: &Path, id: &str, revision: u64) -> Result<Record, String> {
    use std::io::Read;
    if !valid_id(id) {
        return Err("invalid identifier".into());
    }
    let path = root.join(format!("{id}-{revision}.json"));
    let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > 16384 {
        return Err("invalid journal entry".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(16385)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let record: Record = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if record.id != id {
        return Err("journal identity mismatch".into());
    }
    Ok(record)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durable_records_reject_replay_and_skipped_stages() {
        let root = std::env::temp_dir().join(format!("archon-journal-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
        let mut r = Record {
            id: "test".into(),
            state: State::Created,
            candidate_digest: None,
            boot_id: None,
            detail: String::new(),
        };
        append(&root, &r, 0).unwrap();
        assert!(append(&root, &r, 0).is_err());
        r.state = State::Succeeded;
        assert!(append(&root, &r, 1).is_err());
        r.state = State::Validating;
        append(&root, &r, 1).unwrap();
        assert_eq!(read(&root, "test", 1).unwrap().state, State::Validating);
        assert!(read(&root, "../escape", 0).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
