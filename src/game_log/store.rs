//! The logs this launcher has shared, kept in `shared-logs.json` beside the settings so a link
//! and its delete token outlive the window, a profile switch and a failed delete.
//!
//! An entry leaves the file only when the paste service confirmed the deletion (or once it is
//! older than the 90 days after which mclo.gs drops an unread paste anyway). Every function takes
//! the file's path, so tests use their own folder.
use super::Shared;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// mclo.gs deletes a paste nobody read for this long, so the launcher forgets it then too.
pub const KEEP_DAYS: u64 = 90;
const FILE: &str = "shared-logs.json";

/// One shared log: where it is, what deletes it, and where it came from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub url: String,
    pub id: String,
    pub token: String,
    /// Seconds since the Unix epoch when it was shared.
    pub at: u64,
    /// The profile it came from.
    #[serde(default)]
    pub profile: String,
    /// The log file it came from; empty for this session's console.
    #[serde(default)]
    pub log: String,
}

impl Entry {
    pub fn new(shared: &Shared, at: u64, profile: &str, log: &str) -> Self {
        Self {
            url: shared.url.clone(),
            id: shared.id.clone(),
            token: shared.token.clone(),
            at,
            profile: profile.into(),
            log: log.into(),
        }
    }

    /// What `game_log::unshare` takes.
    pub fn shared(&self) -> Shared {
        Shared {
            url: self.url.clone(),
            id: self.id.clone(),
            token: self.token.clone(),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct File {
    #[serde(default)]
    shared: Vec<Entry>,
}

/// The store in the launcher's data folder.
pub fn path() -> PathBuf {
    crate::backend::data_dir().join(FILE)
}

/// Seconds since the Unix epoch.
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// What the file holds, oldest first; nothing when it is missing or unreadable.
pub fn load(path: &Path) -> Vec<Entry> {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<File>(&bytes).ok())
        .map(|f| f.shared)
        .unwrap_or_default()
}

/// Writes `entries` through a temporary file, so a crash never leaves half a store.
pub fn save(path: &Path, entries: &[Entry]) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(&File {
        shared: entries.to_vec(),
    })
    .map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text).map_err(|e| format!("{}: {e}", temp.display()))?;
    std::fs::rename(&temp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Drops the entries older than [`KEEP_DAYS`] at `now`; says whether any went.
pub fn prune(entries: &mut Vec<Entry>, now: u64) -> bool {
    let before = entries.len();
    entries.retain(|e| now.saturating_sub(e.at) <= KEEP_DAYS * 86_400);
    entries.len() != before
}

/// The entries still worth keeping at `now`, written back when old ones went.
pub fn load_pruned(path: &Path, now: u64) -> Vec<Entry> {
    let mut entries = load(path);
    if prune(&mut entries, now) {
        // A store that cannot be written now is pruned again the next time.
        let _ = save(path, &entries);
    }
    entries
}

/// Adds `entry` after the ones already there.
pub fn record(path: &Path, entry: Entry) -> Result<(), String> {
    let mut entries = load(path);
    entries.push(entry);
    save(path, &entries)
}

/// Removes the entry `id` once its paste is gone: `deleted` is the paste service's answer, and
/// an error leaves the entry (and its token) where it is.
pub fn forget_if_deleted(
    path: &Path,
    id: &str,
    deleted: &Result<(), String>,
) -> Result<(), String> {
    if deleted.is_err() {
        return Ok(());
    }
    let mut entries = load(path);
    entries.retain(|e| e.id != id);
    save(path, &entries)
}

#[cfg(test)]
mod tests;
