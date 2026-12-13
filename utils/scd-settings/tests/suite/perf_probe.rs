use crate::common;

use sc_app::Change;
use scd_settings::{
    PERF_NOTICE_EVENT, PROBE_DELAY_MS, PROBE_DURATION_MS, PerfMode, PerfNotice, PerfNoticeKind,
    PerfProbeInput, PerfProbeOutcome, PerfProbePlan, RESAMPLE_DELAY_MS, is_software_renderer,
};
use serde_json::json;

fn next_perf_notice(bus: &mut tokio::sync::broadcast::Receiver<Change>) -> Option<PerfNotice> {
    while let Ok(change) = bus.try_recv() {
        if let Change::Event(event) = change
            && &*event.name == PERF_NOTICE_EVENT
        {
            return serde_json::from_value(event.payload.as_ref().clone()).ok();
        }
    }
    None
}

#[tokio::test]
async fn software_rendering_auto_light_switches_once_and_respects_user_choice() {
    let (_dir, app, handle) = common::test_app();
    let mut bus = app.store().bus().subscribe();

    assert!(handle.lighten_for_software_rendering());
    let state = handle.get();
    assert_eq!(state.perf_mode, PerfMode::Light);
    assert!(!state.perf_mode_user_set);
    assert_eq!(
        next_perf_notice(&mut bus),
        Some(PerfNotice {
            kind: PerfNoticeKind::SoftwareRenderingAutoLight,
        })
    );

    assert!(!handle.lighten_for_software_rendering());
    assert_eq!(next_perf_notice(&mut bus), None);

    app.dispatch(
        "settings.desktop_set_perf_mode",
        json!({ "mode": "beauty" }),
    )
    .await
    .unwrap();
    let restored = handle.get();
    assert_eq!(restored.perf_mode, PerfMode::Beauty);
    assert!(restored.perf_mode_user_set);

    assert!(!handle.lighten_for_software_rendering());
    assert_eq!(handle.get().perf_mode, PerfMode::Beauty);
    assert_eq!(next_perf_notice(&mut bus), None);
}

#[tokio::test]
async fn perf_probe_detects_software_gpu_non_linux_and_ignores_llvmpipe_on_linux() {
    assert!(is_software_renderer(Some("Google SwiftShader")));
    assert!(is_software_renderer(Some("Microsoft Basic Render Driver")));
    assert!(is_software_renderer(Some(
        "llvmpipe (LLVM 17.0.6, 256 bits)"
    )));
    assert!(is_software_renderer(Some("softpipe")));
    assert!(!is_software_renderer(Some("Apple M3 Max")));
    assert!(!is_software_renderer(None));

    for (webgl, renderer) in [
        (true, Some("Google SwiftShader")),
        (true, Some("Microsoft Basic Render Driver")),
        (true, Some("llvmpipe")),
        (false, None),
    ] {
        let (_dir, app, handle) = common::test_app();
        let mut bus = app.store().bus().subscribe();
        let outcome = handle.apply_perf_probe(
            &PerfProbeInput {
                webgl_available: webgl,
                renderer: renderer.map(str::to_owned),
                median_frame_ms: 16.0,
                resample_frame_ms: None,
                focused_visible: true,
            },
            false,
        );
        assert_eq!(outcome, PerfProbeOutcome::SwitchedToLight);
        let state = handle.get();
        assert_eq!(state.perf_mode, PerfMode::Light);
        assert!(state.perf_probed);
        assert!(!state.perf_mode_user_set);
        assert_eq!(
            next_perf_notice(&mut bus),
            Some(PerfNotice {
                kind: PerfNoticeKind::PerfAutoLight,
            })
        );
    }

    let (_dir, app, handle) = common::test_app();
    let mut bus = app.store().bus().subscribe();
    let linux_outcome = handle.apply_perf_probe(
        &PerfProbeInput {
            webgl_available: true,
            renderer: Some("llvmpipe".to_owned()),
            median_frame_ms: 16.0,
            resample_frame_ms: None,
            focused_visible: true,
        },
        true,
    );
    assert_eq!(linux_outcome, PerfProbeOutcome::Passed);
    assert_eq!(handle.get().perf_mode, PerfMode::Beauty);
    assert!(handle.get().perf_probed);
    assert_eq!(next_perf_notice(&mut bus), None);
}

