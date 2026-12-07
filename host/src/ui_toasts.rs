use std::time::Duration;

use sc_app::Store;
use sc_cache::BULK_FINISHED_EVENT;
use sc_import::{ImportNotice, ImportState};
use sc_library::NOTICE_EVENT as LIBRARY_NOTICE_EVENT;
use sc_link::{PHONE_DONE_EVENT, PhoneDone, PhonePhase};
use sc_local::{IMPORTED_EVENT as LOCAL_IMPORTED_EVENT, LocalImportOutcome, LocalImportResult};
use sc_player::{NOTICE_EVENT as PLAYER_NOTICE_EVENT, NoticeKind, PlayerNotice};
use sc_rooms::{NOTICE_EVENT as ROOMS_NOTICE_EVENT, RoomNotice, RoomNoticeKind};
use scd_settings::{PERF_NOTICE_EVENT, PerfNotice, PerfNoticeKind};
use scd_themes::NOTICE_EVENT as THEMES_NOTICE_EVENT;
use scd_themes::slices::{ThemeNotice, ThemeNoticeKind};
use serde_json::Value;

use crate::ui_shell::{ToastCounts, ToastTone};
use crate::ui_toasts_library::{bulk_toast, library_toast, pay_toast, snake_key};

pub struct ToastSpec {
    pub tone: ToastTone,
    pub key: String,
    pub text: Option<String>,
    pub badge: Option<String>,
    pub counts: Option<ToastCounts>,
    pub action_route: Option<String>,
    pub action_key: Option<String>,
    pub action_label: Option<String>,
    pub undo_comment: Option<String>,
    pub import_link: Option<String>,
    pub ttl: Option<Duration>,
}

impl ToastSpec {
    pub(crate) fn simple(tone: ToastTone, key: String, text: Option<String>) -> Self {
        Self {
            tone,
            key,
            text,
            badge: None,
            counts: None,
            action_route: None,
            action_key: None,
            action_label: None,
            undo_comment: None,
            import_link: None,
            ttl: None,
        }
    }
}

pub fn toast_from_event(store: &Store, name: &str, payload: &Value) -> Option<ToastSpec> {
    match name {
        PLAYER_NOTICE_EVENT => player_toast(serde_json::from_value(payload.clone()).ok()?),
        THEMES_NOTICE_EVENT => theme_toast(serde_json::from_value(payload.clone()).ok()?),
        ROOMS_NOTICE_EVENT => room_toast(serde_json::from_value(payload.clone()).ok()?),
        LOCAL_IMPORTED_EVENT => local_toast(serde_json::from_value(payload.clone()).ok()?),
        PERF_NOTICE_EVENT => perf_toast(serde_json::from_value(payload.clone()).ok()?),
        LIBRARY_NOTICE_EVENT => library_toast(serde_json::from_value(payload.clone()).ok()?),
        PHONE_DONE_EVENT => phone_toast(serde_json::from_value(payload.clone()).ok()?),
        BULK_FINISHED_EVENT => bulk_toast(serde_json::from_value(payload.clone()).ok()?),
        "import.notice" => import_toast(store, serde_json::from_value(payload.clone()).ok()?),
        "pay.notice" => pay_toast(serde_json::from_value(payload.clone()).ok()?),
        _ => None,
    }
}

fn player_toast(notice: PlayerNotice) -> Option<ToastSpec> {
    let kind_key = match notice.kind {
        NoticeKind::LoadError => "loadError",
        NoticeKind::NoStream => "noStream",
        NoticeKind::FileDamaged => "fileDamaged",
        NoticeKind::SkippedStuck => "skippedStuck",
        NoticeKind::SkipHalted => "skipHalted",
        NoticeKind::SlowLoad => "slowLoad",
        NoticeKind::ServersDown => "serversDown",
        NoticeKind::LocalMissing => "localMissing",
    };
    let tone = if notice.kind == NoticeKind::SlowLoad {
        ToastTone::Warn
    } else {
        ToastTone::Bad
    };
    Some(ToastSpec::simple(
        tone,
        format!("notice.player.{kind_key}"),
        notice.detail.or(Some(notice.title)),
    ))
}

