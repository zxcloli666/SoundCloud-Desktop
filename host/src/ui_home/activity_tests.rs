use std::collections::{HashMap, HashSet};

use sc_rooms::{
    OpenRoomItem, OpenRoomTrack, RoomOpenList, RoomPhase, RoomPlaybackStatus, RoomState,
};
use serde_json::json;

use super::activity_merge::merge_live_items;
use super::activity_rank::ActivityRankContext;
use super::presence::build_presence_from_values;
use super::types::HomeActivityItem;
use super::{HomeBlock, HomeLayoutView, MountState};
use crate::ui_player::PlayerTrackView;
use crate::ui_tags::{TagRole, UserTagView};

#[test]
fn hiding_activity_invalidates_pending_results_and_showing_it_wakes_once() {
    let mut state = MountState {
        mounted: true,
        ..MountState::default()
    };
    let mut layout = HomeLayoutView {
        blocks: vec![HomeBlock::River, HomeBlock::Activity],
        ..HomeLayoutView::default()
    };
    assert!(state.sync_activity(&layout));
    assert!(state.activity_enabled(true));
    assert!(!state.activity_enabled(false));
    let pending = state.revision;
    layout.blocks.pop();
    assert!(!state.sync_activity(&layout));
    assert!(!state.activity_enabled(true));
    assert_ne!(state.revision, pending);
    layout.blocks.push(HomeBlock::Activity);
    assert!(state.sync_activity(&layout));
    assert_ne!(state.revision, pending);
    let current = state.revision;
    assert!(!state.sync_activity(&layout));
    assert_eq!(state.revision, current);
    state.mounted = false;
    assert!(!state.activity_enabled(true));
}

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
        urn: Some(sc_local::local_urn("1")),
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
        Some(&sc_local::local_urn("1")),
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
fn build_presence_skips_when_track_view_urn_mismatches_now_track() {
    let auth = json!({
        "logged_in": true,
        "user": {
            "id": 42,
            "urn": "soundcloud:users:42",
            "username": "astralqq",
            "avatar_url": null
        }
    });
    let stale_track = serde_json::to_value(PlayerTrackView {
        urn: Some("soundcloud:tracks:11".to_owned()),
        title: "Old Track".to_owned(),
        artist: "Old Artist".to_owned(),
        ..PlayerTrackView::default()
    })
    .unwrap();
    let snap = build_presence_from_values(
        Some(&auth),
        Some(&stale_track),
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
        (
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
            false,
        ),
        (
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
            false,
        ),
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

    let merged = merge_live_items(live, &open, &ActivityRankContext::default());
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
    assert_eq!(merged[2].user_urn, "soundcloud:users:100");
}

#[test]
fn merge_live_items_normalizes_bare_and_native_user_urns() {
    let live = vec![
        (item("42", "sc_user", false, None, None, 1), false),
        (
            item("scd_abc123", "native_user", false, None, None, 2),
            false,
        ),
        (
            item("soundcloud:users:77", "full_sc", false, None, None, 3),
            false,
        ),
    ];
    let merged = merge_live_items(
        live,
        &RoomOpenList::default(),
        &ActivityRankContext::default(),
    );
    let urns: Vec<&str> = merged.iter().map(|i| i.user_urn.as_str()).collect();
    assert_eq!(
        urns,
        vec![
            "soundcloud:users:42",
            "scd:users:scd_abc123",
            "soundcloud:users:77",
        ]
    );
}

fn tag_view(
    user_urn: &str,
    role: Option<TagRole>,
    style: Option<&str>,
    label: Option<&str>,
) -> UserTagView {
    UserTagView {
        user_urn: user_urn.to_owned(),
        role,
        custom_label: label.map(str::to_owned),
        gradient: None,
        style: style.map(str::to_owned),
        active_tag_id: None,
    }
}

fn item(
    user_urn: &str,
    username: &str,
    has_star: bool,
    room_host_id: Option<&str>,
    tag: Option<UserTagView>,
    updated_secs_ago: u64,
) -> HomeActivityItem {
    HomeActivityItem {
        user_urn: user_urn.to_owned(),
        username: username.to_owned(),
        avatar_url: None,
        track_urn: format!("soundcloud:tracks:{user_urn}"),
        title: "Track".to_owned(),
        artist: "Artist".to_owned(),
        artwork_url: None,
        room_host_id: room_host_id.map(str::to_owned),
        room_listeners: room_host_id.map(|_| 1),
        room_max_listeners: room_host_id.map(|_| 10),
        has_star,
        tag,
        updated_secs_ago,
    }
}

#[test]
fn merge_live_items_smart_sort_orders_groups_friends_rarity_style_and_rooms() {
    let live = vec![
        (item("1", "plain_track", false, None, None, 1), false),
        (
            item(
                "2",
                "plain_track_tag",
                false,
                None,
                Some(tag_view("2", None, None, Some("Tag"))),
                2,
            ),
            false,
        ),
        (
            item("3", "plain_room_small", false, Some("3"), None, 2),
            false,
        ),
        (
            item("4", "plain_room_big", false, Some("4"), None, 5),
            false,
        ),
        (item("5", "star_track_plain", true, None, None, 1), false),
        (item("6", "star_track_style", true, None, None, 1), true),
        (
            item(
                "7",
                "star_track_tag",
                true,
                None,
                Some(tag_view("7", None, Some("holo"), Some("H"))),
                1,
            ),
            false,
        ),
        (
            item(
                "8",
                "star_track_tag_style",
                true,
                None,
                Some(tag_view("8", None, Some("holo"), Some("H"))),
                1,
            ),
            true,
        ),
        (item("9", "star_track_friend", true, None, None, 10), false),
        (
            item("10", "star_room_full", true, Some("10"), None, 1),
            true,
        ),
        (
            item("11", "star_room_plain", true, Some("11"), None, 1),
            false,
        ),
        (
            item(
                "12",
                "star_room_mythic",
                true,
                Some("12"),
                Some(tag_view("12", None, Some("mythic_void"), Some("M"))),
                1,
            ),
            false,
        ),
        (
            item(
                "13",
                "star_room_role",
                true,
                Some("13"),
                Some(tag_view("13", Some(TagRole::Developer), None, None)),
                1,
            ),
            false,
        ),
        (
            item("14", "star_room_friend", true, Some("14"), None, 10),
            false,
        ),
    ];

    let open = RoomOpenList {
        rooms: vec![
            OpenRoomItem {
                host_id: "soundcloud:users:3".to_owned(),
                title: None,
                host_name: "plain_room_small".to_owned(),
                host_avatar_url: None,
                status: RoomPlaybackStatus::Playing,
                track: Some(OpenRoomTrack {
                    title: "T".to_owned(),
                    artist: None,
                    artwork_url: None,
                }),
                listeners: 2,
                capacity: 10,
                full: false,
                star_host: false,
                cover: None,
                backdrop: None,
                created_at: 1,
            },
            OpenRoomItem {
                host_id: "soundcloud:users:4".to_owned(),
                title: None,
                host_name: "plain_room_big".to_owned(),
                host_avatar_url: None,
                status: RoomPlaybackStatus::Playing,
                track: Some(OpenRoomTrack {
                    title: "T".to_owned(),
                    artist: None,
                    artwork_url: None,
                }),
                listeners: 7,
                capacity: 10,
                full: false,
                star_host: false,
                cover: None,
                backdrop: None,
                created_at: 1,
            },
            OpenRoomItem {
                host_id: "soundcloud:users:10".to_owned(),
                title: None,
                host_name: "star_room_full".to_owned(),
                host_avatar_url: None,
                status: RoomPlaybackStatus::Playing,
                track: Some(OpenRoomTrack {
                    title: "T".to_owned(),
                    artist: None,
                    artwork_url: None,
                }),
                listeners: 10,
                capacity: 10,
                full: true,
                star_host: true,
                cover: None,
                backdrop: None,
                created_at: 1,
            },
        ],
        ..RoomOpenList::default()
    };

    let ctx = ActivityRankContext {
        friends: HashSet::from(["9".to_owned(), "14".to_owned()]),
        nick_styles: HashSet::new(),
        user_tags: HashMap::new(),
    };

    let merged = merge_live_items(live, &open, &ctx);
    let names: Vec<&str> = merged.iter().map(|i| i.username.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "star_room_friend",
            "star_room_role",
            "star_room_mythic",
            "star_room_plain",
            "star_room_full",
            "star_track_friend",
            "star_track_tag_style",
            "star_track_tag",
            "star_track_style",
            "star_track_plain",
            "plain_room_big",
            "plain_room_small",
            "plain_track_tag",
            "plain_track",
        ]
    );
}

