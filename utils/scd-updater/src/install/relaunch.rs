use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::kind::InstallKind;

const LOGIN_ARG: &str = "--autostart";
const SAFE_RENDER_ARG: &str = "--safe-render";
const EXECUTABLE_KEY: &str = "<key>CFBundleExecutable</key>";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, Option<OsString>)>,
}

pub(crate) fn restart_args(args: &[String]) -> Vec<String> {
    args.iter()
        .skip(1)
        .filter(|arg| arg.starts_with("--") && *arg != LOGIN_ARG && *arg != SAFE_RENDER_ARG)
        .cloned()
        .collect()
}

pub(crate) fn plan(
    kind: InstallKind,
    target: &Path,
    exe: &Path,
    args: &[String],
) -> Option<Launch> {
    let program = match kind {
        InstallKind::MacApp => bundle_executable(target, exe),
        InstallKind::AppImage => target.to_path_buf(),
        _ => return None,
    };
    Some(Launch {
        program,
        args: args.to_vec(),
        env: Vec::new(),
    })
}

pub(crate) fn bundle_executable(bundle: &Path, exe: &Path) -> PathBuf {
    let contents = bundle.join("Contents");
    let name = std::fs::read_to_string(contents.join("Info.plist"))
        .ok()
        .and_then(|plist| plist_executable(&plist))
        .map(PathBuf::from)
        .or_else(|| exe.file_name().map(PathBuf::from))
        .unwrap_or_default();
    contents.join("MacOS").join(name)
}

pub(crate) fn plist_executable(plist: &str) -> Option<String> {
    let after = &plist[plist.find(EXECUTABLE_KEY)? + EXECUTABLE_KEY.len()..];
    let value = after.trim_start().strip_prefix("<string>")?;
    let name = value[..value.find("</string>")?].trim();
    (!name.is_empty() && !name.contains('/')).then(|| name.to_owned())
}
