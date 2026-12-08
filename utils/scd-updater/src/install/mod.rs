#[cfg(unix)]
pub(crate) mod appimage;
#[cfg(target_os = "macos")]
pub(crate) mod macos;
pub(crate) mod relaunch;
pub(crate) mod windows;

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::kind::InstallKind;

pub use crate::install::relaunch::Launch;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Shell { program: PathBuf, params: String },
    MacApp { archive: PathBuf, bundle: PathBuf },
    AppImage { file: PathBuf, target: PathBuf },
}

pub trait Runner: Send + Sync {
    fn install(&self, step: &Step) -> io::Result<()>;
    fn relaunch(&self, launch: &Launch) -> io::Result<()>;
}

pub struct SystemRunner;

impl Runner for SystemRunner {
    fn install(&self, step: &Step) -> io::Result<()> {
        match step {
            Step::Shell { program, params } => shell(program, params),
            Step::MacApp { archive, bundle } => mac_app(archive, bundle),
            Step::AppImage { file, target } => app_image(file, target),
        }
    }

    fn relaunch(&self, launch: &Launch) -> io::Result<()> {
        let mut cmd = Command::new(&launch.program);
        cmd.args(&launch.args);
        for (key, value) in &launch.env {
            match value {
                Some(value) => {
                    cmd.env(key, value);
                }
                None => {
                    cmd.env_remove(key);
                }
            }
        }
        cmd.spawn().map(drop)
    }
}

pub(crate) struct Prepare<'a> {
    pub kind: InstallKind,
    pub file: &'a Path,
    pub version: &'a str,
    pub target: &'a Path,
    pub args: &'a [String],
}

pub(crate) fn prepare(job: &Prepare<'_>) -> io::Result<Step> {
    let head = head(job.file)?;
    match job.kind {
        InstallKind::Nsis | InstallKind::Msi => {
            windows::prepare(job.file, &head, job.version, job.args, std::env::temp_dir())
        }
        InstallKind::MacApp => Ok(Step::MacApp {
            archive: job.file.to_path_buf(),
            bundle: job.target.to_path_buf(),
        }),
        InstallKind::AppImage if is_elf(&head) => Ok(Step::AppImage {
            file: job.file.to_path_buf(),
            target: job.target.to_path_buf(),
        }),
        InstallKind::AppImage => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the update is not an AppImage",
        )),
        _ => Err(unsupported()),
    }
}

fn head(file: &Path) -> io::Result<Vec<u8>> {
    let mut head = Vec::with_capacity(64);
    File::open(file)?.take(64).read_to_end(&mut head)?;
    Ok(head)
}

fn is_elf(head: &[u8]) -> bool {
    head.len() > 52 && head.starts_with(&[0x7F, b'E', b'L', b'F'])
}

fn unsupported() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "this install cannot update itself",
    )
}

#[cfg(windows)]
fn shell(program: &Path, params: &str) -> io::Result<()> {
    windows::open(program, params)
}

#[cfg(not(windows))]
fn shell(_: &Path, _: &str) -> io::Result<()> {
    Err(unsupported())
}

#[cfg(target_os = "macos")]
fn mac_app(archive: &Path, bundle: &Path) -> io::Result<()> {
    macos::install(archive, bundle)
}

#[cfg(not(target_os = "macos"))]
fn mac_app(_: &Path, _: &Path) -> io::Result<()> {
    Err(unsupported())
}

#[cfg(unix)]
fn app_image(file: &Path, target: &Path) -> io::Result<()> {
    appimage::install(file, target)
}

#[cfg(not(unix))]
fn app_image(_: &Path, _: &Path) -> io::Result<()> {
    Err(unsupported())
}