#[test]
fn hidden_presence_clears_even_when_metadata_is_missing() {
    let auth = json!({"logged_in":true,"user":{"username":"alice"}});
    let settings = json!({"share_listening_activity":false});
    let snap = build_presence_from_values(
        Some(&auth),
        None,
        None,
        Some(&settings),
        true,
        Some("soundcloud:tracks:99"),
    )
    .expect("withdrawal");
    assert!(snap.logged_in);
    assert!(!snap.visible && !snap.playing);
    assert!(snap.title.is_empty() && snap.track_urn.is_empty());
}

#[test]
fn missing_settings_defaults_to_visible_and_empty_username_skips_publish() {
    let auth = json!({"logged_in":true,"user":{"username":"alice"}});
    let track = json!({"urn":"soundcloud:tracks:1","title":"Song","artist":"Artist"});
    let snap = build_presence_from_values(
        Some(&auth),
        Some(&track),
        None,
        None,
        true,
        Some("soundcloud:tracks:1"),
    )
    .expect("visible by default");
    assert!(snap.logged_in && snap.visible && snap.playing);

    let blank_user = json!({"logged_in":true,"user":{"username":"  "}});
    let skipped = build_presence_from_values(
        Some(&blank_user),
        Some(&track),
        None,
        None,
        true,
        Some("soundcloud:tracks:1"),
    )
    .expect("empty snap");
    assert!(!skipped.logged_in);
    assert!(skipped.username.is_empty());
}

#[test]
fn previous_metadata_never_leaves_with_a_local_or_new_track() {
    let auth = json!({"logged_in":true,"user":{"username":"listener"}});
    let settings = json!({"share_listening_activity":true});
    let track = json!({"urn":"soundcloud:tracks:1","title":"old"});
    let build = |urn: &str| {
        build_presence_from_values(
            Some(&auth),
            Some(&track),
            None,
            Some(&settings),
            true,
            Some(urn),
        )
    };
    assert!(
        build(&sc_local::local_urn("2"))
            .is_some_and(|s| !s.playing && s.track_urn.is_empty() && s.title.is_empty())
    );
    assert!(build("soundcloud:tracks:2").is_none());
}
