mod args;
mod build;
mod build_cover;
mod build_rules;
mod clock;
mod controller;
mod rpc;
mod rpc_cover;
mod rpc_suggest;
mod state;
mod types;

use std::sync::{Arc, Mutex};

use sc_app::{App, Builder};
use tokio::sync::Notify;
use tokio::task::AbortHandle;

use crate::ui_gate::{Batch, run_projection};

use self::clock::{handle_keys, run_clock};
use self::state::RoomLocalState;

pub use self::args::{
    RoomCoverApplyArgs, RoomImagesPolicyArgs, RoomMemberIdArgs, RoomMemberModArgs,
    RoomMemberMuteArgs, RoomPublicArgs, RoomRenameArgs, RoomRuleBoolArgs, RoomSlowArgs,
    RoomSuggestQueryArgs, RoomSuggestUrnArgs,
};
pub use self::controller::ChatRoomUiController;
pub use self::types::{
    ChatRoomCoverView, ChatRoomHeaderView, ChatRoomMemberPuckView, ChatRoomMembersView,
    ChatRoomMutedView, ChatRoomRulesView, ChatRoomShellView, ChatRoomSleeveView,
    ChatRoomSuggestView, RoomArtworkChoiceView, RoomArtworkKind, RoomCoverSaving, RoomStarState,
    RoomSuggestTrackView, STAR_CAPACITY, STAR_MODERATORS, UI_CHAT_ROOM_COVER_KEY,
    UI_CHAT_ROOM_HEADER_KEY, UI_CHAT_ROOM_MEMBERS_KEY, UI_CHAT_ROOM_RULES_KEY,
    UI_CHAT_ROOM_SHELL_KEY, UI_CHAT_ROOM_SLEEVE_KEY, UI_CHAT_ROOM_SUGGEST_KEY,
};

pub struct ChatRoomUiSlices {
    controller: ChatRoomUiController,
}

pub fn register(app: &mut Builder) -> ChatRoomUiSlices {
    let controller = ChatRoomUiController {
        local: Arc::new(Mutex::new(RoomLocalState::default())),
        shell_slice: app.slice(UI_CHAT_ROOM_SHELL_KEY, ChatRoomShellView::default()),
        header_slice: app.slice(UI_CHAT_ROOM_HEADER_KEY, ChatRoomHeaderView::default()),
        sleeve_slice: app.slice(UI_CHAT_ROOM_SLEEVE_KEY, ChatRoomSleeveView::default()),
        members_slice: app.slice(UI_CHAT_ROOM_MEMBERS_KEY, ChatRoomMembersView::default()),
        rules_slice: app.slice(UI_CHAT_ROOM_RULES_KEY, ChatRoomRulesView::default()),
        cover_slice: app.slice(UI_CHAT_ROOM_COVER_KEY, ChatRoomCoverView::default()),
        suggest_slice: app.slice(UI_CHAT_ROOM_SUGGEST_KEY, ChatRoomSuggestView::default()),
        clock_wake: Arc::new(Notify::new()),
    };
    app.provide(controller.clone());
    rpc::register_methods(app);
    ChatRoomUiSlices { controller }
}

pub fn bind(app: &App, slices: ChatRoomUiSlices) -> Vec<AbortHandle> {
    let ctrl = slices.controller;
    if *app.watch_drawing().borrow() {
        ctrl.sync_all(app);
    }
    let proj_app = app.clone();
    let proj_store = app.store().clone();
    let proj_drawing = app.watch_drawing();
    let proj_ctrl = ctrl.clone();
    let proj = app.runtime().spawn(async move {
        run_projection(proj_store, proj_drawing, move |batch| match batch {
            Batch::All => proj_ctrl.sync_all(&proj_app),
            Batch::Keys(keys) => handle_keys(&proj_ctrl, &proj_app, &keys),
        })
        .await;
    });

    let clock_app = app.clone();
    let clock_ctrl = ctrl.clone();
    let clock_drawing = app.watch_drawing();
    let clock = app.runtime().spawn(async move {
        run_clock(clock_app, clock_ctrl, clock_drawing).await;
    });

    vec![proj.abort_handle(), clock.abort_handle()]
}
