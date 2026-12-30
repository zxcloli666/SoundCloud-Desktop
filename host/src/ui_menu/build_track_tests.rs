use super::queue_items;

#[test]
fn similar_wave_requires_an_online_remote_track() {
    let local = sc_local::local_urn("1");
    let items = queue_items(&local, true, true);
    let ids: Vec<_> = items.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, ["play_next", "play_last", "remove_from_queue"]);
    let remote = "soundcloud:tracks:1";
    assert!(
        queue_items(remote, true, false)
            .iter()
            .any(|item| item.id == "similar_wave")
    );
    assert!(
        !queue_items(remote, false, false)
            .iter()
            .any(|item| item.id == "similar_wave")
    );
}
