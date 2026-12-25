use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use sc_app::Store;
use sc_lyrics::{Lyrics, OwnInput};
use serde_json::Value;
use tokio::sync::Notify;

use crate::align::{AlignError, run_alignment};
use crate::audio::{AudioError, decode_track_pcm, resolve_audio_path};
use crate::auto::hash_plain;
use crate::types::{
    LyricsAlignAutoPausedReason, LyricsAlignErrorKind, LyricsAlignLoad, LyricsAlignNotice,
    LyricsAlignPhase,
};

use super::Coordinator;
use super::state::{RunOutcome, RunningJob};

impl Coordinator {
    pub(super) async fn run_one(
        self: &Arc<Self>,
        urn: String,
        auto: bool,
        plain_hash: Option<[u8; 32]>,
    ) -> RunOutcome {
        let Some(model_dir) = self.models.model_dir() else {
            self.fail_job(&urn, LyricsAlignErrorKind::ModelMissing, auto, plain_hash);
            return RunOutcome::Other;
        };
        if self.auth.session().user.is_none() {
            self.fail_job(&urn, LyricsAlignErrorKind::SignInRequired, auto, plain_hash);
            return RunOutcome::Other;
        }
        let Some(plain_text) =
            read_plain_lyrics(&self.store, &self.lyrics, &urn).filter(|t| !t.trim().is_empty())
        else {
            self.fail_job(&urn, LyricsAlignErrorKind::NoPlainLyrics, auto, plain_hash);
            return RunOutcome::Other;
        };
        let plain_hash = plain_hash.or_else(|| Some(hash_plain(&plain_text)));
        let title = read_track_title(&self.store, &urn);
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_notify = Arc::new(Notify::new());
        self.set_active(Some(RunningJob {
            urn: urn.clone(),
            title: title.clone(),
            phase: LyricsAlignPhase::LoadingAudio,
            percent: 0,
            auto,
            cancel: cancel.clone(),
            cancel_notify: cancel_notify.clone(),
        }));

        let audio_path = if cancel.load(Ordering::Relaxed) {
            Err(AudioError::Cancelled)
        } else {
            tokio::select! {
                biased;
                _ = cancel_notify.notified() => Err(AudioError::Cancelled),
                res = resolve_audio_path(&self.cache, &self.local, &urn, !auto) => res,
            }
        };
        let audio_path = match audio_path {
            Ok(path) => path,
            Err(AudioError::Cancelled) => {
                self.set_active(None);
                return RunOutcome::Other;
            }
            Err(AudioError::Kind(kind, detail)) => {
                tracing::warn!(%urn, %detail, "local lyrics audio resolve failed");
                self.fail_job(&urn, kind, auto, plain_hash);
                return RunOutcome::Other;
            }
        };
        if cancel.load(Ordering::Relaxed) {
            self.set_active(None);
            return RunOutcome::Other;
        }
        let pcm = match decode_track_pcm(audio_path, cancel.clone()).await {
            Ok(pcm) => pcm,
            Err(AudioError::Cancelled) => {
                self.set_active(None);
                return RunOutcome::Other;
            }
            Err(AudioError::Kind(kind, detail)) => {
                tracing::warn!(%urn, %detail, "local lyrics audio decode failed");
                self.fail_job(&urn, kind, auto, plain_hash);
                return RunOutcome::Other;
            }
        };
        self.update_progress(LyricsAlignPhase::Aligning, 1);

        let sessions = self.sessions.clone();
        let spec = self.models.spec().clone();
        let this = self.clone();
        let cancel_bg = cancel.clone();
        let yield_load: Arc<Mutex<Option<LyricsAlignLoad>>> = Arc::new(Mutex::new(None));
        let yield_load_bg = yield_load.clone();
        let aligned = tokio::task::spawn_blocking(move || {
            run_alignment(
                &sessions,
                &spec,
                &model_dir,
                &pcm,
                &plain_text,
                &cancel_bg,
                |pct| this.update_progress(LyricsAlignPhase::Aligning, pct.max(1)),
                || {
                    if !auto {
                        return false;
                    }
                    let load = this
                        .auto
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .probe_mid_run_yield();
                    if let Some(load) = load {
                        *yield_load_bg.lock().unwrap_or_else(PoisonError::into_inner) = Some(load);
                        return true;
                    }
                    false
                },
            )
        })
        .await;

        let output = match aligned {
            Ok(Ok(out)) => out,
            Ok(Err(AlignError::Cancelled)) => {
                self.set_active(None);
                return RunOutcome::Other;
            }
            Ok(Err(AlignError::YieldedHighLoad)) => {
                let load = *yield_load.lock().unwrap_or_else(PoisonError::into_inner);
                self.set_active(None);
                self.set_auto_pause(Some(LyricsAlignAutoPausedReason::HighLoad), Some(urn), load);
                return RunOutcome::YieldedHighLoad;
            }
            Ok(Err(AlignError::Kind(kind, detail))) => {
                tracing::warn!(%urn, %detail, "local lyrics alignment failed");
                self.fail_job(&urn, kind, auto, plain_hash);
                return RunOutcome::Other;
            }
            Err(err) => {
                tracing::warn!(%urn, %err, "local lyrics alignment task panicked");
                self.fail_job(&urn, LyricsAlignErrorKind::Failed, auto, plain_hash);
                return RunOutcome::Other;
            }
        };

        self.update_progress(LyricsAlignPhase::Saving, 98);
        let save = self.lyrics.save_own(
            &urn,
            OwnInput {
                synced_lrc: Some(output.lrc),
                ..Default::default()
            },
        );
        match save {
            Ok(()) => {
                self.set_active(None);
                self.notice
                    .emit(&LyricsAlignNotice::Completed { urn, title, auto });
                RunOutcome::Completed
            }
            Err(err) => {
                let kind = if err.code == "signed_out" {
                    LyricsAlignErrorKind::SignInRequired
                } else {
                    LyricsAlignErrorKind::SaveFailed
                };
                self.fail_job(&urn, kind, auto, plain_hash);
                RunOutcome::Other
            }
        }
    }
}

fn read_plain_lyrics(store: &Store, lyrics: &Lyrics, urn: &str) -> Option<String> {
    let key = format!("{}{urn}", sc_lyrics::FAMILY);
    if let Some(plain) = store
        .get(&key)
        .and_then(|s| {
            s.value
                .get("plain")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
    {
        return Some(plain);
    }
    let edited = lyrics.edit_text(urn);
    (!edited.trim().is_empty()).then_some(edited)
}

fn read_track_title(store: &Store, urn: &str) -> Option<String> {
    if let Some(title) = store
        .get("ui.player_track")
        .filter(|s| s.value.get("urn").and_then(Value::as_str) == Some(urn))
        .and_then(|s| {
            s.value
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
    {
        return Some(title);
    }
    store
        .get("ui.track_hero")
        .filter(|s| s.value.get("urn").and_then(Value::as_str) == Some(urn))
        .and_then(|s| {
            s.value
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|t| !t.trim().is_empty())
}
