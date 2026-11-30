use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use sc_deep_link::AuthCallback;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const PENDING_TTL: Duration = Duration::from_secs(15 * 60);
const MAX_SEEN_STATES: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum InstanceLink {
    Auth { code: String, state: String },
}

impl InstanceLink {
    fn dedup_key(&self) -> &str {
        match self {
            Self::Auth { state, .. } => state,
        }
    }
}

impl From<AuthCallback> for InstanceLink {
    fn from(callback: AuthCallback) -> Self {
        Self::Auth {
            code: callback.code,
            state: callback.state,
        }
    }
}

pub fn parse_link(raw: &str) -> Result<InstanceLink, sc_deep_link::Error> {
    sc_deep_link::parse_auth(raw).map(InstanceLink::from)
}

pub fn looks_like_sc_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed
        .get(..5)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("sc://"))
}

#[derive(Default)]
struct Slots {
    seen: VecDeque<String>,
    pending: Option<(InstanceLink, Instant)>,
}

#[derive(Default)]
pub(crate) struct Inbox(Mutex<Slots>);

impl Inbox {
    pub(crate) fn accept(&self, link: &InstanceLink, at: Instant) -> bool {
        let mut slots = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let key = link.dedup_key();
        if slots.seen.iter().any(|seen| seen == key) {
            return false;
        }
        if slots.seen.len() == MAX_SEEN_STATES {
            slots.seen.pop_front();
        }
        slots.seen.push_back(key.to_owned());
        slots.pending = Some((link.clone(), at));
        true
    }

    pub(crate) fn take(&self, now: Instant) -> Option<InstanceLink> {
        let mut slots = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let (link, at) = slots.pending.take()?;
        (now.saturating_duration_since(at) <= PENDING_TTL).then_some(link)
    }

    pub(crate) fn has_pending(&self, now: Instant) -> bool {
        let mut slots = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        match &slots.pending {
            Some((_, at)) if now.saturating_duration_since(*at) <= PENDING_TTL => true,
            Some(_) => {
                slots.pending = None;
                false
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(state: &str) -> InstanceLink {
        InstanceLink::Auth {
            code: "c".into(),
            state: state.into(),
        }
    }

    #[test]
    fn the_same_state_passes_once_even_non_adjacently() {
        let inbox = Inbox::default();
        let now = Instant::now();
        assert!(inbox.accept(&link("a"), now));
        assert!(!inbox.accept(&link("a"), now));
        assert!(inbox.accept(&link("b"), now));
        assert!(!inbox.accept(&link("b"), now));
        assert!(!inbox.accept(&link("a"), now));
    }

    #[test]
    fn pending_is_taken_once_and_keeps_latest() {
        let inbox = Inbox::default();
        let now = Instant::now();
        inbox.accept(&link("a"), now);
        inbox.accept(&link("b"), now);
        assert!(inbox.has_pending(now));
        assert_eq!(inbox.take(now), Some(link("b")));
        assert!(!inbox.has_pending(now));
        assert!(inbox.take(now).is_none());
    }

    #[test]
    fn pending_expires_after_fifteen_minutes() {
        let inbox = Inbox::default();
        let at = Instant::now();
        inbox.accept(&link("a"), at);
        assert!(
            inbox
                .take(at + PENDING_TTL + Duration::from_secs(1))
                .is_none()
        );
        inbox.accept(&link("b"), at);
        assert!(inbox.take(at + PENDING_TTL).is_some());
    }

    #[test]
    fn taken_pending_does_not_reopen_state() {
        let inbox = Inbox::default();
        let at = Instant::now();
        inbox.accept(&link("a"), at);
        assert!(inbox.take(at).is_some());
        assert!(!inbox.accept(&link("a"), at));
        assert!(inbox.take(at).is_none());
    }

    #[test]
    fn parses_auth_and_serializes_in_camel_case() {
        let parsed = parse_link("sc://auth?code=c&state=s&x=1").unwrap();
        assert_eq!(
            serde_json::to_string(&parsed).unwrap(),
            r#"{"kind":"auth","code":"c","state":"s"}"#
        );
        assert!(parse_link("https://auth?code=c&state=s").is_err());
    }

    #[test]
    fn detects_sc_urls_case_insensitively() {
        assert!(looks_like_sc_url("sc://auth?code=c&state=s"));
        assert!(looks_like_sc_url("  SC://AUTH?code=c&state=s "));
        assert!(!looks_like_sc_url("--autostart"));
        assert!(!looks_like_sc_url("/usr/bin/soundcloud-desktop"));
    }
}
