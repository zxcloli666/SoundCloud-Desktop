use sc_app::Store;
use sc_library::{Delivery, ListKey, Stats, SuperlikeQuota, WaitKind, WaitLane};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use super::types::{LibraryNoticeKind, LibrarySyncNotice};

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct AuthUserSnap {
    pub urn: String,
    pub username: String,
    #[serde(rename = "avatar_url")]
    pub avatar_url: Option<String>,
    #[serde(rename = "playlist_count")]
    pub playlist_count: Option<u64>,
    #[serde(rename = "followings_count")]
    pub followings_count: Option<u64>,
    #[serde(rename = "public_favorites_count")]
    pub public_favorites_count: Option<u64>,
    #[serde(rename = "likes_count")]
    pub likes_count: Option<u64>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct AuthSnap {
    pub logged_in: bool,
    pub validated: bool,
    pub premium: bool,
    pub user: Option<AuthUserSnap>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct AccountSnap {
    pub avatar_url: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct HostsSnap {
    pub offline: bool,
    pub offline_bypass: bool,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct QuotaSnap {
    pub used: u32,
    pub limit: Option<u32>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct CountsSnap {
    pub disliked: u32,
    pub superlikes: Option<QuotaSnap>,
}

impl CountsSnap {
    pub fn quota(&self) -> Option<SuperlikeQuota> {
        self.superlikes.as_ref().map(|q| SuperlikeQuota {
            used: q.used,
            limit: q.limit,
        })
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct LocalLibSnap {
    pub playable_count: usize,
    pub rail_urns: Vec<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct WaitSnap {
    pub lane: Option<String>,
    pub ahead: u64,
    pub eta_seconds: u64,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct SyncSnap {
    pub state: String,
    pub waiting: Option<String>,
    pub error_code: Option<String>,
    pub queued_since: Option<String>,
    pub waiting_since: Option<u64>,
    pub long_at: Option<u64>,
    pub retry_at: u64,
    pub wait: Option<WaitSnap>,
    pub wait_at: u64,
    pub synced_items: Option<u64>,
    pub track_count: Option<u64>,
    pub delivery: Option<String>,
    pub unreadable: bool,
}

impl SyncSnap {
    pub fn delivery(&self) -> Option<Delivery> {
        match self.delivery.as_deref() {
            Some("sending") => Some(Delivery::Sending),
            Some("blocked") => Some(Delivery::Blocked),
            _ => None,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "snake_case", default)]
pub struct ListSnap {
    pub items: Vec<String>,
    pub loading: bool,
    pub fetching: bool,
    pub loading_more: bool,
    pub more: bool,
    pub error: Option<Value>,
    pub total: Option<u64>,
    pub sync: Option<SyncSnap>,
    pub page: Option<Value>,
}

impl ListSnap {
    pub fn error_message(&self) -> Option<String> {
        let err = self.error.as_ref()?;
        err.get("message")
            .and_then(Value::as_str)
            .or_else(|| err.as_str())
            .map(str::to_owned)
    }

    pub fn releases_heard(&self) -> Vec<String> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        if page.get("page").and_then(Value::as_str) != Some("releases") {
            return Vec::new();
        }
        page.get("heard")
            .cloned()
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default()
    }

    pub fn releases_entries(&self) -> Vec<sc_library::ReleaseEntry> {
        if let Some(page) = &self.page
            && page.get("page").and_then(Value::as_str) == Some("releases")
            && let Some(entries) = page
                .get("entries")
                .cloned()
                .and_then(|v| serde_json::from_value::<Vec<sc_library::ReleaseEntry>>(v).ok())
            && !entries.is_empty()
        {
            return entries;
        }
        self.items
            .iter()
            .map(|urn| sc_library::ReleaseEntry::Track {
                urn: urn.clone(),
                released_at: None,
            })
            .collect()
    }

    pub fn stats(&self) -> Option<Stats> {
        let page = self.page.as_ref()?;
        if page.get("page").and_then(Value::as_str) != Some("stats") {
            return None;
        }
        serde_json::from_value(page.get("stats")?.clone()).ok()
    }

    pub fn wait_notice(&self) -> Option<LibrarySyncNotice> {
        let sync = self.sync.as_ref()?;
        let waiting = parse_wait_kind(sync.waiting.as_deref()?)?;
        let kind = match sync.state.as_str() {
            "syncing" => LibraryNoticeKind::Syncing,
            "stalled" => LibraryNoticeKind::Stalled,
            _ => return None,
        };
        Some(notice_from_sync(kind, sync, Some(waiting)))
    }

    pub fn notice(&self) -> Option<LibrarySyncNotice> {
        if let Some(sync) = &self.sync {
            match sync.state.as_str() {
                "syncing" => {
                    return Some(notice_from_sync(
                        LibraryNoticeKind::Syncing,
                        sync,
                        sync.waiting.as_deref().and_then(parse_wait_kind),
                    ));
                }
                "stalled" => {
                    return Some(notice_from_sync(
                        LibraryNoticeKind::Stalled,
                        sync,
                        sync.waiting.as_deref().and_then(parse_wait_kind),
                    ));
                }
                "refused" => {
                    return Some(LibrarySyncNotice {
                        kind: LibraryNoticeKind::Refused,
                        waiting: None,
                        lane: None,
                        ahead: None,
                        eta_seconds: None,
                        error_code: sync.error_code.clone(),
                        queued_since: sync.queued_since.clone(),
                        waiting_since: sync.waiting_since,
                        long_at: sync.long_at,
                        retry_at: sync.retry_at,
                        wait_at: sync.wait_at,
                        synced_items: sync.synced_items,
                    });
                }
                _ => {}
            }
        }
        self.error.as_ref().map(|_| LibrarySyncNotice {
            kind: LibraryNoticeKind::Failed,
            waiting: None,
            lane: None,
            ahead: None,
            eta_seconds: None,
            error_code: None,
            queued_since: None,
            waiting_since: None,
            long_at: None,
            retry_at: 0,
            wait_at: 0,
            synced_items: None,
        })
    }
}

fn parse_wait_kind(raw: &str) -> Option<WaitKind> {
    match raw {
        "syncing" => Some(WaitKind::Syncing),
        "stalled" => Some(WaitKind::Stalled),
        _ => None,
    }
}

fn parse_wait_lane(raw: &str) -> Option<WaitLane> {
    match raw {
        "read" => Some(WaitLane::Read),
        "queue" => Some(WaitLane::Queue),
        _ => None,
    }
}

fn notice_from_sync(
    kind: LibraryNoticeKind,
    sync: &SyncSnap,
    waiting: Option<WaitKind>,
) -> LibrarySyncNotice {
    LibrarySyncNotice {
        kind,
        waiting,
        lane: sync
            .wait
            .as_ref()
            .and_then(|w| w.lane.as_deref())
            .and_then(parse_wait_lane),
        ahead: sync.wait.as_ref().map(|w| w.ahead),
        eta_seconds: sync.wait.as_ref().map(|w| w.eta_seconds),
        error_code: sync.error_code.clone(),
        queued_since: sync.queued_since.clone(),
        waiting_since: sync.waiting_since,
        long_at: sync.long_at,
        retry_at: sync.retry_at,
        wait_at: sync.wait_at,
        synced_items: sync.synced_items,
    }
}

pub fn read_slice<T: DeserializeOwned + Default>(store: &Store, key: &str) -> T {
    store
        .get(key)
        .and_then(|s| serde_json::from_value((*s.value).clone()).ok())
        .unwrap_or_default()
}

pub fn read_list(store: &Store, key: &ListKey) -> ListSnap {
    read_slice(store, &key.family_key())
}
