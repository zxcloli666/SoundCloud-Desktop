use sc_library::ClusterId;

use super::wave_track_urns;
use crate::ui_home::layout::{ClusterSnap, ListSnap};

#[test]
fn empty_wave_cluster_does_not_borrow_another_station() {
    let list = ListSnap::default();
    let clusters = vec![ClusterSnap {
        id: ClusterId::SameVibe,
        tracks: vec!["soundcloud:tracks:201".into()],
        neighbors: Vec::new(),
    }];
    assert!(wave_track_urns(&list, &clusters).is_empty());
}
