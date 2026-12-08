use std::path::{Path, PathBuf};

use windows_registry::{CURRENT_USER, Key};

use crate::{AutostartConfig, ENTRY_NAME, windows_run_command};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const APPROVED_KEY: &str =
    "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
const LEGACY_VALUE_NAME: &str = "SoundCloud Desktop";

fn executable(config: &AutostartConfig) -> Result<PathBuf, String> {
    if let Some(exe) = &config.exe {
        return Ok(exe.clone());
    }
    std::env::current_exe().map_err(|e| e.to_string())
}

fn command_line(exe: &Path) -> String {
    windows_run_command(exe)
}

fn registered(name: &str) -> bool {
    CURRENT_USER
        .open(RUN_KEY)
        .and_then(|key| key.get_string(name))
        .is_ok()
}

fn disabled_by_user(name: &str) -> bool {
    CURRENT_USER
        .open(APPROVED_KEY)
        .and_then(|key| key.get_value(name))
        .is_ok_and(|value| value.first().is_some_and(|state| state & 1 == 1))
}

fn enabled_as(name: &str) -> bool {
    registered(name) && !disabled_by_user(name)
}

fn remove_value(key: &Key, name: &str) -> Result<(), String> {
    if key.get_value(name).is_err() {
        return Ok(());
    }
    key.remove_value(name).map_err(|e| e.to_string())
}

fn write_run_entry(value_name: &str, exe: Option<&Path>, enabled: bool) -> Result<(), String> {
    if let Ok(approved) = CURRENT_USER.options().read().write().open(APPROVED_KEY) {
        remove_value(&approved, value_name)?;
        if value_name != LEGACY_VALUE_NAME {
            remove_value(&approved, LEGACY_VALUE_NAME)?;
        }
    }
    if !enabled {
        if let Ok(run) = CURRENT_USER.options().read().write().open(RUN_KEY) {
            if value_name != LEGACY_VALUE_NAME {
                remove_value(&run, LEGACY_VALUE_NAME)?;
            }
            remove_value(&run, value_name)?;
        }
        return Ok(());
    }
    let exe = exe.ok_or_else(|| "missing executable path for autostart".to_owned())?;
    let run = CURRENT_USER.create(RUN_KEY).map_err(|e| e.to_string())?;
    if value_name != LEGACY_VALUE_NAME {
        remove_value(&run, LEGACY_VALUE_NAME)?;
    }
    run.set_string(value_name, command_line(exe))
        .map_err(|e| e.to_string())
}

pub fn set_run_entry_for_exe(exe: &Path, enabled: bool) -> Result<(), String> {
    write_run_entry(ENTRY_NAME, enabled.then_some(exe), enabled)
}

pub fn remove_run_entry() -> Result<(), String> {
    write_run_entry(ENTRY_NAME, None, false)
}

fn write_entry(config: &AutostartConfig, enabled: bool) -> Result<(), String> {
    let exe = if enabled {
        Some(executable(config)?)
    } else {
        None
    };
    write_run_entry(config.entry_name.as_str(), exe.as_deref(), enabled)
}

pub(crate) fn is_enabled(config: &AutostartConfig) -> bool {
    let value_name = config.entry_name.as_str();
    enabled_as(value_name) || (value_name != LEGACY_VALUE_NAME && enabled_as(LEGACY_VALUE_NAME))
}

pub(crate) async fn set_enabled(
    config: &AutostartConfig,
    enabled: bool,
    _reason: &str,
) -> Result<(), String> {
    let config = config.clone();
    tokio::task::spawn_blocking(move || write_entry(&config, enabled))
        .await
        .map_err(|e| e.to_string())?
}

pub(crate) fn refresh(config: &AutostartConfig) -> Result<(), String> {
    let enabled = is_enabled(config);
    let legacy = config.entry_name != LEGACY_VALUE_NAME && registered(LEGACY_VALUE_NAME);
    if enabled || legacy {
        return write_entry(config, enabled);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LOGIN_ARG;

    #[test]
    fn command_line_quotes_executable_and_appends_login_arg() {
        let cmd = command_line(Path::new(r"C:\Program Files\SoundCloud\soundcloud.exe"));
        assert_eq!(
            cmd,
            format!(r#""C:\Program Files\SoundCloud\soundcloud.exe" {LOGIN_ARG}"#)
        );
    }
}
