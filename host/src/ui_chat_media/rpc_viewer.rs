use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat_app::{ChatConvArg, ChatMsg, MSG_FAMILY};
use sc_rpc::RpcError;

use crate::ui_chat::build::read_slice;
use crate::ui_shell::{ToastTone, push_toast};

use super::ChatMediaUiController;
use super::args::{
    ChatViewerOpenBubbleArg, ChatViewerOpenGalleryArg, ChatViewerOpenStorageArg,
    ChatViewerSelectArg, ChatViewerStepArg, ChatViewerZoomArg,
};
use super::build_overlays::{
    viewer_item_from_storage, viewer_items_from_gallery, viewer_items_from_msg,
    viewer_items_from_thread,
};
use super::state::ViewerLocal;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_viewer_open_bubble", open_bubble)
        .method("ui.chat_viewer_open_gallery", open_gallery)
        .method("ui.chat_viewer_open_storage", open_storage)
        .method("ui.chat_viewer_step", step)
        .method("ui.chat_viewer_select", select)
        .method("ui.chat_viewer_zoom", zoom)
        .method("ui.chat_viewer_close", close);
}

async fn open_bubble(app: App, arg: ChatViewerOpenBubbleArg) -> Result<(), RpcError> {
    let key = format!("{MSG_FAMILY}{}:{}", arg.conv, arg.client_id);
    let Some(msg) = read_slice::<ChatMsg>(app.store(), &key) else {
        return Ok(());
    };
    let own = viewer_items_from_msg(app.store(), arg.conv, &msg);
    let Some(start) = own.get(arg.index).cloned() else {
        return Ok(());
    };
    let (loaded, more_before) = viewer_items_from_thread(app.store(), arg.conv);
    let in_thread = msg.seq.is_some()
        && loaded
            .iter()
            .any(|item| item.client_id == start.client_id && item.media_id == start.media_id);
    let items = if in_thread { loaded } else { own };
    let index = items
        .iter()
        .position(|item| item.client_id == start.client_id && item.media_id == start.media_id)
        .unwrap_or(0);
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.viewer = Some(ViewerLocal {
            conv_id: arg.conv,
            items,
            index,
            more: in_thread && more_before,
            loading_older: false,
            zoomed: false,
            can_jump: msg.seq.is_some(),
            from_gallery: false,
        });
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn open_gallery(app: App, arg: ChatViewerOpenGalleryArg) -> Result<(), RpcError> {
    let (items, more) = viewer_items_from_gallery(app.store(), arg.conv);
    if items.is_empty() {
        return Ok(());
    }
    let flipped = items.len().saturating_sub(1).saturating_sub(arg.index);
    let index = flipped.min(items.len() - 1);
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.viewer = Some(ViewerLocal {
            conv_id: arg.conv,
            items,
            index,
            more,
            loading_older: false,
            zoomed: false,
            can_jump: true,
            from_gallery: true,
        });
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn open_storage(app: App, arg: ChatViewerOpenStorageArg) -> Result<(), RpcError> {
    let Some(item) = viewer_item_from_storage(app.store(), arg.media_id) else {
        return Ok(());
    };
    let Ok(conv_id) = item.conv_id.parse() else {
        return Ok(());
    };
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.viewer = Some(ViewerLocal {
            conv_id,
            items: vec![item],
            index: 0,
            more: false,
            loading_older: false,
            zoomed: false,
            can_jump: false,
            from_gallery: false,
        });
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn step(app: App, arg: ChatViewerStepArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>().clone();
    let load_more = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(v) = local.viewer.as_mut() else {
            return Ok(());
        };
        if v.items.is_empty() {
            return Ok(());
        }
        let next =
            (v.index as i64 + i64::from(arg.delta)).clamp(0, (v.items.len() - 1) as i64) as usize;
        let hit_left = arg.delta < 0 && next <= 1 && v.more && !v.loading_older;
        v.index = next;
        v.zoomed = false;
        if hit_left {
            v.loading_older = true;
            Some((v.conv_id, v.from_gallery))
        } else {
            None
        }
    };
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    if let Some((conv, from_gallery)) = load_more {
        let method = if from_gallery {
            "chat.gallery_more"
        } else {
            "chat.load_before"
        };
        if app
            .dispatch_args(method, ChatConvArg { conv })
            .await
            .is_err()
        {
            push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
        }
        {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(v) = local.viewer.as_mut()
                && v.conv_id == conv
            {
                v.loading_older = false;
            }
        }
        ctrl.refresh_viewer_if_open(&app);
    }
    Ok(())
}

async fn select(app: App, arg: ChatViewerSelectArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    let load_more = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(v) = local.viewer.as_mut() else {
            return Ok(());
        };
        if v.items.is_empty() {
            return Ok(());
        }
        v.index = arg.index.min(v.items.len() - 1);
        v.zoomed = false;
        if v.index == 0 && v.more && !v.loading_older {
            v.loading_older = true;
            Some((v.conv_id, v.from_gallery))
        } else {
            None
        }
    };
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    if let Some((conv, from_gallery)) = load_more {
        let method = if from_gallery {
            "chat.gallery_more"
        } else {
            "chat.load_before"
        };
        if app
            .dispatch_args(method, ChatConvArg { conv })
            .await
            .is_err()
        {
            push_toast(&app, ToastTone::Bad, "chat.error.generic", None);
        }
        {
            let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(v) = local.viewer.as_mut()
                && v.conv_id == conv
            {
                v.loading_older = false;
            }
        }
        ctrl.refresh_viewer_if_open(&app);
    }
    Ok(())
}

async fn zoom(app: App, arg: ChatViewerZoomArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(v) = local.viewer.as_mut() {
            v.zoomed = arg.zoomed;
        }
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}

async fn close(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatMediaUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.viewer = None;
    }
    if app.drawing() {
        ctrl.sync_overlays(&app);
    }
    Ok(())
}
