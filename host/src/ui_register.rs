use sc_app::{App, Builder};
use tokio::task::AbortHandle;

pub(crate) fn build_app(mut builder: Builder, tasks: &mut Vec<AbortHandle>) -> App {
    tasks.push(crate::ui_shell::register(&mut builder));
    crate::ui_scroll::register(&mut builder);
    tasks.push(crate::ui_player::register(&mut builder));
    tasks.push(crate::ui_player_load::register(&mut builder));
    let sound = crate::ui_sound::register(&mut builder);
    let player_block = crate::ui_player_block::register(&mut builder);
    let perf = crate::ui_perf::register(&mut builder);
    let scene = crate::ui_scene::register(&mut builder);
    let activity = crate::ui_activity::register(&mut builder);
    let action_history = crate::ui_action_history::register(&mut builder);
    crate::ui_collection::register(&mut builder);
    let home = crate::ui_home::register(&mut builder);
    let lyrics_panel = crate::ui_lyrics::register(&mut builder);
    let library = crate::ui_library::register(&mut builder);
    let library_badge = crate::ui_library_badge::register(&mut builder);
    let superlike_limit = crate::ui_superlike::register(&mut builder);
    let search = crate::ui_search::register(&mut builder);
    let playlist = crate::ui_playlist::register(&mut builder);
    let album = crate::ui_album::register(&mut builder);
    let track = crate::ui_track::register(&mut builder);
    let settings = crate::ui_settings::register(&mut builder);
    let appearance = crate::ui_appearance::register(&mut builder);
    let artist = crate::ui_artist::register(&mut builder);
    let user = crate::ui_user::register(&mut builder);
    let tags = crate::ui_tags::register(&mut builder);
    let nick_styles = crate::ui_nick_styles::register(&mut builder);
    let discover = crate::ui_discover::register(&mut builder);
    let moments = crate::ui_moments::register(&mut builder);
    let recap = crate::ui_recap::register(&mut builder);
    let offline = crate::ui_offline::register(&mut builder);
    crate::ui_netcheck::register(&mut builder);
    let import = crate::ui_import::register(&mut builder);
    let star = crate::ui_star::register(&mut builder);
    crate::ui_gift_box::register(&mut builder);
    crate::ui_picker::register(&mut builder);
    let together = crate::ui_together::register(&mut builder);
    let voice = crate::ui_voice::register(&mut builder);
    let queue = crate::ui_queue::register(&mut builder);
    let selection = crate::ui_selection::register(&mut builder);
    let menu = crate::ui_menu::register(&mut builder);
    crate::ui_hover::register(&mut builder);
    let chat = crate::ui_chat::register(&mut builder);
    let chat_thread = crate::ui_chat_thread::register(&mut builder);
    let chat_media = crate::ui_chat_media::register(&mut builder);
    let chat_backdrop = crate::ui_chat_backdrop::register(&mut builder);
    let chat_room = crate::ui_chat_room::register(&mut builder);

    let app = builder.build();
    tasks.extend([
        crate::ui_player_block::bind(&app, player_block),
        crate::ui_sound::bind(&app, sound),
        crate::ui_perf::bind(&app, perf),
        crate::ui_scene::bind(&app, scene),
        crate::ui_activity::bind(&app, activity),
        crate::ui_action_history::bind(&app, action_history),
        crate::ui_home::bind(&app, home),
        crate::ui_lyrics::bind(&app, lyrics_panel),
        crate::ui_library::bind(&app, library),
        crate::ui_search::bind(&app, search),
        crate::ui_playlist::bind(&app, playlist),
        crate::ui_album::bind(&app, album),
        crate::ui_track::bind(&app, track),
        crate::ui_settings::bind(&app, settings),
        crate::ui_appearance::bind(&app, appearance),
        crate::ui_artist::bind(&app, artist),
        crate::ui_user::bind(&app, user),
        crate::ui_tags::bind(&app, tags),
        crate::ui_nick_styles::bind(&app, nick_styles),
        crate::ui_discover::bind(&app, discover),
        crate::ui_moments::bind(&app, moments),
        crate::ui_recap::bind(&app, recap),
        crate::ui_offline::bind(&app, offline),
        crate::ui_netcheck::bind(&app),
        crate::ui_import::bind(&app, import),
        crate::ui_picker::bind(&app),
        crate::ui_queue::bind(&app, queue),
        crate::ui_selection::bind(&app, selection),
        crate::ui_menu::bind(&app, menu),
        crate::ui_hover::bind(&app),
    ]);
    tasks.extend(crate::ui_voice::bind(&app, voice));
    tasks.extend(crate::ui_star::bind(&app, star));
    tasks.extend(crate::ui_together::bind(&app, together));
    tasks.extend(crate::ui_chat::bind(&app, chat));
    tasks.extend(crate::ui_chat_thread::bind(&app, chat_thread));
    tasks.extend(crate::ui_chat_media::bind(&app, chat_media));
    tasks.extend(crate::ui_chat_backdrop::bind(&app, chat_backdrop));
    tasks.extend(crate::ui_chat_room::bind(&app, chat_room));
    tasks.extend(crate::ui_library_badge::bind(&app, library_badge));
    tasks.extend(crate::ui_superlike::bind(&app, superlike_limit));
    app
}

pub(crate) fn close_child_overlay(app: &App) -> bool {
    app.state::<crate::ui_menu::MenuController>()
        .close_if_open()
        || app
            .state::<crate::ui_selection::SelectionController>()
            .clear_if_active()
        || app
            .state::<crate::ui_chat_backdrop::ChatBackdropUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_chat_room::ChatRoomUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_chat_media::ChatMediaUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_chat_thread::ChatThreadUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_chat::ChatUiController>()
            .close_modal_if_open(app)
        || app
            .state::<crate::ui_voice::VoiceUiController>()
            .close_island_if_open(app)
        || app
            .state::<crate::ui_together::TogetherUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_import::ImportUiController>()
            .close_overlay_if_open(app)
        || app
            .state::<crate::ui_lyrics::LyricsSyncDialogController>()
            .close_if_open(app)
        || app
            .state::<crate::ui_lyrics::LyricsEditorController>()
            .close_if_open(app)
        || app
            .state::<crate::ui_appearance::AppearanceController>()
            .close_layout_menu_if_open(app)
        || app
            .state::<crate::ui_player_block::BlockController>()
            .close_if_open(app)
        || app
            .state::<crate::ui_superlike::SuperlikeLimitController>()
            .close_if_open(app)
        || app
            .state::<crate::ui_appearance::AppearanceController>()
            .close_theme_if_open(app)
        || app
            .state::<crate::ui_settings::RelocateController>()
            .close_if_open()
}

pub(crate) fn close_dock_if_open(app: &App) -> bool {
    app.state::<crate::ui_chat::ChatUiController>()
        .close_dock_if_open(app)
}
