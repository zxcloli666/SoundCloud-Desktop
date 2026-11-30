use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::PoisonError;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_chat::crypto::DeviceKeys;
use sc_chat::store::{remove_database, remove_orphans};
use sc_chat::{ChatError, ChatResult, KeyName, KeyStorage, KeyStore};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::vault::Vault;
use crate::{Keychain, erase, remove_marker, write_marker};

pub const RESET_RECENT_MS: u64 = 7 * 24 * 3_600_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ResetPlan {
    File,
    Probe,
    InPlace,
}

impl ResetPlan {
    fn label(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Probe => "probe",
            Self::InPlace => "in-place",
        }
    }

    fn parse(label: &str) -> Self {
        match label.trim() {
            "probe" => Self::Probe,
            "in-place" => Self::InPlace,
            _ => Self::File,
        }
    }
}

pub fn choose_reset_plan(
    chats_open: bool,
    windows: bool,
    storage: KeyStorage,
    reset_lately: bool,
) -> ResetPlan {
    if storage == KeyStorage::File || reset_lately {
        ResetPlan::File
    } else if chats_open {
        ResetPlan::InPlace
    } else if windows {
        ResetPlan::Probe
    } else {
        ResetPlan::File
    }
}

impl Keychain {
    pub fn choose_reset_plan(&self, chats_open: bool) -> ResetPlan {
        choose_reset_plan(
            chats_open,
            cfg!(windows),
            self.storage(),
            self.reset_lately(),
        )
    }

    pub fn reset(&self, plan: ResetPlan) -> ChatResult<()> {
        let _one_at_a_time = DeviceKeys::exclusive();
        let reset = self.reset_held(plan);
        if reset.is_err() {
            let _ = remove_marker(&self.resetting);
        }
        reset
    }

    pub fn reset_lately(&self) -> bool {
        fs::read_to_string(&self.reset)
            .ok()
            .and_then(|stamp| stamp.trim().parse().ok())
            .is_some_and(|at| lately(at, now_ms()))
    }

    pub(crate) fn unfinished_reset(&self) -> Option<ResetPlan> {
        let label = match fs::read_to_string(&self.resetting) {
            Ok(label) => label,
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(_) => String::new(),
        };
        Some(ResetPlan::parse(&label))
    }

    pub(crate) fn reset_held(&self, plan: ResetPlan) -> ChatResult<()> {
        let plan = if self.storage() == KeyStorage::File {
            ResetPlan::File
        } else {
            plan
        };
        write_marker(&self.resetting, plan.label().as_bytes())?;
        self.clear_local()?;
        let storage = match plan {
            ResetPlan::File => KeyStorage::File,
            ResetPlan::Probe => self.os_passes(probe),
            ResetPlan::InPlace => self.os_passes(empty),
        };
        if storage == KeyStorage::File {
            self.file.create()?;
            empty(&self.file)?;
        }
        self.set_storage(storage);
        remove_marker(&self.stale)?;
        remove_marker(&self.made)?;
        write_marker(&self.reset, now_ms().to_string().as_bytes())?;
        remove_marker(&self.resetting)?;
        self.allow();
        tracing::info!(plan = plan.label(), ?storage, "chat keys reset");
        Ok(())
    }

    fn clear_local(&self) -> ChatResult<()> {
        remove_database(&self.database).and(remove_orphans(&self.database))?;
        for dir in &self.reset_dirs {
            remove_dir(dir)?;
        }
        Ok(())
    }

    fn os_passes(&self, check: fn(&dyn Vault) -> ChatResult<()>) -> KeyStorage {
        let _one_prompt_at_a_time = self.asking.lock().unwrap_or_else(PoisonError::into_inner);
        match check(self.os.as_ref()) {
            Ok(()) => KeyStorage::Os,
            Err(error) => {
                tracing::warn!(%error, "os keychain failed reset check, moving to file");
                KeyStorage::File
            }
        }
    }
}

fn empty(vault: &dyn Vault) -> ChatResult<()> {
    KeyName::ALL
        .into_iter()
        .try_for_each(|name| erase(vault, name))
}

fn probe(vault: &dyn Vault) -> ChatResult<()> {
    empty(vault)?;
    let sample = Uuid::new_v4().into_bytes();
    vault.save(KeyName::Database.as_str(), &sample)?;
    let back = match vault.load(KeyName::Database.as_str()) {
        Ok(back) => back,
        Err(error) => {
            let _ = vault.delete(KeyName::Database.as_str());
            return Err(error);
        }
    };
    erase(vault, KeyName::Database)?;
    if back.is_some_and(|back| back.as_slice() == sample.as_slice()) {
        Ok(())
    } else {
        Err(ChatError::Keychain)
    }
}

fn remove_dir(dir: &Path) -> ChatResult<()> {
    match fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => {
            tracing::warn!(path = %dir.display(), %error, "failed to clear local reset dir");
            Err(ChatError::Store)
        }
    }
}

pub(crate) fn lately(at: u64, now: u64) -> bool {
    now.saturating_sub(at) < RESET_RECENT_MS
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
mod tests {
    use super::{RESET_RECENT_MS, ResetPlan, choose_reset_plan, lately};
    use sc_chat::KeyStorage;

    #[test]
    fn week_counts_from_last_reset_and_clock_rollback_stays_recent() {
        assert!(lately(1_000, 1_000));
        assert!(lately(1_000, 1_000 + RESET_RECENT_MS - 1));
        assert!(!lately(1_000, 1_000 + RESET_RECENT_MS));
        assert!(lately(5_000, 1_000));
    }

    #[test]
    fn reset_plan_matches_platform_and_state() {
        assert_eq!(
            choose_reset_plan(true, false, KeyStorage::File, false),
            ResetPlan::File
        );
        assert_eq!(
            choose_reset_plan(true, false, KeyStorage::Os, true),
            ResetPlan::File
        );
        assert_eq!(
            choose_reset_plan(true, false, KeyStorage::Os, false),
            ResetPlan::InPlace
        );
        assert_eq!(
            choose_reset_plan(false, true, KeyStorage::Os, false),
            ResetPlan::Probe
        );
        assert_eq!(
            choose_reset_plan(false, false, KeyStorage::Os, false),
            ResetPlan::File
        );
    }
}
