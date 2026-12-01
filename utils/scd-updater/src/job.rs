use std::fs::File;

use tempfile::TempPath;
use tokio::sync::watch;

use crate::download::{self, Stop};
use crate::handle::{Pending, UpdaterHandle};
use crate::install::{self, Prepare, relaunch};
use crate::mirror::origin_of;
use crate::signature;
use crate::status::{UpdateError, UpdatePhase, UpdaterStatus};

impl UpdaterHandle {
    pub fn install(&self) -> Option<UpdaterStatus> {
        let mut state = self.state();
        let startable = self.inner.slice.read(|status| {
            matches!(
                status.phase,
                UpdatePhase::Available | UpdatePhase::Error { .. }
            )
        });
        let update = state.update.clone().filter(|_| startable)?;
        let (cancel, cancelled) = watch::channel(false);
        state.cancel = Some(cancel);
        self.set_phase(UpdatePhase::Downloading {
            done: 0,
            total: None,
            stalled: false,
        });
        let handle = self.clone();
        self.inner
            .runtime
            .spawn(async move { handle.run(update, cancelled).await });
        Some(self.inner.slice.get())
    }

    async fn run(&self, update: Pending, mut cancelled: watch::Receiver<bool>) {
        let outcome = self.steps(&update, &mut cancelled).await;
        let mut state = self.state();
        state.cancel = None;
        match outcome {
            Ok(()) => {
                state.launch = relaunch::plan(
                    self.inner.slice.read(|status| status.info.kind),
                    &self.inner.target,
                    &self.inner.exe,
                    &self.inner.args,
                );
                self.set_phase(UpdatePhase::Ready);
                let closed = state.closed;
                drop(state);
                tracing::info!(version = %update.version, "update installed");
                if !closed {
                    self.inner.ready.send_replace(true);
                }
            }
            Err(phase) => self.set_phase(phase),
        }
    }

    async fn steps(
        &self,
        update: &Pending,
        cancelled: &mut watch::Receiver<bool>,
    ) -> Result<(), UpdatePhase> {
        let urls: Vec<String> = std::iter::once(update.url.clone())
            .chain(origin_of(&update.url))
            .collect();
        let slice = self.inner.slice.clone();
        let mut report = |done, total, stalled| {
            slice.update(|status| {
                if matches!(status.phase, UpdatePhase::Downloading { .. }) {
                    status.phase = UpdatePhase::Downloading {
                        done,
                        total,
                        stalled,
                    };
                }
            });
        };
        let file = download::download(
            &self.inner.net,
            &urls,
            &self.inner.parts,
            cancelled,
            &mut report,
        )
        .await
        .map_err(|stop| match stop {
            Stop::Cancelled => UpdatePhase::Available,
            Stop::Failed(error) => {
                tracing::warn!(%error, "update download failed");
                UpdatePhase::Error {
                    kind: UpdateError::Network,
                }
            }
        })?;
        self.set_phase(UpdatePhase::Verifying);
        let file = self.verify(file, update).await?;
        {
            let mut state = self.state();
            if *cancelled.borrow() || state.closed {
                return Err(UpdatePhase::Available);
            }
            state.cancel = None;
            self.set_phase(UpdatePhase::Installing);
        }
        self.apply(file, update).await
    }

    async fn verify(&self, file: TempPath, update: &Pending) -> Result<TempPath, UpdatePhase> {
        let pubkey = self.inner.pubkey.clone();
        let signature = update.signature.clone();
        let version = update.version.clone();
        let checked = tokio::task::spawn_blocking(move || {
            let result = File::open(&file)
                .map_err(|error| error.to_string())
                .and_then(|mut opened| {
                    signature::verify(&mut opened, &signature, &pubkey, &version)
                });
            result.map(|()| file)
        })
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
        checked.map_err(|error| {
            tracing::warn!(%error, "update signature rejected");
            UpdatePhase::Error {
                kind: UpdateError::Signature,
            }
        })
    }

    async fn apply(&self, file: TempPath, update: &Pending) -> Result<(), UpdatePhase> {
        let inner = self.inner.clone();
        let version = update.version.clone();
        let kind = self.inner.slice.read(|status| status.info.kind);
        let applied = tokio::task::spawn_blocking(move || {
            let step = install::prepare(&Prepare {
                kind,
                file: &file,
                version: &version,
                target: &inner.target,
                args: &inner.args,
            })?;
            inner.runner.install(&step)
        })
        .await
        .unwrap_or_else(|error| Err(std::io::Error::other(error)));
        applied.map_err(|error| {
            tracing::warn!(%error, "update install failed");
            UpdatePhase::Error {
                kind: UpdateError::Install,
            }
        })
    }
}
