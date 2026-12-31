use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sc_settings::Language;

use crate::fetch;
use crate::handle::{Pending, UpdaterHandle};
use crate::manifest::{Manifest, newer};
use crate::mirror::mirrored;
use crate::release::{self, Described, GithubRelease};
use crate::status::{UpdateError, UpdatePhase, UpdaterStatus};

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const RELEASE_DIRECT_TIMEOUT: Duration = Duration::from_secs(8);

type Found = Result<Option<(Manifest, Described)>, UpdateError>;

impl UpdaterHandle {
    pub async fn check(&self) -> UpdaterStatus {
        let handle = self.clone();
        let check = self
            .inner
            .runtime
            .spawn(async move { handle.check_now(true).await });
        check.await.unwrap_or_else(|_| self.inner.slice.get())
    }

    pub(crate) async fn check_now(&self, manual: bool) -> UpdaterStatus {
        if self.begin_check() {
            let found = self.lookup().await;
            self.settle(found, manual);
        }
        self.inner.slice.get()
    }

    fn begin_check(&self) -> bool {
        let _state = self.state();
        let mut status = self.inner.slice.get();
        if status.phase.busy() {
            return false;
        }
        status.phase = UpdatePhase::Checking;
        self.inner.slice.set(status);
        true
    }

    async fn lookup(&self) -> Found {
        let manifest = self.manifest().await?;
        let current = self.inner.current.as_ref().ok_or(UpdateError::Manifest)?;
        if !newer(&manifest.version, current) {
            return Ok(None);
        }
        let english = self.inner.settings.read(|settings| settings.language) != Language::Ru;
        let english_url = self.inner.release_en.as_deref().filter(|_| english);
        let (main, english) = tokio::join!(
            self.github(self.inner.release.as_deref()),
            self.github(english_url)
        );
        Ok(Some((manifest, Described { main, english })))
    }

    async fn manifest(&self) -> Result<Manifest, UpdateError> {
        let mut failure = UpdateError::Network;
        for url in &self.inner.manifests {
            let body = match fetch::get(&self.inner.net, self.next_id(), url, CHECK_TIMEOUT).await {
                Ok(body) => body,
                Err(error) => {
                    tracing::warn!(%error, "update manifest unreachable");
                    failure = UpdateError::Network;
                    continue;
                }
            };
            match Manifest::parse(&body) {
                Ok(manifest) => return Ok(manifest),
                Err(error) => {
                    tracing::warn!(%url, %error, "update manifest unreadable");
                    failure = UpdateError::Manifest;
                }
            }
        }
        Err(failure)
    }

    async fn github(&self, url: Option<&str>) -> Option<GithubRelease> {
        let url = url?;
        let mirror = mirrored(&self.inner.mirror, url);
        for (url, timeout) in [(url, RELEASE_DIRECT_TIMEOUT), (&mirror, CHECK_TIMEOUT)] {
            let body = fetch::get(&self.inner.net, self.next_id(), url, timeout).await;
            if let Some(release) = body
                .ok()
                .and_then(|body| serde_json::from_slice(&body).ok())
            {
                return Some(release);
            }
        }
        None
    }

    fn settle(&self, found: Found, manual: bool) {
        let mut state = self.state();
        let mut status = self.inner.slice.get();
        status.checked_at = Some(now_ms());
        match found {
            Ok(None) => {
                state.update = None;
                status.phase = UpdatePhase::Idle;
                status.release = None;
                status.prompt = false;
            }
            Ok(Some((manifest, described))) => {
                let release =
                    release::describe(&manifest, described, &status.info, &self.inner.mirror);
                state.update = status
                    .info
                    .self_update
                    .then(|| manifest.pick(&self.inner.targets))
                    .flatten()
                    .map(|platform| Pending {
                        version: release.version.clone(),
                        url: platform.url.clone(),
                        signature: platform.signature.clone(),
                    });
                let skipped =
                    !release.force && state.skipped.as_deref() == Some(release.version.as_str());
                let dismissed =
                    !release.force && state.dismissed.as_deref() == Some(release.version.as_str());
                let silenced = !manual && (dismissed || skipped);
                status.prompt = release.force || status.prompt || !silenced;
                status.phase = waiting(state.update.is_some());
                status.release = Some(release);
            }
            Err(kind) => {
                tracing::warn!(?kind, "update check failed");
                status.phase = match status.release {
                    Some(_) => waiting(state.update.is_some()),
                    None => UpdatePhase::Error { kind },
                };
            }
        }
        self.inner.slice.set(status);
    }
}

fn waiting(installable: bool) -> UpdatePhase {
    if installable {
        UpdatePhase::Available
    } else {
        UpdatePhase::Manual
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}
