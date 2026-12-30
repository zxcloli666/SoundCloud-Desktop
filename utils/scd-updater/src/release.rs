use semver::Version;
use serde::Deserialize;

use crate::manifest::{Manifest, parse_version};
use crate::manual;
use crate::mirror::mirrored;
use crate::status::{UpdateRelease, UpdaterInfo};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GithubAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub html_url: Option<String>,
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<GithubAsset>,
}

impl GithubRelease {
    fn is(&self, version: &Version) -> bool {
        parse_version(&self.tag_name).is_ok_and(|tag| &tag == version)
    }
}

pub struct Described {
    pub main: Option<GithubRelease>,
    pub english: Option<GithubRelease>,
}

pub fn describe(
    manifest: &Manifest,
    described: Described,
    info: &UpdaterInfo,
    mirror: &str,
) -> UpdateRelease {
    let version = &manifest.version;
    let main = described.main.filter(|release| release.is(version));
    let english = described.english.filter(|release| release.is(version));
    let shown = english.as_ref().or(main.as_ref());
    let page = shown
        .and_then(|release| release.html_url.as_deref())
        .map(|url| mirrored(mirror, url));
    let assets = main.as_ref().map_or(&[][..], |release| &release.assets);
    UpdateRelease {
        version: version.to_string(),
        title: shown
            .and_then(|release| release.name.clone())
            .filter(|name| !name.is_empty()),
        notes: shown
            .and_then(|release| release.body.clone())
            .or_else(|| manifest.notes.clone())
            .filter(|notes| !notes.is_empty()),
        date: manifest
            .date
            .clone()
            .or_else(|| shown.and_then(|release| release.published_at.clone())),
        force: manifest.force,
        manual: manual::build(info, assets, mirror, page),
    }
}
