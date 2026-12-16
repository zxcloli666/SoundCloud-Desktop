use super::snapshot::owned_epoch_bumped;

#[test]
fn owned_epoch_only_triggers_on_positive_increase() {
    assert!(!owned_epoch_bumped(None, None));
    assert!(!owned_epoch_bumped(None, Some(0)));
    assert!(owned_epoch_bumped(None, Some(1)));
    assert!(!owned_epoch_bumped(Some(0), Some(0)));
    assert!(owned_epoch_bumped(Some(0), Some(1)));
    assert!(owned_epoch_bumped(Some(2), Some(3)));
    assert!(!owned_epoch_bumped(Some(3), Some(3)));
    assert!(!owned_epoch_bumped(Some(3), Some(0)));
    assert!(!owned_epoch_bumped(Some(3), None));
}
