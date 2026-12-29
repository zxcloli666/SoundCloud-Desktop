use std::time::Duration;

use super::{
    CaptureOutcome, CapturePurpose, MINIMIZE_UNLOAD_DELAY, MinimizeDecision, MinimizeMachine,
    MinimizePhase, RestoreDecision, UnloadDecision, WaitReason,
};
use crate::snapshot::fit_rect;

#[test]
fn retained_window_restores_without_capture_or_unload() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    m.retain_minimized();
    assert!(m.is_minimized_phase());
    assert!(m.needs_restore_on_visible());
    assert!(!m.can_capture(true));
    assert_eq!(
        m.on_unload_timer(0, true, true, false),
        UnloadDecision::Ignore
    );
    assert_eq!(m.on_restore(true), RestoreDecision::CancelQuick);
    assert!(m.can_capture(true));
}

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
            purpose: CapturePurpose::BeforeMinimize,
        }
    );
    assert_eq!(
        m.on_capture_finished(seq, true),
        CaptureOutcome::Accept {
            seq,
            minimize_after: true,
        }
    );
    assert_eq!(
        m.phase(),
        MinimizePhase::Waiting {
            seq,
            reason: WaitReason::Minimized,
        }
    );
    assert_eq!(m.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert_eq!(
        m.on_unload_timer(seq, true, true, false),
        UnloadDecision::Ignore
    );
}

#[test]
fn unload_after_delay_then_restore_swaps_on_first_paint() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    assert_eq!(
        m.on_capture_finished(seq, true),
        CaptureOutcome::Accept {
            seq,
            minimize_after: true,
        }
    );
    assert_eq!(
        m.on_unload_timer(seq, true, true, false),
        UnloadDecision::UnloadNow
    );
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
        deferred.on_capture_finished(seq1, true),
        CaptureOutcome::Accept {
            seq: seq1,
            minimize_after: true,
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
        MinimizePhase::Waiting {
            seq: seq2,
            reason: WaitReason::Minimized,
        }
    );
    assert_eq!(
        immediate.on_capture_finished(seq2, true),
        CaptureOutcome::StoreLate
    );
    assert_eq!(
        immediate.on_capture_finished(seq2 + 1, true),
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
    m.on_capture_finished(seq1, true);
    assert_eq!(
        m.on_unload_timer(seq1, true, true, false),
        UnloadDecision::UnloadNow
    );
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
    assert_eq!(
        m.on_unload_timer(seq2, true, true, false),
        UnloadDecision::Ignore
    );
}

#[test]
fn hide_to_tray_cancels_minimize_timer_and_clears_snapshot_state() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    m.on_capture_finished(seq, true);
    m.on_hide_to_tray();
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
    assert_eq!(
        m.on_unload_timer(seq, true, true, false),
        UnloadDecision::Ignore
    );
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
    assert_eq!(m.on_capture_finished(seq, true), CaptureOutcome::Discard);
}

#[test]
fn unload_timer_refuses_when_window_not_visible_or_not_minimized() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize");
    };
    m.on_capture_finished(seq, true);
    assert_eq!(
        m.on_unload_timer(seq, false, true, false),
        UnloadDecision::Ignore
    );
    assert_eq!(
        m.on_unload_timer(seq, true, false, false),
        UnloadDecision::Ignore
    );
    assert_eq!(
        m.phase(),
        MinimizePhase::Waiting {
            seq,
            reason: WaitReason::Minimized,
        }
    );
}

#[test]
fn second_minimize_after_quick_restore_rearms_and_unloads() {
    let mut cmd = MinimizeMachine::new();
    cmd.on_webview_painted();
    let MinimizeDecision::CaptureThenMinimize(seq1) = cmd.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize on first minimize");
    };
    assert_eq!(
        cmd.on_capture_finished(seq1, true),
        CaptureOutcome::Accept {
            seq: seq1,
            minimize_after: true,
        }
    );
    assert_eq!(cmd.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(cmd.phase(), MinimizePhase::Active);
    assert_eq!(
        cmd.on_unload_timer(seq1, true, true, false),
        UnloadDecision::Ignore
    );

    let MinimizeDecision::CaptureThenMinimize(seq2) = cmd.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize on second minimize");
    };
    assert_ne!(seq1, seq2);
    assert_eq!(
        cmd.on_capture_finished(seq2, true),
        CaptureOutcome::Accept {
            seq: seq2,
            minimize_after: true,
        }
    );
    assert_eq!(
        cmd.on_unload_timer(seq2, true, true, false),
        UnloadDecision::UnloadNow
    );
    assert_eq!(cmd.phase(), MinimizePhase::Unloaded);
    assert!(cmd.is_snapshot_displayed());

    let mut os_path = MinimizeMachine::new();
    os_path.on_webview_painted();
    let MinimizeDecision::CaptureAndArmUnload(os_seq1) = os_path.on_os_will_minimize(true, false)
    else {
        panic!("expected CaptureAndArmUnload on first OS minimize");
    };
    assert_eq!(
        os_path.on_capture_finished(os_seq1, true),
        CaptureOutcome::StoreLate
    );
    assert_eq!(os_path.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(os_path.phase(), MinimizePhase::Active);
    assert_eq!(
        os_path.on_unload_timer(os_seq1, true, true, false),
        UnloadDecision::Ignore
    );

    let MinimizeDecision::CaptureAndArmUnload(os_seq2) = os_path.on_os_will_minimize(true, false)
    else {
        panic!("expected CaptureAndArmUnload on second OS minimize");
    };
    assert_ne!(os_seq1, os_seq2);
    assert_eq!(
        os_path.on_capture_finished(os_seq2, true),
        CaptureOutcome::StoreLate
    );
    assert_eq!(
        os_path.on_unload_timer(os_seq2, true, true, false),
        UnloadDecision::UnloadNow
    );
    assert_eq!(os_path.phase(), MinimizePhase::Unloaded);
    assert!(os_path.is_snapshot_displayed());
}

#[test]
fn fit_rect_preserves_aspect_ratio_and_centers() {
    assert_eq!(fit_rect(2400, 1600, 2400, 1600), (0, 0, 2400, 1600));
    assert_eq!(fit_rect(1200, 800, 1600, 800), (200, 0, 1200, 800));
    assert_eq!(fit_rect(1200, 800, 1200, 1000), (0, 100, 1200, 800));
    assert_eq!(fit_rect(1200, 800, 600, 400), (0, 0, 600, 400));
    assert_eq!(fit_rect(0, 800, 600, 400), (0, 0, 0, 0));
}
