use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::install::{Runner, SystemRunner};
use crate::kind::InstallKind;
use crate::mirror::mirrored;

pub const GITHUB_REPO: &str = "zxcloli666/SoundCloud-Desktop";
pub const GITHUB_REPO_EN: &str = "zxcloli666/SoundCloud-Desktop-EN";
pub const MIRROR: &str = "https://images.scnative.dev";
pub const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

pub type SkipCallback = Arc<dyn Fn(Option<String>) + Send + Sync>;

pub struct UpdaterConfig {
    pub manifests: Vec<String>,
    pub release: Option<String>,
    pub release_en: Option<String>,
    pub mirror: String,
    pub pubkey: Option<String>,
    pub every: Option<Duration>,
    pub kind: Option<InstallKind>,
    pub exe: Option<PathBuf>,
    pub args: Vec<String>,
    pub runner: Arc<dyn Runner>,
    pub initial_skipped: Option<String>,
    pub on_skip: Option<SkipCallback>,
}

impl UpdaterConfig {
    pub fn system(pubkey: Option<&str>) -> Self {
        let manifest =
            format!("https://github.com/{GITHUB_REPO}/releases/latest/download/latest.json");
        Self {
            manifests: vec![manifest.clone(), mirrored(MIRROR, &manifest)],
            release: Some(release_api(GITHUB_REPO)),
            release_en: Some(release_api(GITHUB_REPO_EN)),
            mirror: MIRROR.to_owned(),
            pubkey: pubkey
                .map(str::trim)
                .filter(|key| !key.is_empty())
                .map(str::to_owned),
            every: Some(CHECK_EVERY),
            kind: None,
            exe: None,
            args: std::env::args().collect(),
            runner: Arc::new(SystemRunner),
            initial_skipped: None,
            on_skip: None,
        }
    }

    pub fn with_skipped_version(
        mut self,
        initial: Option<String>,
        on_skip: impl Fn(Option<String>) + Send + Sync + 'static,
    ) -> Self {
        self.initial_skipped = initial
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
        self.on_skip = Some(Arc::new(on_skip));
        self
    }

    pub fn disabled() -> Self {
        Self {
            manifests: Vec::new(),
            release: None,
            release_en: None,
            pubkey: None,
            every: None,
            ..Self::system(None)
        }
    }
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self::system(None)
    }
}

pub fn release_api(repo: &str) -> String {
    format!("https://api.github.com/repos/{repo}/releases/latest")
}