#[tokio::test]
async fn perf_probe_slow_frames_resample_unfocused_undo_and_disk_persistence() {
    let dir = tempfile::tempdir().unwrap();
    let (app, handle) = common::app_in(dir.path());
    let mut bus = app.store().bus().subscribe();

    let unfocused = handle.apply_perf_probe(
        &PerfProbeInput {
            webgl_available: true,
            renderer: Some("Apple M3".to_owned()),
            median_frame_ms: 16.0,
            resample_frame_ms: None,
            focused_visible: false,
        },
        false,
    );
    assert_eq!(unfocused, PerfProbeOutcome::Passed);
    assert!(!handle.get().perf_probed);

    let transient = handle.apply_perf_probe(
        &PerfProbeInput {
            webgl_available: true,
            renderer: Some("Apple M3".to_owned()),
            median_frame_ms: 55.0,
            resample_frame_ms: Some(16.0),
            focused_visible: true,
        },
        false,
    );
    assert_eq!(transient, PerfProbeOutcome::Passed);
    assert!(handle.get().perf_probed);
    assert_eq!(handle.get().perf_mode, PerfMode::Beauty);
    assert_eq!(next_perf_notice(&mut bus), None);

    let (_dir2, app2, handle2) = common::test_app();
    let mut bus2 = app2.store().bus().subscribe();
    let sustained: PerfProbeOutcome = serde_json::from_value(
        app2.dispatch(
            "settings.desktop_report_perf_probe",
            json!({
                "webglAvailable": true,
                "renderer": "Apple M3",
                "medianFrameMs": 55.0,
                "resampleFrameMs": 48.0,
                "focusedVisible": true,
            }),
        )
        .await
        .unwrap(),
    )
    .unwrap();
    assert_eq!(sustained, PerfProbeOutcome::SwitchedToLight);
    assert_eq!(handle2.get().perf_mode, PerfMode::Light);
    assert!(handle2.get().perf_probed);
    assert_eq!(
        next_perf_notice(&mut bus2),
        Some(PerfNotice {
            kind: PerfNoticeKind::PerfAutoLight,
        })
    );

    app2.dispatch(
        "settings.desktop_set_perf_mode",
        json!({ "mode": "beauty" }),
    )
    .await
    .unwrap();
    assert!(handle2.get().perf_mode_user_set);
    let ignored: PerfProbeOutcome = serde_json::from_value(
        app2.dispatch(
            "settings.desktop_report_perf_probe",
            json!({
                "webglAvailable": false,
                "renderer": null,
                "medianFrameMs": 90.0,
                "resampleFrameMs": 90.0,
                "focusedVisible": true,
            }),
        )
        .await
        .unwrap(),
    )
    .unwrap();
    assert_eq!(ignored, PerfProbeOutcome::Ignored);

    let persist_dir = tempfile::tempdir().unwrap();
    {
        let (_app3, handle3) = common::app_in(persist_dir.path());
        let outcome = handle3.apply_perf_probe(
            &PerfProbeInput {
                webgl_available: true,
                renderer: Some("Intel UHD".to_owned()),
                median_frame_ms: 55.0,
                resample_frame_ms: Some(48.0),
                focused_visible: true,
            },
            false,
        );
        assert_eq!(outcome, PerfProbeOutcome::SwitchedToLight);
        handle3.flush().await.unwrap();
    }
    let (_app4, reloaded) = common::app_in(persist_dir.path());
    let saved = reloaded.get();
    assert_eq!(saved.perf_mode, PerfMode::Light);
    assert!(saved.perf_probed);
    assert!(!saved.perf_mode_user_set);

    let _ = app;
}

#[tokio::test]
async fn perf_probe_plan_and_resample_handshake() {
    let (_dir, app, handle) = common::test_app();

    let plan: PerfProbePlan = serde_json::from_value(
        app.dispatch("settings.desktop_perf_probe_plan", json!(null))
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        plan,
        PerfProbePlan::Sample {
            delay_ms: PROBE_DELAY_MS,
            duration_ms: PROBE_DURATION_MS,
        }
    );

    let first: PerfProbeOutcome = serde_json::from_value(
        app.dispatch(
            "settings.desktop_report_perf_probe",
            json!({
                "webglAvailable": true,
                "renderer": "Apple M3",
                "medianFrameMs": 55.0,
                "resampleFrameMs": null,
                "focusedVisible": true,
            }),
        )
        .await
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        first,
        PerfProbeOutcome::Resample {
            delay_ms: RESAMPLE_DELAY_MS,
            duration_ms: PROBE_DURATION_MS,
        }
    );
    assert!(!handle.get().perf_probed);

    let second: PerfProbeOutcome = serde_json::from_value(
        app.dispatch(
            "settings.desktop_report_perf_probe",
            json!({
                "webglAvailable": true,
                "renderer": "Apple M3",
                "medianFrameMs": 55.0,
                "resampleFrameMs": 46.0,
                "focusedVisible": true,
            }),
        )
        .await
        .unwrap(),
    )
    .unwrap();
    assert_eq!(second, PerfProbeOutcome::SwitchedToLight);
    assert!(handle.get().perf_probed);

    let after: PerfProbePlan = serde_json::from_value(
        app.dispatch("settings.desktop_perf_probe_plan", json!(null))
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(after, PerfProbePlan::None);
}
