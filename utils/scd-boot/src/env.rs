use std::ffi::OsString;
use std::process::Command;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavedEnv {
    entries: Vec<(&'static str, Option<OsString>)>,
}

impl SavedEnv {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_once(&mut self, key: &'static str) {
        if self.entries.iter().any(|(existing, _)| *existing == key) {
            return;
        }
        self.entries.push((key, std::env::var_os(key)));
    }

    pub fn insert_original(&mut self, key: &'static str, original: Option<OsString>) {
        if let Some((_, slot)) = self
            .entries
            .iter_mut()
            .find(|(existing, _)| *existing == key)
        {
            *slot = original;
            return;
        }
        self.entries.push((key, original));
    }

    pub fn apply_if_unset(&mut self, key: &'static str, value: &str) {
        if std::env::var_os(key).is_none() {
            self.record_once(key);
            unsafe { std::env::set_var(key, value) };
        }
    }

    pub fn apply_force(&mut self, key: &'static str, value: &str) {
        self.record_once(key);
        unsafe { std::env::set_var(key, value) };
    }

    pub fn restore_all(&self) {
        for (key, original) in &self.entries {
            match original {
                Some(value) => unsafe { std::env::set_var(key, value) },
                None => unsafe { std::env::remove_var(key) },
            }
        }
    }

    pub fn apply_to_command(&self, cmd: &mut Command) {
        for (key, original) in &self.entries {
            match original {
                Some(value) => {
                    cmd.env(key, value);
                }
                None => {
                    cmd.env_remove(key);
                }
            }
        }
    }

    pub fn entries(&self) -> &[(&'static str, Option<OsString>)] {
        &self.entries
    }
}
