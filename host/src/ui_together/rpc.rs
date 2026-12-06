use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_rooms::{RoomError, RoomState, Rooms};
use sc_rpc::RpcError;
use sc_settings::SettingsHandle;

use super::TogetherUiController;
use super::args::{
    TogetherBackdropOpenArgs, TogetherJoinInputArgs, TogetherOpenArgs, TogetherOpenFilterArgs,
    TogetherViewArgs,
};
use super::build_live::in_room;
use super::build_open::extract_join_code;
use super::types::{TogetherBackdropView, TogetherOpenView, TogetherShellView, TogetherView};

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.together_set_open", set_open);
    app.method("ui.together_toggle", toggle);
    app.method("ui.together_set_view", set_view);
    app.method("ui.together_parse_code", parse_code);
    app.method("ui.together_join_code", join_code);
    app.method("ui.together_set_open_filter", set_open_filter);
    app.method("ui.together_set_backdrop_open", set_backdrop_open);
    app.method("ui.together_set_report_open", set_report_open);
}

async fn set_open(app: App, args: TogetherOpenArgs) -> Result<TogetherShellView, RpcError> {
    let ctrl = app.state::<TogetherUiController>().clone();
    let refresh_open = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.open = args.open;
        if let Some(view) = args.view
            && view != TogetherView::Live
        {
            local.browse_view = view;
        }
        args.open && !in_room(app.state::<Rooms>().state().phase)
    };
    ctrl.sync_shell(&app);
    ctrl.sync_open_watch(&app);
    if refresh_open && !app.state::<Rooms>().open_rooms_state().loaded {
        let rooms = app.state::<Rooms>().clone();
        app.runtime().spawn(async move {
            let _ = rooms.refresh_open().await;
        });
    }
    Ok(ctrl.shell_slice.get())
}

async fn toggle(app: App, _: ()) -> Result<TogetherShellView, RpcError> {
    let open = !app
        .state::<TogetherUiController>()
        .local
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .open;
    set_open(app, TogetherOpenArgs { open, view: None }).await
}

async fn set_view(app: App, args: TogetherViewArgs) -> Result<TogetherShellView, RpcError> {
    let ctrl = app.state::<TogetherUiController>().clone();
    if args.view != TogetherView::Live {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.browse_view = args.view;
    }
    ctrl.sync_shell(&app);
    ctrl.sync_open(&app);
    ctrl.sync_open_watch(&app);
    Ok(ctrl.shell_slice.get())
}

pub(crate) fn room_error_code(err: RoomError) -> String {
    serde_json::to_value(err)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_else(|| "generic".to_owned())
}

async fn parse_code(_app: App, args: TogetherJoinInputArgs) -> Result<Option<String>, RpcError> {
    Ok(extract_join_code(&args.input))
}

async fn join_code(app: App, args: TogetherJoinInputArgs) -> Result<RoomState, RpcError> {
    let code = extract_join_code(&args.input).unwrap_or(args.input);
    let rooms = app.state::<Rooms>().clone();
    rooms.join(&code).await.map_err(|err| {
        let lang = sc_rooms::text::lang_of(app.state::<SettingsHandle>().read(|s| s.language));
        RpcError::new(room_error_code(err), sc_rooms::text::error_text(lang, err))
    })
}

async fn set_open_filter(
    app: App,
    args: TogetherOpenFilterArgs,
) -> Result<TogetherOpenView, RpcError> {
    let ctrl = app.state::<TogetherUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(query) = args.query {
            local.open_query = query;
        }
        if let Some(hide_full) = args.hide_full {
            local.hide_full = hide_full;
        }
    }
    ctrl.sync_open(&app);
    Ok(ctrl.open_slice.get())
}

async fn set_backdrop_open(
    app: App,
    args: TogetherBackdropOpenArgs,
) -> Result<TogetherBackdropView, RpcError> {
    let ctrl = app.state::<TogetherUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.backdrop_open = args.open;
        if args.open {
            local.report_open = false;
        }
    }
    ctrl.sync_backdrop(&app);
    Ok(ctrl.backdrop_slice.get())
}

async fn set_report_open(
    app: App,
    args: TogetherBackdropOpenArgs,
) -> Result<TogetherBackdropView, RpcError> {
    let ctrl = app.state::<TogetherUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.report_open = args.open;
        if args.open {
            local.backdrop_open = false;
        }
    }
    ctrl.sync_backdrop(&app);
    Ok(ctrl.backdrop_slice.get())
}

#[cfg(test)]
mod tests {
    use sc_rooms::RoomError;

    use super::room_error_code;

    #[test]
    fn room_error_code_matches_serde_snake_case() {
        assert_eq!(room_error_code(RoomError::Full), "full");
        assert_eq!(room_error_code(RoomError::NotFound), "not_found");
        assert_eq!(room_error_code(RoomError::InvalidCode), "invalid_code");
        assert_eq!(room_error_code(RoomError::StarRequired), "star_required");
        assert_eq!(room_error_code(RoomError::RequestLimit), "request_limit");
        assert_eq!(
            room_error_code(RoomError::BackdropCooldown),
            "backdrop_cooldown"
        );
        assert_eq!(
            room_error_code(RoomError::MediaStarRequired),
            "media_star_required"
        );
        assert_eq!(
            room_error_code(RoomError::BackdropStarRequired),
            "backdrop_star_required"
        );
    }
}
