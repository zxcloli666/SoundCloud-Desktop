use sc_i18n::Lang;
use scd_miniplayer::{
    MiniPlayerGameLook, MiniPlayerMode, MiniPlayerModel, MiniTrack, QualityBadge, RepeatMode,
    UpNextTrack,
};
use scd_paint::Color;
use scd_settings::{InterfaceFont, PerfMode};
use scd_themes::fonts::FontSlice;
use scd_themes::look::{LookSlice, ResolvedScheme};

const MOCKUP_BARS: [u8; 48] = [
    24, 34, 48, 38, 62, 74, 52, 68, 86, 60, 78, 92, 66, 84, 54, 72, 96, 82, 64, 88, 76, 58, 80, 94,
    70, 86, 62, 50, 74, 88, 66, 78, 56, 70, 84, 62, 48, 68, 76, 58, 44, 60, 52, 38, 46, 34, 28, 22,
];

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

pub(crate) fn system_font() -> FontSlice {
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

pub(crate) fn bonbon_font() -> FontSlice {
    FontSlice {
        font: InterfaceFont::Nunito,
        family: "Nunito".into(),
        stack: "'Nunito', sans-serif".into(),
        custom_name: String::new(),
        custom_file: String::new(),
        custom_url: None,
        overridden_by_theme: Some("bonbon".into()),
    }
}

fn mockup_waveform() -> Vec<f32> {
    MOCKUP_BARS.iter().map(|&b| f32::from(b) / 100.0).collect()
}

pub(crate) fn normal_playing(lang: Lang) -> MiniPlayerModel {
    MiniPlayerModel {
        lang,
        logged_in: true,
        offline: false,
        mode: MiniPlayerMode::Normal,
        game_look: MiniPlayerGameLook::Compact,
        game_animations: false,
        click_through: false,
        hide_click_through_border: false,
        click_through_hotkey: "Control+Alt+Shift+KeyK".into(),
        on_top_available: true,
        on_top_unavailable_reason: None,
        show_remaining: false,
        shuffle: false,
        repeat: RepeatMode::All,
        volume: 78,
        volume_boost_200: false,
        karaoke_enabled: false,
        lyric_line: None,
        track: Some(MiniTrack {
            urn: "soundcloud:tracks:42".into(),
            title: "Nightcall".into(),
            artist: "Kavinsky".into(),
            cover_url: None,
            is_local: false,
            playing: true,
            loading: false,
            liked: true,
            superliked: false,
            disliked: false,
            position_sec: 102.0,
            duration_sec: 258.0,
            rate: 1.0,
            ab_loop: None,
            quality: Some(QualityBadge::Accent("HQ".into())),
            waveform_bars: mockup_waveform(),
        }),
        up_next: Some(UpNextTrack {
            urn: "soundcloud:tracks:99".into(),
            title: "Resonance".into(),
            artist: "HOME".into(),
            cover_url: None,
            is_loop: false,
            queue_index: Some(1),
        }),
        up_next_count: 1,
        aura_color: Some(Color::rgb(235, 64, 52)),
        aura_secondary: None,
        opacity: None,
        stock_opacity: 0.80,
        solid: false,
        perf_mode: PerfMode::Beauty,
        look: default_look(),
        font: system_font(),
        active_theme_id: None,
    }
}

pub(crate) fn game_compact(lang: Lang) -> MiniPlayerModel {
    let mut m = normal_playing(lang);
    m.mode = MiniPlayerMode::Game;
    m.game_look = MiniPlayerGameLook::Compact;
    m
}

pub(crate) fn game_full(lang: Lang) -> MiniPlayerModel {
    let mut m = normal_playing(lang);
    m.mode = MiniPlayerMode::Game;
    m.game_look = MiniPlayerGameLook::Full;
    m
}

pub(crate) fn click_through_compact(lang: Lang) -> MiniPlayerModel {
    let mut m = game_compact(lang);
    m.click_through = true;
    m
}

pub(crate) fn click_through_full(lang: Lang) -> MiniPlayerModel {
    let mut m = game_full(lang);
    m.click_through = true;
    m
}

pub(crate) fn nothing_playing(lang: Lang) -> MiniPlayerModel {
    let mut m = normal_playing(lang);
    m.track = None;
    m.up_next = None;
    m.repeat = RepeatMode::Off;
    m
}

pub(crate) fn long_ru_title() -> MiniPlayerModel {
    let mut m = normal_playing(Lang::Ru);
    if let Some(t) = m.track.as_mut() {
        t.title =
            "Очень длинное название трека на русском языке которое точно обрежется троеточием"
                .into();
        t.artist = "Исполнитель с очень длинным псевдонимом из ночного синтвейва".into();
    }
    if let Some(u) = m.up_next.as_mut() {
        u.title = "Следующая композиция с невероятно длинным заголовком".into();
        u.artist = "Другой Артист".into();
    }
    m
}

pub(crate) fn gnome_no_ontop(lang: Lang) -> MiniPlayerModel {
    let mut m = game_compact(lang);
    m.on_top_available = false;
    m.on_top_unavailable_reason = Some("GNOME Wayland".into());
    m
}

pub(crate) fn bonbon_colors() -> MiniPlayerModel {
    let mut m = normal_playing(Lang::En);
    m.look = bonbon_look();
    m.font = bonbon_font();
    m.active_theme_id = Some("bonbon".into());
    m.aura_color = Some(Color::rgb(240, 120, 175));
    m.volume = 72;
    if let Some(t) = m.track.as_mut() {
        t.title = "Flamingo".into();
        t.artist = "Kero Kero Bonito".into();
        t.position_sec = 78.0;
        t.duration_sec = 197.0;
    }
    if let Some(u) = m.up_next.as_mut() {
        u.title = "Sofia".into();
        u.artist = "Clairo".into();
    }
    m
}
