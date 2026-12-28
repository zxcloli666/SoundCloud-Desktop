use sc_rooms::{
    OpenRoomItem, OpenRoomTrack, RoomOpenList, RoomPhase, RoomPlaybackStatus, RoomState,
};
use serde_json::json;

use super::activity::{build_presence_from_values, merge_live_items};
use super::types::HomeActivityItem;
use crate::ui_player::PlayerTrackView;

#[test]
fn build_presence_reads_nested_auth_and_player_cover_and_room_state() {
    let auth = json!({
        "logged_in": true,
        "validated": true,
        "user": {
            "id": 42,
            "urn": "soundcloud:users:42",
            "username": "astralqq",
            "avatar_url": "https://i1.sndcdn.com/avatars-abc-large.jpg"
        }
    });
    let track = serde_json::to_value(PlayerTrackView {
        urn: Some("soundcloud:tracks:99".to_owned()),
        title: "heaven".to_owned(),
        artist: "psychosis, weeklyn".to_owned(),
        cover_raw: Some("https://i1.sndcdn.com/artworks-xyz-large.jpg".to_owned()),
        ..PlayerTrackView::default()
    })
    .unwrap();
    let room = serde_json::to_value(RoomState {
        phase: RoomPhase::Live,
        public: true,
        host_id: Some("soundcloud:users:42".to_owned()),
        ..RoomState::default()
    })
    .unwrap();
    let settings = json!({ "share_listening_activity": true });

    let snap = build_presence_from_values(
        Some(&auth),
        Some(&track),
        Some(&room),
        Some(&settings),
        true,
        Some("soundcloud:tracks:99"),
    )
    .expect("presence snapshot");
    assert!(snap.logged_in);
    assert_eq!(snap.username, "astralqq");
    assert_eq!(
        snap.avatar_url.as_deref(),
        Some("https://i1.sndcdn.com/avatars-abc-large.jpg")
    );
    assert_eq!(snap.track_urn, "soundcloud:tracks:99");
    assert_eq!(snap.title, "heaven");
    assert_eq!(snap.artist, "psychosis, weeklyn");
    assert_eq!(
        snap.artwork_url.as_deref(),
        Some("https://i1.sndcdn.com/artworks-xyz-large.jpg")
    );
    assert_eq!(snap.room_host_id.as_deref(), Some("soundcloud:users:42"));
    assert!(snap.playing);
    assert!(snap.visible);
}

#[test]
fn build_presence_ignores_private_rooms_and_local_tracks() {
    let auth = json!({
        "logged_in": true,
        "user": {
            "id": 42,
            "urn": "soundcloud:users:42",
            "username": "astralqq",
            "avatar_url": null
        }
    });
    let track = serde_json::to_value(PlayerTrackView {
        urn: Some("local:track:1".to_owned()),
        is_local: true,
        title: "demo".to_owned(),
        artist: "local".to_owned(),
        ..PlayerTrackView::default()
    })
    .unwrap();
    let room = serde_json::to_value(RoomState {
        phase: RoomPhase::Live,
        public: false,
        host_id: Some("42".to_owned()),
        ..RoomState::default()
    })
    .unwrap();

    let snap = build_presence_from_values(
        Some(&auth),
        Some(&track),
        Some(&room),
        None,
        true,
        Some("local:track:1"),
    )
    .expect("presence snapshot");
    assert!(snap.logged_in);
    assert!(!snap.playing);
    assert!(snap.track_urn.is_empty());
    assert!(snap.room_host_id.is_none());
}

#[test]
fn build_presence_skips_when_playing_track_metadata_not_ready() {
    let auth = json!({
        "logged_in": true,
        "user": {
            "id": 42,
            "urn": "soundcloud:users:42",
            "username": "astralqq",
            "avatar_url": null
        }
    });
    let track = serde_json::to_value(PlayerTrackView {
        urn: Some("soundcloud:tracks:99".to_owned()),
        title: String::new(),
        ..PlayerTrackView::default()
    })
    .unwrap();
    let snap = build_presence_from_values(
        Some(&auth),
        Some(&track),
        None,
        None,
        true,
        Some("soundcloud:tracks:99"),
    );
    assert!(snap.is_none());
}

