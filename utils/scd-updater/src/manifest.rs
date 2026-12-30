use std::collections::HashMap;

use semver::Version;
use serde::Deserialize;
use url::Url;

use crate::kind::InstallKind;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Platform {
    pub url: String,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Data {
    Static(HashMap<String, Platform>),
    Dynamic(Platform),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub notes: Option<String>,
    pub date: Option<String>,
    pub force: bool,
    data: Data,
}

#[derive(Deserialize)]
struct Raw {
    #[serde(alias = "name")]
    version: String,
    notes: Option<String>,
    pub_date: Option<String>,
    #[serde(default)]
    force: bool,
    platforms: Option<HashMap<String, Platform>>,
    url: Option<String>,
    signature: Option<String>,
}

impl Manifest {
    pub fn parse(json: &[u8]) -> Result<Self, String> {
        let raw: Raw = serde_json::from_slice(json).map_err(|error| error.to_string())?;
        let version = parse_version(&raw.version)?;
        let data = match (raw.platforms, raw.url, raw.signature) {
            (Some(platforms), _, _) => Data::Static(platforms),
            (None, Some(url), Some(signature)) => Data::Dynamic(Platform { url, signature }),
            (None, None, _) => return Err("the `url` field was not set".to_owned()),
            (None, Some(_), None) => return Err("the `signature` field was not set".to_owned()),
        };
        let urls: Vec<&str> = match &data {
            Data::Static(platforms) => platforms.values().map(|p| p.url.as_str()).collect(),
            Data::Dynamic(platform) => vec![platform.url.as_str()],
        };
        if let Some(bad) = urls.into_iter().find(|url| Url::parse(url).is_err()) {
            return Err(format!("bad download url {bad}"));
        }
        Ok(Self {
            version,
            notes: raw.notes,
            date: raw.pub_date,
            force: raw.force,
            data,
        })
    }

    pub fn pick(&self, targets: &[String]) -> Option<&Platform> {
        match &self.data {
            Data::Dynamic(platform) => Some(platform),
            Data::Static(platforms) => targets.iter().find_map(|key| platforms.get(key)),
        }
    }
}

pub fn parse_version(raw: &str) -> Result<Version, String> {
    Version::parse(raw.trim().trim_start_matches('v')).map_err(|error| error.to_string())
}

pub fn newer(remote: &Version, current: &Version) -> bool {
    remote > current
}

pub fn targets(os: &str, arch: &str, kind: InstallKind) -> Vec<String> {
    let mut keys = Vec::new();
    if let Some(installer) = kind.installer() {
        keys.push(format!("{os}-{arch}-{installer}"));
    }
    keys.push(format!("{os}-{arch}"));
    keys
}

pub fn updater_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "darwin"
    } else if cfg!(windows) {
        "windows"
    } else {
        "linux"
    }
}

pub fn updater_arch() -> &'static str {
    if cfg!(target_arch = "x86") {
        "i686"
    } else if cfg!(target_arch = "arm") {
        "armv7"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "riscv64") {
        "riscv64"
    } else {
        "x86_64"
    }
}
