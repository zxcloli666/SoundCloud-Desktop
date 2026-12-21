use crate::common;

use common::eventually;
use sc_cache::{BulkPhase, BulkProgress, ExportFormat};
use sc_library::{ExportStatus, LibraryNotice};
use sc_link::{PhoneDone, PhonePhase};
use sc_local::{LocalImportOutcome, LocalImportResult};
use sc_player::{NoticeKind, PlayerNotice};
use sc_rooms::{RoomError, RoomNotice, RoomNoticeKind};
use scd_host::{ToastCounts, ToastTone, UI_TOASTS_KEY, toast_from_event};
use scd_settings::{PerfNotice, PerfNoticeKind, ScaleNotice};
use scd_tray::CloseSaveFailedNotice;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn typed_toast_parsers_preserve_keys_tones_and_actions() {
    let fixture = common::start().await;
    let store = fixture.host.app().store();

    let perf = toast_from_event(
        store,
        scd_settings::PERF_NOTICE_EVENT,
        &serde_json::to_value(PerfNotice {
            kind: PerfNoticeKind::SoftwareRenderingAutoLight,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(perf.key, "notice.perf.softwareRenderingAutoLight");
    assert_eq!(perf.tone, ToastTone::Info);
    assert_eq!(perf.action_route.as_deref(), Some("/settings"));

    let perf_slow = toast_from_event(
        store,
        scd_settings::PERF_NOTICE_EVENT,
        &serde_json::to_value(PerfNotice {
            kind: PerfNoticeKind::PerfAutoLight,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(perf_slow.key, "notice.perf.perfAutoLight");

    let player = toast_from_event(
        store,
        sc_player::NOTICE_EVENT,
        &serde_json::to_value(PlayerNotice {
            kind: NoticeKind::SlowLoad,
            urn: "soundcloud:tracks:1".to_owned(),
            title: "Track".to_owned(),
            detail: Some("slow".to_owned()),
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(player.key, "notice.player.slowLoad");
    assert_eq!(player.tone, ToastTone::Warn);

    let room = toast_from_event(
        store,
        sc_rooms::NOTICE_EVENT,
        &serde_json::to_value(RoomNotice {
            kind: RoomNoticeKind::Error {
                error: RoomError::Full,
            },
            text: "Room full".to_owned(),
            detail: None,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(room.key, "notice.rooms");
    assert_eq!(room.tone, ToastTone::Bad);

    let local = toast_from_event(
        store,
        sc_local::IMPORTED_EVENT,
        &serde_json::to_value(LocalImportResult {
            seq: 1,
            outcome: LocalImportOutcome::Added,
            added_ids: vec!["1".to_owned()],
            added_urns: vec!["local:1".to_owned()],
            skipped: Vec::new(),
            skipped_total: 0,
            failed: Vec::new(),
            failed_total: 0,
            message: "Added 1 track".to_owned(),
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(local.key, "notice.local");
    assert_eq!(local.tone, ToastTone::Ok);

    let phone = toast_from_event(
        store,
        sc_link::PHONE_DONE_EVENT,
        &serde_json::to_value(PhoneDone {
            phase: PhonePhase::Expired,
            dialog_open: false,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(phone.key, "link.phone_expired");
    assert_eq!(phone.tone, ToastTone::Bad);

    let bulk = toast_from_event(
        store,
        sc_cache::BULK_FINISHED_EVENT,
        &serde_json::to_value(BulkProgress {
            phase: BulkPhase::Done,
            scope: "playlist:1".to_owned(),
            total: 5,
            done: 5,
            failed: 1,
            skipped: 0,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(bulk.key, "cache.bulk_done_failed");
    assert_eq!(bulk.tone, ToastTone::Warn);
    assert_eq!(
        bulk.counts,
        Some(ToastCounts {
            ok: 4,
            total: 5,
            failed: 1,
            skipped: 0,
        })
    );

    let export_partial = toast_from_event(
        store,
        sc_library::NOTICE_EVENT,
        &serde_json::to_value(LibraryNotice::ExportFinished {
            scope: "playlist:1".to_owned(),
            title: "Partial".to_owned(),
            format: ExportFormat::Mp3,
            status: ExportStatus::Done,
            total: 4,
            done: 4,
            failed: 1,
            skipped: 1,
            has_file: true,
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(export_partial.key, "library.export_done_failed");
    assert_eq!(export_partial.tone, ToastTone::Warn);
    assert_eq!(export_partial.badge.as_deref(), Some("MP3"));
    assert_eq!(export_partial.action_key.as_deref(), Some("export_reveal"));
    assert_eq!(
        export_partial.counts,
        Some(ToastCounts {
            ok: 3,
            total: 4,
            failed: 1,
            skipped: 1,
        })
    );

    let upload_cancelled = toast_from_event(
        store,
        sc_library::NOTICE_EVENT,
        &serde_json::to_value(LibraryNotice::UploadCancelled).unwrap(),
    )
    .unwrap();
    assert_eq!(upload_cancelled.key, "upload.cancelled");
    assert_eq!(upload_cancelled.tone, ToastTone::Info);

    let scale = toast_from_event(
        store,
        scd_settings::SCALE_NOTICE_EVENT,
        &serde_json::to_value(ScaleNotice { ui_scale: 120 }).unwrap(),
    )
    .unwrap();
    assert_eq!(scale.key, "ui.scale");
    assert_eq!(scale.tone, ToastTone::Info);
    assert_eq!(scale.text.as_deref(), Some("120"));
    assert_eq!(scale.dedup_key.as_deref(), Some("ui-scale"));
    assert!(scale.always_show);

    let close_save = toast_from_event(
        store,
        scd_tray::CLOSE_SAVE_FAILED_EVENT,
        &serde_json::to_value(CloseSaveFailedNotice {
            reason: "disk full".to_owned(),
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(close_save.key, "tray.close_save_failed");
    assert_eq!(close_save.tone, ToastTone::Bad);
    assert_eq!(close_save.text.as_deref(), Some("disk full"));

    let cookie = fixture.login().await;
    fixture
        .rpc(
            &cookie,
            "settings.desktop_report_perf_probe",
            json!({
                "webgl_available": true,
                "renderer": "Apple M1",
                "median_frame_ms": 60.0,
                "resample_frame_ms": 60.0,
                "focused_visible": true
            }),
        )
        .await;
    eventually("live perf.notice flows into ui.toasts", || {
        let store = fixture.host.app().store().clone();
        async move {
            store.get(UI_TOASTS_KEY).is_some_and(|v| {
                v.value.as_array().is_some_and(|arr| {
                    arr.iter().any(|t| {
                        t["key"] == "notice.perf.perfAutoLight" && t["action_route"] == "/settings"
                    })
                })
            })
        }
    })
    .await;
}
