use std::time::Duration;

use sc_app::Store;
use sc_import::{ImportNotice, ImportState};
use sc_pay::PayNotice;
use serde::Serialize;
use serde_json::Value;

use crate::ui_shell::ToastTone;

pub struct ToastSpec {
    pub tone: ToastTone,
    pub key: String,
    pub text: Option<String>,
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
        "player.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            let detail = payload
                .get("detail")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let title = payload
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_owned);
            let tone = if kind == "slowLoad" {
                ToastTone::Warn
            } else {
                ToastTone::Bad
            };
            Some(ToastSpec::simple(
                tone,
                format!("notice.player.{kind}"),
                detail.or(title),
            ))
        }
        "themes.notice" => {
            let key = payload.get("i18nKey")?.as_str()?.to_owned();
            let text = payload
                .get("message")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let kind = payload.get("kind").and_then(Value::as_str).unwrap_or("");
            let tone = match kind {
                "updated" => ToastTone::Ok,
                "safeModeOff" | "safeModeOn" | "safeModeRelaunch" => ToastTone::Info,
                _ => ToastTone::Warn,
            };
            Some(ToastSpec::simple(tone, key, text))
        }
        "rooms.notice" => {
            let text = payload
                .get("text")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)?;
            let detail = payload
                .get("detail")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty());
            let full = match detail {
                Some(hint) => format!("{text} - {hint}"),
                None => text,
            };
            let is_err = payload
                .get("kind")
                .and_then(|k| k.get("kind"))
                .and_then(Value::as_str)
                == Some("error");
            let tone = if is_err {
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
        "local.imported" => {
            let text = payload
                .get("message")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)?;
            let outcome = payload.get("outcome").and_then(Value::as_str).unwrap_or("");
            let tone = match outcome {
                "added" => ToastTone::Ok,
                "failed" => ToastTone::Bad,
                _ => ToastTone::Info,
            };
            let mut spec = ToastSpec::simple(tone, "notice.local".to_owned(), Some(text));
            spec.action_route = Some("/offline".to_owned());
            spec.action_key = Some("open".to_owned());
            Some(spec)
        }
        "perf.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            let mut spec = ToastSpec::simple(ToastTone::Info, format!("notice.perf.{kind}"), None);
            spec.action_route = Some("/settings".to_owned());
            spec.action_key = Some("settings".to_owned());
            Some(spec)
        }
        "library.notice" => {
            let kind = payload.get("kind")?.as_str()?;
            if kind == "uploadCancelled" {
                return Some(ToastSpec::simple(
                    ToastTone::Info,
                    "upload.cancelled".to_owned(),
                    None,
                ));
            }
            let text = payload
                .get("message")
                .or_else(|| payload.get("body"))
                .and_then(Value::as_str)
                .map(str::to_owned);
            let tone = if kind.contains("Failed") || kind == "superlikeLimit" {
                ToastTone::Warn
            } else {
                ToastTone::Info
            };
            let mut spec = ToastSpec::simple(tone, format!("notice.library.{kind}"), text);
            if kind == "commentDeleted" {
                spec.undo_comment = payload
                    .get("comment")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                spec.action_label = payload
                    .get("undoLabel")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                spec.ttl = payload
                    .get("durationMs")
                    .and_then(Value::as_u64)
                    .map(Duration::from_millis);
            }
            Some(spec)
        }
        "link.phone_done" => {
            if payload.get("dialogOpen").and_then(Value::as_bool) == Some(true) {
                return None;
            }
            let phase = payload.get("phase")?.as_str()?;
            if phase == "completed" {
                return Some(ToastSpec::simple(
                    ToastTone::Ok,
                    "link.phone_completed".to_owned(),
                    None,
                ));
            }
            let mut spec = ToastSpec::simple(ToastTone::Bad, format!("link.phone_{phase}"), None);
            spec.action_key = Some("phone_link".to_owned());
            Some(spec)
        }
        "import.notice" => match serde_json::from_value::<ImportNotice>(payload.clone()).ok()? {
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
        },
        "pay.notice" => match serde_json::from_value::<PayNotice>(payload.clone()).ok()? {
            PayNotice::BindRemovedCard => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.bind_removed_card".to_owned(),
                None,
            )),
            PayNotice::BindRemovedSbp => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.bind_removed_sbp".to_owned(),
                None,
            )),
            PayNotice::BindRemoveFailed => Some(ToastSpec::simple(
                ToastTone::Bad,
                "pay.notice.bind_remove_failed".to_owned(),
                None,
            )),
            PayNotice::SubscriptionCanceled => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.subscription_canceled".to_owned(),
                None,
            )),
            PayNotice::SubscriptionCancelFailed => Some(ToastSpec::simple(
                ToastTone::Bad,
                "pay.notice.subscription_cancel_failed".to_owned(),
                None,
            )),
            PayNotice::TrialCanceled => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.trial_canceled".to_owned(),
                None,
            )),
            PayNotice::TrialCancelFailed => Some(ToastSpec::simple(
                ToastTone::Bad,
                "pay.notice.trial_cancel_failed".to_owned(),
                None,
            )),
            PayNotice::SeatRemoved => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.seat_removed".to_owned(),
                None,
            )),
            PayNotice::InviteRegenerated => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.invite_regenerated".to_owned(),
                None,
            )),
            PayNotice::LeftShared => Some(ToastSpec::simple(
                ToastTone::Ok,
                "pay.notice.left_shared".to_owned(),
                None,
            )),
            PayNotice::SharedFailed { error } => Some(ToastSpec::simple(
                ToastTone::Bad,
                format!("pay.notice.shared_failed.{}", snake_key(error)),
                None,
            )),
            PayNotice::CheckoutFailed { error } => Some(ToastSpec::simple(
                ToastTone::Bad,
                format!("pay.notice.checkout_failed.{}", snake_key(error)),
                None,
            )),
        },
        _ => None,
    }
}

fn snake_key(value: impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "generic".to_owned())
}
