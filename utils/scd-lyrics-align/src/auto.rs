use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sc_app::Store;
use sc_auth::Auth;
use sc_cache::Cache;
use scd_settings::DesktopSettingsHandle;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::audio::has_cached_audio;
use crate::load_probe::LoadProbe;
use crate::models::ModelManager;
use crate::types::{LyricsAlignAutoPausedReason, LyricsAlignLoad};

pub const CALM_POLL: Duration = Duration::from_secs(2);
pub const HIGH_LOAD_POLL: Duration = Duration::from_secs(5);
pub const AUTO_COOLDOWN: Duration = Duration::from_secs(5);
pub const CALM_STREAK_NEEDED: u8 = 3;

const UI_LYRICS_PANEL_KEY: &str = "ui.lyrics_panel";
const UI_TRACK_LYRICS_KEY: &str = "ui.track_lyrics";
const PLAYER_NOW_KEY: &str = "player.now";

#[derive(Debug, Clone)]
pub struct PlainCandidate {
    pub urn: String,
    pub plain_hash: [u8; 32],
}

pub enum AutoDecision {
    None,
    Paused {
        urn: String,
        reason: LyricsAlignAutoPausedReason,
        load: Option<LyricsAlignLoad>,
        wait: Duration,
    },
    WaitingCalm {
        wait: Duration,
    },
    Run(PlainCandidate),
}

pub struct AutoWatcher {
    probe: LoadProbe,
    calm_streak: u8,
    last_finished: Option<Instant>,
    failed: HashSet<(String, [u8; 32])>,
}

impl Default for AutoWatcher {
    fn default() -> Self {
        Self::new()
    }
}

impl AutoWatcher {
    pub fn new() -> Self {
        Self {
            probe: LoadProbe::new(),
            calm_streak: 0,
            last_finished: None,
            failed: HashSet::new(),
        }
    }

    pub fn note_finished(&mut self) {
        self.last_finished = Some(Instant::now());
        self.calm_streak = 0;
    }

    pub fn note_failed(&mut self, urn: String, plain_hash: [u8; 32]) {
        if self.failed.len() >= 512 {
            self.failed.clear();
        }
        self.failed.insert((urn, plain_hash));
        self.calm_streak = 0;
    }

    pub fn clear_failed_urn(&mut self, urn: &str) {
        self.failed.retain(|(u, _)| u != urn);
    }

    pub fn probe_mid_run_yield(&mut self) -> Option<LyricsAlignLoad> {
        let sample = self.probe.sample()?;
        sample.should_yield_mid_run().then(|| sample.to_view())
    }

    pub fn evaluate(
        &mut self,
        store: &Store,
        desktop: &DesktopSettingsHandle,
        models: &Arc<ModelManager>,
        auth: &Auth,
        cache: &Cache,
        observed_urn: Option<&str>,
    ) -> AutoDecision {
        if !desktop.read(|s| s.lyrics_local_autosync) {
            self.calm_streak = 0;
            return AutoDecision::None;
        }
        let Some(candidate) = visible_plain_candidate(store, observed_urn) else {
            self.calm_streak = 0;
            return AutoDecision::None;
        };
        if self
            .failed
            .contains(&(candidate.urn.clone(), candidate.plain_hash))
        {
            self.calm_streak = 0;
            return AutoDecision::None;
        }
        if !models.is_ready() {
            self.calm_streak = 0;
            return AutoDecision::Paused {
                urn: candidate.urn,
                reason: LyricsAlignAutoPausedReason::ModelMissing,
                load: None,
                wait: HIGH_LOAD_POLL,
            };
        }
        if auth.session().user.is_none() {
            self.calm_streak = 0;
            return AutoDecision::Paused {
                urn: candidate.urn,
                reason: LyricsAlignAutoPausedReason::SignedOut,
                load: None,
                wait: HIGH_LOAD_POLL,
            };
        }
        let cached = has_cached_audio(cache, &candidate.urn);
        let playing = is_currently_playing(store, &candidate.urn);
        if !cached {
            self.calm_streak = 0;
            if playing {
                return AutoDecision::WaitingCalm { wait: CALM_POLL };
            }
            return AutoDecision::Paused {
                urn: candidate.urn,
                reason: LyricsAlignAutoPausedReason::NotCached,
                load: None,
                wait: HIGH_LOAD_POLL,
            };
        }
        if let Some(done_at) = self.last_finished {
            let elapsed = done_at.elapsed();
            if elapsed < AUTO_COOLDOWN {
                return AutoDecision::WaitingCalm {
                    wait: AUTO_COOLDOWN - elapsed,
                };
            }
        }
        let Some(sample) = self.probe.sample() else {
            return AutoDecision::WaitingCalm { wait: CALM_POLL };
        };
        if !sample.is_calm() {
            self.calm_streak = 0;
            return AutoDecision::Paused {
                urn: candidate.urn,
                reason: LyricsAlignAutoPausedReason::HighLoad,
                load: Some(sample.to_view()),
                wait: HIGH_LOAD_POLL,
            };
        }
        self.calm_streak = self.calm_streak.saturating_add(1);
        if self.calm_streak < CALM_STREAK_NEEDED {
            return AutoDecision::WaitingCalm { wait: CALM_POLL };
        }
        self.calm_streak = 0;
        AutoDecision::Run(candidate)
    }
}

pub fn hash_plain(text: &str) -> [u8; 32] {
    let digest = Sha256::digest(text.trim().as_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

pub fn visible_plain_candidate(
    store: &Store,
    observed_urn: Option<&str>,
) -> Option<PlainCandidate> {
    let mut urns: Vec<String> = Vec::with_capacity(3);
    if let Some(urn) = observed_urn.filter(|u| !u.is_empty()) {
        urns.push(urn.to_owned());
    }
    if let Some(urn) = read_visible_lyrics_urn(store, UI_LYRICS_PANEL_KEY)
        && !urns.iter().any(|u| u == &urn)
    {
        urns.push(urn);
    }
    if let Some(urn) = read_visible_lyrics_urn(store, UI_TRACK_LYRICS_KEY)
        && !urns.iter().any(|u| u == &urn)
    {
        urns.push(urn);
    }
    for urn in urns {
        if let Some(plain) = plain_text_of(store, &urn) {
            return Some(PlainCandidate {
                plain_hash: hash_plain(&plain),
                urn,
            });
        }
    }
    None
}

fn read_visible_lyrics_urn(store: &Store, key: &str) -> Option<String> {
    let slice = store.get(key)?;
    let open = slice.value.get("open").and_then(Value::as_bool)?;
    let tab = slice.value.get("tab").and_then(Value::as_str)?;
    if !open || tab != "lyrics" {
        return None;
    }
    if slice.value.get("right_panel_open").and_then(Value::as_bool) == Some(false) {
        return None;
    }
    slice
        .value
        .get("urn")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn plain_text_of(store: &Store, urn: &str) -> Option<String> {
    let key = format!("{}{urn}", sc_lyrics::FAMILY);
    let slice = store.get(&key)?;
    let status = slice.value.get("status").and_then(Value::as_str)?;
    if status != "plain" {
        return None;
    }
    let plain = slice.value.get("plain").and_then(Value::as_str)?;
    (!plain.trim().is_empty()).then(|| plain.to_owned())
}

fn is_currently_playing(store: &Store, urn: &str) -> bool {
    store
        .get(PLAYER_NOW_KEY)
        .is_some_and(|s| s.value.get("track").and_then(Value::as_str) == Some(urn))
}