#[test]
fn merge_live_items_populates_open_room_media_and_deduplicates() {
    let live = vec![
        HomeActivityItem {
            user_urn: "100".to_owned(),
            username: "listener".to_owned(),
            avatar_url: Some("https://i1.sndcdn.com/u100.jpg".to_owned()),
            track_urn: "soundcloud:tracks:1".to_owned(),
            title: "Solo Track".to_owned(),
            artist: "Solo Artist".to_owned(),
            artwork_url: Some("https://i1.sndcdn.com/t1.jpg".to_owned()),
            room_host_id: None,
            room_listeners: None,
            room_max_listeners: None,
            has_star: false,
            tag: None,
            updated_secs_ago: 5,
        },
        HomeActivityItem {
            user_urn: "200".to_owned(),
            username: "host_one".to_owned(),
            avatar_url: None,
            track_urn: "soundcloud:tracks:2".to_owned(),
            title: "Room Track".to_owned(),
            artist: "Artist Two".to_owned(),
            artwork_url: None,
            room_host_id: Some("200".to_owned()),
            room_listeners: None,
            room_max_listeners: None,
            has_star: false,
            tag: None,
            updated_secs_ago: 3,
        },
    ];

    let open = RoomOpenList {
        rooms: vec![
            OpenRoomItem {
                host_id: "soundcloud:users:200".to_owned(),
                title: None,
                host_name: "host_one".to_owned(),
                host_avatar_url: Some("https://i1.sndcdn.com/host200.jpg".to_owned()),
                status: RoomPlaybackStatus::Playing,
                track: Some(OpenRoomTrack {
                    title: "Room Track".to_owned(),
                    artist: Some("Artist Two".to_owned()),
                    artwork_url: Some("https://i1.sndcdn.com/art2.jpg".to_owned()),
                }),
                listeners: 3,
                capacity: 15,
                full: false,
                star_host: true,
                cover: None,
                backdrop: None,
                created_at: 1,
            },
            OpenRoomItem {
                host_id: "soundcloud:users:300".to_owned(),
                title: None,
                host_name: "Lol Pol".to_owned(),
                host_avatar_url: Some("https://i1.sndcdn.com/host300.jpg".to_owned()),
                status: RoomPlaybackStatus::Playing,
                track: Some(OpenRoomTrack {
                    title: "Monochrome".to_owned(),
                    artist: Some("LAZZY2WICE".to_owned()),
                    artwork_url: Some("https://i1.sndcdn.com/art3.jpg".to_owned()),
                }),
                listeners: 1,
                capacity: 10,
                full: false,
                star_host: false,
                cover: None,
                backdrop: None,
                created_at: 2,
            },
        ],
        ..RoomOpenList::default()
    };

    let merged = merge_live_items(live, &open);
    assert_eq!(merged.len(), 3);

    assert_eq!(
        merged[0].room_host_id.as_deref(),
        Some("soundcloud:users:200")
    );
    assert_eq!(
        merged[0].avatar_url.as_deref(),
        Some("https://i1.sndcdn.com/host200.jpg")
    );
    assert_eq!(
        merged[0].artwork_url.as_deref(),
        Some("https://i1.sndcdn.com/art2.jpg")
    );
    assert_eq!(merged[0].room_listeners, Some(3));
    assert_eq!(merged[0].room_max_listeners, Some(15));
    assert!(merged[0].has_star);

    assert_eq!(merged[1].username, "Lol Pol");
    assert_eq!(
        merged[1].avatar_url.as_deref(),
        Some("https://i1.sndcdn.com/host300.jpg")
    );
    assert_eq!(
        merged[1].artwork_url.as_deref(),
        Some("https://i1.sndcdn.com/art3.jpg")
    );
    assert_eq!(merged[1].room_listeners, Some(1));
    assert_eq!(merged[1].room_max_listeners, Some(10));

    assert!(merged[2].room_host_id.is_none());
    assert_eq!(merged[2].username, "listener");
}

#[test]
fn merge_live_items_places_rooms_before_tracks_even_with_star_tracks() {
    let live = vec![
        HomeActivityItem {
            user_urn: "10".to_owned(),
            username: "star_track".to_owned(),
            avatar_url: None,
            track_urn: "soundcloud:tracks:10".to_owned(),
            title: "Star Track".to_owned(),
            artist: "Artist".to_owned(),
            artwork_url: None,
            room_host_id: None,
            room_listeners: None,
            room_max_listeners: None,
            has_star: true,
            tag: None,
            updated_secs_ago: 1,
        },
        HomeActivityItem {
            user_urn: "20".to_owned(),
            username: "plain_track".to_owned(),
            avatar_url: None,
            track_urn: "soundcloud:tracks:20".to_owned(),
            title: "Plain Track".to_owned(),
            artist: "Artist".to_owned(),
            artwork_url: None,
            room_host_id: None,
            room_listeners: None,
            room_max_listeners: None,
            has_star: false,
            tag: None,
            updated_secs_ago: 2,
        },
        HomeActivityItem {
            user_urn: "30".to_owned(),
            username: "plain_room".to_owned(),
            avatar_url: None,
            track_urn: "soundcloud:tracks:30".to_owned(),
            title: "Plain Room".to_owned(),
            artist: "Artist".to_owned(),
            artwork_url: None,
            room_host_id: Some("30".to_owned()),
            room_listeners: Some(2),
            room_max_listeners: Some(10),
            has_star: false,
            tag: None,
            updated_secs_ago: 10,
        },
    ];

    let open = RoomOpenList {
        rooms: vec![OpenRoomItem {
            host_id: "soundcloud:users:40".to_owned(),
            title: None,
            host_name: "star_room".to_owned(),
            host_avatar_url: None,
            status: RoomPlaybackStatus::Playing,
            track: Some(OpenRoomTrack {
                title: "Star Room".to_owned(),
                artist: Some("Artist".to_owned()),
                artwork_url: None,
            }),
            listeners: 4,
            capacity: 15,
            full: false,
            star_host: true,
            cover: None,
            backdrop: None,
            created_at: 1,
        }],
        ..RoomOpenList::default()
    };

    let merged = merge_live_items(live, &open);
    let names: Vec<&str> = merged.iter().map(|i| i.username.as_str()).collect();
    assert_eq!(
        names,
        vec!["star_room", "plain_room", "star_track", "plain_track"]
    );
}
