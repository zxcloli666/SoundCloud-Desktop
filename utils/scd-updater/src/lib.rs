mod check;
mod config;
mod download;
mod fetch;
mod flatpak;
mod handle;
mod install;
mod job;
mod kind;
mod manifest;
mod manual;
mod mirror;
mod release;
mod rpc;
mod signature;
mod status;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
#[cfg(test)]
mod tests;

use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};

use sc_app::Builder;
use sc_net::Net;
use sc_settings::SettingsHandle;
use tokio::sync::watch;

use crate::handle::{Inner, State};

pub use crate::config::{
    CHECK_EVERY, GITHUB_REPO, GITHUB_REPO_EN, MIRROR, UpdaterConfig, release_api,
};
pub use crate::flatpak::FlatpakScope;
pub use crate::handle::UpdaterHandle;
pub use crate::install::{Launch, Runner, Step, SystemRunner};
pub use crate::kind::InstallKind;
pub use crate::manual::DOWNLOAD_PAGE_URL;
pub use crate::mirror::{mirrored, origin_of};
pub use crate::rpc::SkipVersionArgs;
pub use crate::status::{
    ManualUpdate, SLICE_KEY, UpdateAsset, UpdateError, UpdatePhase, UpdateRelease, UpdaterInfo,
    UpdaterStatus,
};

pub fn register(
    app: &mut Builder,
    config: UpdaterConfig,
    net: Net,
    settings: SettingsHandle,
) -> UpdaterHandle {
    let kind = config.kind.unwrap_or_else(kind::detect);
    let exe = config
        .exe
        .clone()
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_default();
    let pubkey = config
        .pubkey
        .clone()
        .filter(|key| signature::usable_key(key));
    if config.pubkey.is_some() && pubkey.is_none() {
        tracing::warn!("updater public key is unusable, self-update disabled");
    }
    let info = UpdaterInfo {
        os: std::env::consts::OS.to_owned(),
        arch: std::env::consts::ARCH.to_owned(),
        kind,
        self_update: pubkey.is_some() && !config.manifests.is_empty() && kind.self_updatable(),
        flatpak_scope: (kind == InstallKind::Flatpak)
            .then(flatpak::detect_scope)
            .flatten(),
    };
    let parts = app.config().cache_dir.join("updater");
    download::sweep(&parts);
    if matches!(kind, InstallKind::Nsis | InstallKind::Msi) {
        install::windows::sweep(&std::env::temp_dir());
    }
    let initial_skipped = config.initial_skipped;
    let initial = UpdaterStatus {
        info,
        phase: UpdatePhase::Idle,
        release: None,
        checked_at: None,
        prompt: false,
        skipped_version: initial_skipped.clone(),
    };
    let handle = UpdaterHandle {
        inner: Arc::new(Inner {
            net,
            settings,
            runtime: app.runtime().clone(),
            slice: app.slice(SLICE_KEY, initial),
            manifests: config.manifests,
            release: config.release,
            release_en: config.release_en,
            mirror: config.mirror,
            pubkey: pubkey.unwrap_or_default(),
            current: manifest::parse_version(&app.config().version).ok(),
            targets: manifest::targets(manifest::updater_os(), manifest::updater_arch(), kind),
            target: kind::install_path(kind, &exe),
            exe,
            args: install::relaunch::restart_args(&config.args),
            parts,
            runner: config.runner,
            on_skip: config.on_skip,
            ids: AtomicU32::new(0),
            state: Mutex::new(State {
                skipped: initial_skipped,
                ..State::default()
            }),
            ready: watch::channel(false).0,
        }),
    };
    app.provide(handle.clone());
    rpc::register_methods(app);
    if let Some(every) = config.every {
        handle.start(every);
    }
    handle
}
