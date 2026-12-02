use std::ffi::OsString;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use scd_autostart::{LOGIN_ARG, USER_RESTART_ENV};

use crate::env::SavedEnv;
use crate::render_mode::SAFE_RENDER_ARG;

const SCHEME_PREFIX: &str = "sc://";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestartPlan {
    pub program: PathBuf,
    pub args: Vec<String>,
}

pub fn filter_args<S: AsRef<str>>(args: &[S]) -> Vec<String> {
    args.iter()
        .skip(1)
        .filter(|arg| {
            let text = arg.as_ref();
            text != LOGIN_ARG && text != SAFE_RENDER_ARG && !is_sc_url(text)
        })
        .map(|arg| arg.as_ref().to_owned())
        .collect()
}

pub fn resolve_program() -> io::Result<PathBuf> {
    resolve_program_with(std::env::var_os("APPIMAGE"), std::env::current_exe())
}

pub fn resolve_program_with(
    appimage: Option<OsString>,
    current_exe: io::Result<PathBuf>,
) -> io::Result<PathBuf> {
    if cfg!(target_os = "linux")
        && let Some(path) = appimage
        && !path.is_empty()
    {
        return Ok(PathBuf::from(path));
    }
    current_exe
}

pub fn plan_current<S: AsRef<str>>(args: &[S]) -> io::Result<RestartPlan> {
    Ok(RestartPlan {
        program: resolve_program()?,
        args: filter_args(args),
    })
}

pub fn spawn_relaunch(plan: &RestartPlan, saved: &SavedEnv) -> io::Result<()> {
    let mut cmd = Command::new(&plan.program);
    cmd.args(&plan.args);
    saved.apply_to_command(&mut cmd);
    cmd.env(USER_RESTART_ENV, "1");
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _child = cmd.spawn()?;
    Ok(())
}

fn is_sc_url(raw: &str) -> bool {
    raw.trim()
        .get(..SCHEME_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(SCHEME_PREFIX))
}
