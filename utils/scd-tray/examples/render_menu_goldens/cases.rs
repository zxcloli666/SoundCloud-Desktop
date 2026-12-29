use sc_i18n::Lang;
use scd_native_ui::{ProgressTone, t, t_args};
use scd_settings::InterfaceFont;
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};
use scd_tray::{
    MenuActivityItem, MenuActivityKind, MenuBadge, MenuNowPlaying, MenuQuality, MenuRoom,
    MenuSleep, MenuStar, MenuUpdate, NativeMenuModel,
};

pub(crate) fn default_look() -> LookSlice {
    LookSlice {
        scheme: ResolvedScheme::Dark,
        preset: Default::default(),
        perf_mode: Default::default(),
        accent: "#ff5500".into(),
        bg: "#08080a".into(),
        from_theme: None,
        vars: Default::default(),
    }
}

pub(crate) fn bonbon_look() -> LookSlice {
    LookSlice {
        scheme: ResolvedScheme::White,
        preset: Default::default(),
        perf_mode: Default::default(),
        accent: "#c0256a".into(),
        bg: "#fff7fb".into(),
        from_theme: Some("bonbon".into()),
        vars: Default::default(),
    }
}

fn default_font() -> FontSlice {
    FontSlice {
        font: InterfaceFont::System,
        family: String::new(),
        stack: String::new(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: None,
    }
}

fn base_model(lang: Lang) -> NativeMenuModel {
    let date = t_args(
        lang,
        "tray.date_short",
        &[("month", &t(lang, "tray.month_1")), ("day", "6")],
    );
    NativeMenuModel {
        lang,
        app_version: "9.1.0".into(),
        logged_in: true,
        offline: false,
        app_icon_version: 1,
        app_icon_is_default: true,
        update: None,
        now_playing: None,
        activities: Vec::new(),
        room: None,
        sleep: None,
        star: MenuStar::Active {
            subtitle: t_args(lang, "tray.star_active_until", &[("date", &date)]),
            days_short: Some(t_args(lang, "tray.star_days_short", &[("days", "30")])),
            ratio: 0.78,
            urgent: false,
        },
        quality: MenuQuality::Hq,
        uq_allowed: true,
        disable_mini_player: false,
        mini_player_open: true,
        look: default_look(),
        font: default_font(),
        active_theme_id: None,
    }
}

pub(crate) fn playing_model(lang: Lang, bonbon: bool) -> NativeMenuModel {
    let mut m = base_model(lang);
    m.now_playing = Some(MenuNowPlaying {
        urn: "soundcloud:tracks:42".into(),
        title: if bonbon { "Flamingo" } else { "Nightcall" }.into(),
        artist: if bonbon {
            "Kero Kero Bonito"
        } else {
            "Kavinsky"
        }
        .into(),
        cover_url: None,
        is_local: false,
        playing: true,
        liked: true,
        badge: Some(MenuBadge::Accent("HQ".into())),
        position_sec: if bonbon { 78.0 } else { 102.0 },
        duration_sec: if bonbon { 197.0 } else { 258.0 },
    });
    m.activities = vec![MenuActivityItem {
        kind: MenuActivityKind::Bulk,
        id: None,
        title: t(lang, "tray.activity_downloads"),
        value_text: Some("14 / 20".into()),
        ratio: Some(0.70),
        indeterminate: false,
        tone: ProgressTone::Info,
        error: false,
        clickable: true,
        can_cancel: true,
        can_retry: false,
    }];
    m.sleep = Some(MenuSleep {
        end_of_track: false,
        ends_at_ms: None,
        remaining_secs: 24 * 60 + 15,
    });
    m
}

pub(crate) fn nothing_playing_model() -> NativeMenuModel {
    let mut m = base_model(Lang::En);
    m.star = MenuStar::Free {
        trial_days: Some(7),
    };
    m.uq_allowed = false;
    m.mini_player_open = false;
    m
}

pub(crate) fn signed_out_model() -> NativeMenuModel {
    let mut m = base_model(Lang::En);
    m.logged_in = false;
    m.mini_player_open = false;
    m
}

pub(crate) fn star_expired_model() -> NativeMenuModel {
    let mut m = playing_model(Lang::En, false);
    m.offline = true;
    m.activities.clear();
    m.sleep = None;
    m.star = MenuStar::Expired;
    m.uq_allowed = false;
    m.quality = MenuQuality::Sq;
    m.mini_player_open = false;
    if let Some(np) = m.now_playing.as_mut() {
        np.badge = Some(MenuBadge::Offline(t(Lang::En, "tray.cache")));
        np.playing = false;
        np.liked = false;
    }
    m
}

pub(crate) fn activities_a_model() -> NativeMenuModel {
    let mut m = playing_model(Lang::En, false);
    m.sleep = None;
    m.activities = vec![
        MenuActivityItem {
            kind: MenuActivityKind::Sync,
            id: None,
            title: t(Lang::En, "tray.activity_sync"),
            value_text: None,
            ratio: None,
            indeterminate: true,
            tone: ProgressTone::Info,
            error: false,
            clickable: true,
            can_cancel: false,
            can_retry: false,
        },
        MenuActivityItem {
            kind: MenuActivityKind::Sync,
            id: None,
            title: t(Lang::En, "tray.activity_sync_error"),
            value_text: None,
            ratio: Some(1.0),
            indeterminate: false,
            tone: ProgressTone::Bad,
            error: true,
            clickable: true,
            can_cancel: false,
            can_retry: true,
        },
        MenuActivityItem {
            kind: MenuActivityKind::Import,
            id: None,
            title: t(Lang::En, "tray.activity_import"),
            value_text: Some("64%".into()),
            ratio: Some(0.64),
            indeterminate: false,
            tone: ProgressTone::Accent,
            error: false,
            clickable: true,
            can_cancel: true,
            can_retry: false,
        },
    ];
    m.room = Some(MenuRoom {
        title: "Late Night Synthwave".into(),
        online_count: 12,
    });
    m
}

pub(crate) fn activities_b_model() -> NativeMenuModel {
    let mut m = playing_model(Lang::En, false);
    m.activities = vec![
        MenuActivityItem {
            kind: MenuActivityKind::AutoSync,
            id: None,
            title: t(Lang::En, "tray.activity_auto_sync"),
            value_text: Some("3 / 8".into()),
            ratio: Some(0.375),
            indeterminate: false,
            tone: ProgressTone::Info,
            error: false,
            clickable: true,
            can_cancel: false,
            can_retry: false,
        },
        MenuActivityItem {
            kind: MenuActivityKind::Upload,
            id: Some("u1".into()),
            title: "Midnight Demo.wav".into(),
            value_text: Some("52%".into()),
            ratio: Some(0.52),
            indeterminate: false,
            tone: ProgressTone::Accent,
            error: false,
            clickable: true,
            can_cancel: true,
            can_retry: false,
        },
        MenuActivityItem {
            kind: MenuActivityKind::Export,
            id: None,
            title: t(Lang::En, "tray.activity_export"),
            value_text: Some("9 / 15".into()),
            ratio: Some(0.60),
            indeterminate: false,
            tone: ProgressTone::Ok,
            error: false,
            clickable: false,
            can_cancel: true,
            can_retry: false,
        },
    ];
    m.sleep = Some(MenuSleep {
        end_of_track: true,
        ends_at_ms: None,
        remaining_secs: 0,
    });
    m
}

pub(crate) fn activities_c_model() -> NativeMenuModel {
    let mut m = playing_model(Lang::En, false);
    m.sleep = None;
    m.update = Some(MenuUpdate {
        version: "9.2.0".into(),
        ready: true,
        self_update: true,
    });
    m.activities = vec![
        MenuActivityItem {
            kind: MenuActivityKind::Scan,
            id: None,
            title: t(Lang::En, "tray.activity_scan"),
            value_text: Some("240".into()),
            ratio: None,
            indeterminate: true,
            tone: ProgressTone::Info,
            error: false,
            clickable: true,
            can_cancel: false,
            can_retry: false,
        },
        MenuActivityItem {
            kind: MenuActivityKind::Update,
            id: None,
            title: t(Lang::En, "tray.activity_update"),
            value_text: Some("42%".into()),
            ratio: Some(0.42),
            indeterminate: false,
            tone: ProgressTone::Info,
            error: false,
            clickable: true,
            can_cancel: false,
            can_retry: false,
        },
    ];
    m.star = MenuStar::Active {
        subtitle: t(Lang::En, "tray.star_relink"),
        days_short: Some("2d".into()),
        ratio: 0.08,
        urgent: true,
    };
    m
}
