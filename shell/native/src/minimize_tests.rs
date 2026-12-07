use std::time::Duration;

use super::{
    CaptureOutcome, MINIMIZE_UNLOAD_DELAY, MinimizeDecision, MinimizeMachine, MinimizePhase,
    RestoreDecision,
};
use crate::snapshot::fit_rect;

#[test]
fn delay_constant_is_thirty_seconds() {
    assert_eq!(MINIMIZE_UNLOAD_DELAY, Duration::from_secs(30));
}

#[test]
fn quick_minimize_restore_cancels_timer_without_unloading() {
    let mut m = MinimizeMachine::new();
    assert!(!m.on_webview_painted());

    let seq = match m.on_minimize_cmd(true) {
        MinimizeDecision::CaptureThenMinimize(s) => s,
        other => panic!("expected CaptureThenMinimize, got {other:?}"),
    };
    assert_eq!(
        m.phase(),
        MinimizePhase::Capturing {
            seq,
            minimize_after: true
        }
    );
    assert_eq!(
        m.on_capture_finished(seq),
        CaptureOutcome::Accept {
            seq,
            minimize_after: true
        }
    );
    assert_eq!(m.phase(), MinimizePhase::MinimizedWaiting { seq });
    assert_eq!(m.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.on_unload_timer(seq, true, true));
}

#[test]
fn unload_after_delay_then_restore_swaps_on_first_paint() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    assert_eq!(
        m.on_capture_finished(seq),
        CaptureOutcome::Accept {
            seq,
            minimize_after: true
        }
    );
    assert!(m.on_unload_timer(seq, true, true));
    assert_eq!(m.phase(), MinimizePhase::Unloaded);
    assert!(m.is_snapshot_displayed());

    let restore_seq = match m.on_restore(false) {
        RestoreDecision::RecreateUnderSnapshot(s) => s,
        other => panic!("expected RecreateUnderSnapshot, got {other:?}"),
    };
    assert_eq!(m.phase(), MinimizePhase::Restoring);
    assert_eq!(m.on_restore(true), RestoreDecision::AlreadyRestoring);
    assert!(m.on_webview_painted());
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
    assert!(!m.on_swap_fallback(restore_seq));
}

#[test]
fn os_will_minimize_supports_both_deferred_and_immediate_paths() {
    let mut deferred = MinimizeMachine::new();
    deferred.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq1) = deferred.on_os_will_minimize(true, true)
    else {
        panic!("expected CaptureThenMinimize");
    };
    assert_eq!(
        deferred.on_capture_finished(seq1),
        CaptureOutcome::Accept {
            seq: seq1,
            minimize_after: true
        }
    );

    let mut immediate = MinimizeMachine::new();
    immediate.on_webview_painted();
    let MinimizeDecision::CaptureAndArmUnload(seq2) = immediate.on_os_will_minimize(true, false)
    else {
        panic!("expected CaptureAndArmUnload");
    };
    assert_eq!(
        immediate.phase(),
        MinimizePhase::MinimizedWaiting { seq: seq2 }
    );
    assert_eq!(
        immediate.on_capture_finished(seq2),
        CaptureOutcome::StoreLate
    );
    assert_eq!(
        immediate.on_capture_finished(seq2 + 1),
        CaptureOutcome::Discard
    );
}

#[test]
fn minimize_during_restore_preserves_existing_snapshot() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq1) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    m.on_capture_finished(seq1);
    assert!(m.on_unload_timer(seq1, true, true));
    assert!(matches!(
        m.on_restore(false),
        RestoreDecision::RecreateUnderSnapshot(_)
    ));

    let MinimizeDecision::MinimizeAndArmUnload(seq2) = m.on_minimize_cmd(true) else {
        panic!("expected MinimizeAndArmUnload without re-capturing unpainted webview");
    };
    assert!(m.is_snapshot_displayed());
    assert!(!m.on_webview_painted());
    assert_eq!(m.on_restore(true), RestoreDecision::SwapAlreadyPainted);
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
    assert!(!m.on_unload_timer(seq2, true, true));
}

#[test]
fn hide_to_tray_cancels_minimize_timer_and_clears_snapshot_state() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    m.on_capture_finished(seq);
    m.on_hide_to_tray();
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
    assert!(!m.on_unload_timer(seq, true, true));
    assert_eq!(m.on_restore(false), RestoreDecision::NormalShow);
}

#[test]
fn stale_capture_after_restore_is_discarded() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    assert_eq!(m.on_restore(true), RestoreDecision::CancelPending);
    assert_eq!(m.on_capture_finished(seq), CaptureOutcome::Discard);
}

#[test]
fn unload_timer_refuses_when_window_not_visible_or_not_minimized() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    m.on_capture_finished(seq);
    assert!(!m.on_unload_timer(seq, false, true));
    assert!(!m.on_unload_timer(seq, true, false));
    assert_eq!(m.phase(), MinimizePhase::MinimizedWaiting { seq });
}

#[test]
fn fit_rect_preserves_aspect_ratio_and_centers() {
    assert_eq!(fit_rect(2400, 1600, 2400, 1600), (0, 0, 2400, 1600));
    assert_eq!(fit_rect(1200, 800, 1600, 800), (200, 0, 1200, 800));
    assert_eq!(fit_rect(1200, 800, 1200, 1000), (0, 100, 1200, 800));
    assert_eq!(fit_rect(1200, 800, 600, 400), (0, 0, 600, 400));
    assert_eq!(fit_rect(0, 800, 600, 400), (0, 0, 0, 0));
}
