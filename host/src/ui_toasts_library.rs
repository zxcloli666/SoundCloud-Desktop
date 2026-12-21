use std::time::Duration;

use sc_app::Store;
use sc_cache::{BulkPhase, BulkProgress, ExportFormat};
use sc_i18n::{Lang, plural_suffix, text, text_with};
use sc_library::{ExportStatus, LibraryNotice};
use sc_notify::{cut_body, one_line};
use sc_pay::PayNotice;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ui_shell::{ToastCounts, ToastTone};
use crate::ui_toasts::ToastSpec;

const EXPORT_TOAST_TTL: Duration = Duration::from_secs(12);
const ACTION_TOAST_TTL: Duration = Duration::from_secs(8);

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
struct ReleaseAnnouncementPayload {
    count: usize,
    #[serde(default)]
    artists: Vec<String>,
    #[serde(default)]
    more: bool,
}

pub(crate) fn library_toast(notice: LibraryNotice) -> Option<ToastSpec> {
    match notice {
        LibraryNotice::UploadCancelled => Some(ToastSpec::simple(
            ToastTone::Info,
            "upload.cancelled".to_owned(),
            None,
        )),
        LibraryNotice::SuperlikeLimit { .. } => None,
        LibraryNotice::LinkNeeded { .. } => Some(ToastSpec::simple(
            ToastTone::Info,
            "notice.library.linkNeeded".to_owned(),
            None,
        )),
        LibraryNotice::OrderFailed { .. } => Some(ToastSpec::simple(
            ToastTone::Warn,
            "notice.library.orderFailed".to_owned(),
            None,
        )),
        LibraryNotice::SyncRetryFailed => Some(ToastSpec::simple(
            ToastTone::Warn,
            "notice.library.syncRetryFailed".to_owned(),
            None,
        )),
        LibraryNotice::PlaylistRenamed { .. } => Some(ToastSpec::simple(
            ToastTone::Info,
            "notice.library.playlistRenamed".to_owned(),
            None,
        )),
        LibraryNotice::PlaylistDeleted { .. } => Some(ToastSpec::simple(
            ToastTone::Info,
            "notice.library.playlistDeleted".to_owned(),
            None,
        )),
        LibraryNotice::PlaylistArranged {
            urn,
            message,
            undo_label,
        } => Some(playlist_undo_toast(
            "notice.library.playlistArranged",
            urn,
            message,
            undo_label,
        )),
        LibraryNotice::PlaylistDupesRemoved {
            urn,
            message,
            undo_label,
        } => Some(playlist_undo_toast(
            "notice.library.playlistDupesRemoved",
            urn,
            message,
            undo_label,
        )),
        LibraryNotice::CommentDeleted {
            comment,
            message,
            undo_label,
            duration_ms,
            ..
        } => {
            let mut spec = ToastSpec::simple(
                ToastTone::Info,
                "notice.library.commentDeleted".to_owned(),
                Some(message),
            );
            spec.undo_comment = Some(comment);
            spec.action_label = Some(undo_label);
            spec.ttl = Some(Duration::from_millis(u64::from(duration_ms)));
            Some(spec)
        }
        LibraryNotice::ReleasesReady { body, open_label } => {
            Some(releases_ready_toast(body, open_label))
        }
        LibraryNotice::ExportFinished {
            title,
            format,
            status,
            total,
            done,
            failed,
            skipped,
            has_file,
            ..
        } => export_toast(
            title, format, status, total, done, failed, skipped, has_file,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn export_toast(
    title: String,
    format: ExportFormat,
    status: ExportStatus,
    total: usize,
    done: usize,
    failed: usize,
    skipped: usize,
    has_file: bool,
) -> Option<ToastSpec> {
    let (tone, key) = match status {
        ExportStatus::Failed => (ToastTone::Bad, "library.export_failed"),
        ExportStatus::Cancelled => (ToastTone::Info, "library.export_cancelled"),
        ExportStatus::Done if failed > 0 => (ToastTone::Warn, "library.export_done_failed"),
        ExportStatus::Done => (ToastTone::Ok, "library.export_done"),
        ExportStatus::Preparing | ExportStatus::Running => return None,
    };
    let ok = done.saturating_sub(failed);
    let mut spec = ToastSpec::simple(tone, key.to_owned(), (!title.is_empty()).then_some(title));
    spec.badge = Some(format.extension().to_uppercase());
    spec.counts = Some(ToastCounts {
        ok,
        total,
        failed,
        skipped,
    });
    if has_file {
        spec.action_key = Some("export_reveal".to_owned());
    }
    spec.ttl = Some(EXPORT_TOAST_TTL);
    Some(spec)
}

pub(crate) fn bulk_toast(progress: BulkProgress) -> Option<ToastSpec> {
    let ok = progress.done.saturating_sub(progress.failed) as usize;
    let total = progress.total as usize;
    let failed = progress.failed as usize;
    let skipped = progress.skipped as usize;
    let (tone, key) = match progress.phase {
        BulkPhase::Cancelled => (ToastTone::Info, "cache.bulk_cancelled"),
        BulkPhase::Done if failed > 0 => (ToastTone::Warn, "cache.bulk_done_failed"),
        BulkPhase::Done => (ToastTone::Ok, "cache.bulk_done"),
        BulkPhase::Start | BulkPhase::Progress => return None,
    };
    let mut spec = ToastSpec::simple(tone, key.to_owned(), None);
    spec.counts = Some(ToastCounts {
        ok,
        total,
        failed,
        skipped,
    });
    Some(spec)
}

pub(crate) fn pay_toast(notice: PayNotice) -> Option<ToastSpec> {
    let (tone, key) = match notice {
        PayNotice::BindRemovedCard => (ToastTone::Ok, "pay.notice.bind_removed_card".to_owned()),
        PayNotice::BindRemovedSbp => (ToastTone::Ok, "pay.notice.bind_removed_sbp".to_owned()),
        PayNotice::BindRemoveFailed => (ToastTone::Bad, "pay.notice.bind_remove_failed".to_owned()),
        PayNotice::SubscriptionCanceled => {
            (ToastTone::Ok, "pay.notice.subscription_canceled".to_owned())
        }
        PayNotice::SubscriptionCancelFailed => (
            ToastTone::Bad,
            "pay.notice.subscription_cancel_failed".to_owned(),
        ),
        PayNotice::TrialCanceled => (ToastTone::Ok, "pay.notice.trial_canceled".to_owned()),
        PayNotice::TrialCancelFailed => {
            (ToastTone::Bad, "pay.notice.trial_cancel_failed".to_owned())
        }
        PayNotice::SeatRemoved => (ToastTone::Ok, "pay.notice.seat_removed".to_owned()),
        PayNotice::InviteRegenerated => (ToastTone::Ok, "pay.notice.invite_regenerated".to_owned()),
        PayNotice::LeftShared => (ToastTone::Ok, "pay.notice.left_shared".to_owned()),
        PayNotice::SharedFailed { error } => (
            ToastTone::Bad,
            format!("pay.notice.shared_failed.{}", snake_key(error)),
        ),
        PayNotice::CheckoutFailed { error } => (
            ToastTone::Bad,
            format!("pay.notice.checkout_failed.{}", snake_key(error)),
        ),
    };
    Some(ToastSpec::simple(tone, key, None))
}

pub(crate) fn releases_event_toast(store: &Store, payload: &Value) -> Option<ToastSpec> {
    if !window_focused(store) {
        return None;
    }
    let summary: ReleaseAnnouncementPayload = serde_json::from_value(payload.clone()).ok()?;
    if summary.count == 0 {
        return None;
    }
    let lang = current_language(store);
    let mut names = summary.artists.join(", ");
    if summary.more {
        names.push_str("...");
    }
    let count = summary.count.to_string();
    let key = format!(
        "library.releases_notify_body_{}",
        plural_suffix(lang, summary.count as u64)
    );
    let raw_body = text_with(lang, &key, &[("count", &count), ("artists", &names)]);
    let body = cut_body(&one_line(&raw_body));
    let open_label = text(lang, "library.releases_open");
    Some(releases_ready_toast(body, open_label))
}

fn playlist_undo_toast(key: &str, urn: String, message: String, undo_label: String) -> ToastSpec {
    let mut spec = ToastSpec::simple(ToastTone::Ok, key.to_owned(), Some(message));
    spec.dedup_key = Some(format!("playlist-undo:{urn}"));
    spec.undo_playlist = Some(urn);
    spec.action_label = Some(undo_label);
    spec.ttl = Some(ACTION_TOAST_TTL);
    spec
}

fn releases_ready_toast(body: String, open_label: String) -> ToastSpec {
    let mut spec = ToastSpec::simple(
        ToastTone::Info,
        "notice.library.releasesReady".to_owned(),
        Some(body),
    );
    spec.action_route = Some("/library".to_owned());
    spec.action_key = Some("releases_open".to_owned());
    spec.action_label = Some(open_label);
    spec.dedup_key = Some("library-releases".to_owned());
    spec.ttl = Some(ACTION_TOAST_TTL);
    spec
}

fn window_focused(store: &Store) -> bool {
    store
        .get("window.state")
        .and_then(|s| s.value.get("focused").and_then(Value::as_bool))
        .unwrap_or(true)
}

fn current_language(store: &Store) -> Lang {
    store
        .get(sc_settings::SLICE_KEY)
        .and_then(|s| {
            s.value
                .get("language")
                .and_then(Value::as_str)
                .map(Lang::parse)
        })
        .unwrap_or(Lang::En)
}

pub(crate) fn snake_key(value: impl Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "generic".to_owned())
}