fn theme_toast(notice: ThemeNotice) -> Option<ToastSpec> {
    let tone = match notice.kind {
        ThemeNoticeKind::Updated => ToastTone::Ok,
        ThemeNoticeKind::SafeModeOff
        | ThemeNoticeKind::SafeModeOn
        | ThemeNoticeKind::SafeModeRelaunch => ToastTone::Info,
        _ => ToastTone::Warn,
    };
    let text = (!notice.message.is_empty()).then_some(notice.message);
    Some(ToastSpec::simple(tone, notice.i18n_key, text))
}

fn room_toast(notice: RoomNotice) -> Option<ToastSpec> {
    if notice.text.is_empty() {
        return None;
    }
    let full = match notice.detail.filter(|s| !s.is_empty()) {
        Some(hint) => format!("{} - {hint}", notice.text),
        None => notice.text,
    };
    let tone = if matches!(notice.kind, RoomNoticeKind::Error { .. }) {
        ToastTone::Bad
    } else {
        ToastTone::Info
    };
    Some(ToastSpec::simple(
        tone,
        "notice.rooms".to_owned(),
        Some(full),
    ))
}

fn local_toast(result: LocalImportResult) -> Option<ToastSpec> {
    if result.message.is_empty() {
        return None;
    }
    let tone = match result.outcome {
        LocalImportOutcome::Added => ToastTone::Ok,
        LocalImportOutcome::Failed => ToastTone::Bad,
        LocalImportOutcome::NothingNew => ToastTone::Info,
    };
    let mut spec = ToastSpec::simple(tone, "notice.local".to_owned(), Some(result.message));
    spec.action_route = Some("/offline".to_owned());
    spec.action_key = Some("open".to_owned());
    Some(spec)
}

fn perf_toast(notice: PerfNotice) -> Option<ToastSpec> {
    let kind_key = match notice.kind {
        PerfNoticeKind::SoftwareRenderingAutoLight => "softwareRenderingAutoLight",
        PerfNoticeKind::PerfAutoLight => "perfAutoLight",
    };
    let mut spec = ToastSpec::simple(ToastTone::Info, format!("notice.perf.{kind_key}"), None);
    spec.action_route = Some("/settings".to_owned());
    spec.action_key = Some("settings".to_owned());
    Some(spec)
}

fn phone_toast(done: PhoneDone) -> Option<ToastSpec> {
    if done.dialog_open {
        return None;
    }
    match done.phase {
        PhonePhase::Completed => Some(ToastSpec::simple(
            ToastTone::Ok,
            "link.phone_completed".to_owned(),
            None,
        )),
        other => {
            let mut spec = ToastSpec::simple(
                ToastTone::Bad,
                format!("link.phone_{}", snake_key(other)),
                None,
            );
            spec.action_key = Some("phone_link".to_owned());
            Some(spec)
        }
    }
}

fn import_toast(store: &Store, notice: ImportNotice) -> Option<ToastSpec> {
    match notice {
        ImportNotice::Saved {
            count,
            playlist_urn,
            ..
        } => {
            let open = store
                .get(sc_import::STATE_KEY)
                .and_then(|s| serde_json::from_value::<ImportState>((*s.value).clone()).ok())
                .is_some_and(|st| st.dialog_open);
            if open {
                return None;
            }
            let mut spec = ToastSpec::simple(
                ToastTone::Ok,
                "import.saved".to_owned(),
                Some(count.to_string()),
            );
            if let Some(urn) = playlist_urn.filter(|urn| !urn.is_empty()) {
                spec.action_route =
                    Some(format!("/playlist/{}", crate::ui_search::encode_uri(&urn)));
                spec.action_key = Some("open_playlist".to_owned());
            }
            Some(spec)
        }
        ImportNotice::SyncAdded { title, count, .. } => Some(ToastSpec::simple(
            ToastTone::Ok,
            "import.sync_added".to_owned(),
            Some(format!("{title} (+{count})")),
        )),
        ImportNotice::ListFileError { .. } => Some(ToastSpec::simple(
            ToastTone::Bad,
            "import.bad_file".to_owned(),
            None,
        )),
    }
}
