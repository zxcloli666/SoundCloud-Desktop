use super::{
    CaptureOutcome, CapturePurpose, MinimizeDecision, MinimizeMachine, MinimizePhase,
    RestoreDecision, UnloadDecision, WaitReason,
};

#[test]
fn occlusion_under_delay_cancels_without_snapshot_or_unload() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let seq = m.on_occluded(true).expect("expected occlusion timer seq");
    assert_eq!(
        m.phase(),
        MinimizePhase::Waiting {
            seq,
            reason: WaitReason::Occluded,
        }
    );
    assert!(m.on_occluded(true).is_none());
    assert!(m.needs_restore_on_visible());
    assert!(!m.is_snapshot_displayed());

    assert_eq!(m.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert_eq!(
        m.on_unload_timer(seq, true, false, true),
        UnloadDecision::Ignore
    );
}

#[test]
fn occlusion_after_delay_captures_unloads_and_restores_under_snapshot() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let seq = m.on_occluded(true).expect("expected occlusion timer seq");
    let UnloadDecision::CaptureThenUnload(cap_seq) = m.on_unload_timer(seq, true, false, true)
    else {
        panic!("expected CaptureThenUnload after 30s occlusion");
    };
    assert_eq!(
        m.phase(),
        MinimizePhase::Capturing {
            seq: cap_seq,
            purpose: CapturePurpose::BeforeUnload,
        }
    );
    assert!(m.needs_restore_on_visible());

    assert_eq!(
        m.on_capture_finished(cap_seq, true),
        CaptureOutcome::UnloadNow
    );
    assert_eq!(m.phase(), MinimizePhase::Unloaded);
    assert!(m.is_snapshot_displayed());

    assert!(matches!(
        m.on_restore(false),
        RestoreDecision::RecreateUnderSnapshot(_)
    ));
    assert_eq!(m.phase(), MinimizePhase::Restoring);
    assert!(m.on_webview_painted());
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
}

#[test]
fn occlusion_uncovered_during_capture_keeps_live_webview() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let seq = m.on_occluded(true).unwrap();
    let UnloadDecision::CaptureThenUnload(cap_seq) = m.on_unload_timer(seq, true, false, true)
    else {
        panic!("expected CaptureThenUnload");
    };
    assert_eq!(
        m.on_capture_finished(cap_seq, false),
        CaptureOutcome::CancelUnload
    );
    assert_eq!(m.phase(), MinimizePhase::Active);
    assert!(!m.is_snapshot_displayed());
}

#[test]
fn occlusion_during_restore_preserves_existing_snapshot_and_unloads_without_recapture() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let seq1 = m.on_occluded(true).unwrap();
    let UnloadDecision::CaptureThenUnload(cap_seq) = m.on_unload_timer(seq1, true, false, true)
    else {
        panic!("expected CaptureThenUnload");
    };
    assert_eq!(
        m.on_capture_finished(cap_seq, true),
        CaptureOutcome::UnloadNow
    );
    assert!(matches!(
        m.on_restore(false),
        RestoreDecision::RecreateUnderSnapshot(_)
    ));

    let seq2 = m
        .on_occluded(true)
        .expect("expected occlusion during restoring");
    assert!(m.is_snapshot_displayed());
    assert_eq!(
        m.on_unload_timer(seq2, true, false, true),
        UnloadDecision::UnloadNow
    );
    assert_eq!(m.phase(), MinimizePhase::Unloaded);
    assert!(m.is_snapshot_displayed());
}

#[test]
fn minimize_during_occlusion_wait_transitions_to_minimize_capture() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let occ_seq = m.on_occluded(true).unwrap();
    assert!(m.can_capture(true));
    let MinimizeDecision::CaptureThenMinimize(min_seq) = m.on_minimize_cmd(true) else {
        panic!("expected CaptureThenMinimize when minimized during occlusion wait");
    };
    assert_ne!(occ_seq, min_seq);
    assert_eq!(
        m.on_capture_finished(min_seq, true),
        CaptureOutcome::Accept {
            seq: min_seq,
            minimize_after: true,
        }
    );
    assert_eq!(
        m.on_unload_timer(occ_seq, true, true, false),
        UnloadDecision::Ignore
    );
    assert_eq!(
        m.on_unload_timer(min_seq, true, true, false),
        UnloadDecision::UnloadNow
    );
}

#[test]
fn stale_occlusion_timer_when_already_visible_requests_restore() {
    let mut m = MinimizeMachine::new();
    m.on_webview_painted();

    let seq = m.on_occluded(true).unwrap();
    assert_eq!(
        m.on_unload_timer(seq, true, false, false),
        UnloadDecision::RestoreVisible
    );
    assert_eq!(m.on_restore(true), RestoreDecision::CancelQuick);
    assert_eq!(m.phase(), MinimizePhase::Active);
}
