use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{
    ConvId, ConversationKind, ConversationPatch, CreateConversation, ListFilter, ListQuery, Mute,
    MyPatch, is_star_chat,
};
use sc_chat_app::{Chat, ChatConvArg, ChatJoinArg};
use sc_link::{Link, ProviderPhase};
use sc_rpc::RpcError;
use scd_chat::DockHandle;

use super::ChatUiController;
use super::args::{ChatDirectArg, ChatMuteHoursArg, ChatPeopleQueryArg, ChatReportOpenArg};
use super::build_devices::{now_ms, people_list_key};
use super::rpc_actions::register_action_methods;
use super::rpc_new::register_new_methods;
use super::types::{ChatReportPhase, ChatReportTargetView};

const HOUR_MS: i64 = 3_600_000;

pub(crate) fn register_methods(app: &mut Builder) {
    app.method("ui.chat_dock_toggle", dock_toggle)
        .method("ui.chat_open_delete", open_delete)
        .method("ui.chat_close_delete", close_delete)
        .method("ui.chat_open_report", open_report)
        .method("ui.chat_close_report", close_report)
        .method("ui.chat_people_query", people_query)
        .method("ui.chat_mute_hours", mute_hours)
        .method("ui.chat_mark_read", mark_read)
        .method("ui.chat_start_direct", start_direct)
        .method("ui.chat_join_invite", join_invite)
        .method("ui.chat_relogin_reopen", relogin_reopen);
    register_new_methods(app);
    register_action_methods(app);
}

async fn dock_toggle(app: App, _: ()) -> Result<bool, RpcError> {
    let next = app.state::<DockHandle>().update(|dock| {
        dock.dock_open = !dock.dock_open;
    });
    Ok(next.dock_open)
}

async fn open_delete(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    if is_star_chat(arg.conv) {
        return Ok(());
    }
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.delete_conv = Some(arg.conv.to_string());
        local.delete_busy = false;
        local.delete_error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn close_delete(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.delete_busy {
            return Ok(());
        }
        local.delete_conv = None;
        local.delete_error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn open_report(app: App, arg: ChatReportOpenArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = local.report_close.take() {
            handle.abort();
        }
        local.report_target = Some(ChatReportTargetView {
            conv_id: arg.conv,
            name: arg.name,
            user_id: arg.user_id,
            seq_from: arg.seq_from,
            seq_to: arg.seq_to,
            phase: ChatReportPhase::Idle,
            error: None,
        });
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn close_report(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(handle) = local.report_close.take() {
            handle.abort();
        }
        local.report_target = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn people_query(app: App, arg: ChatPeopleQueryArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.people_query = arg.query.clone();
    }
    let key = people_list_key(&arg.query);
    ctrl.open_people_list(&app, key);
    if app.drawing() {
        ctrl.sync_people(&app);
    }
    Ok(())
}

async fn mute_hours(app: App, arg: ChatMuteHoursArg) -> Result<(), RpcError> {
    let until = now_ms().saturating_add(i64::from(arg.hours).saturating_mul(HOUR_MS));
    let chat = app.state::<Chat>();
    let patch = ConversationPatch {
        me: Some(MyPatch {
            mute: Some(Mute::Until { at: until }),
            notify: None,
            pinned: None,
            archived: None,
        }),
        ..ConversationPatch::default()
    };
    chat.runtime()
        .update(arg.conv, patch)
        .await
        .map_err(|e| RpcError::new("chat_failed", e.to_string()))?;
    chat.runtime().kick();
    Ok(())
}

async fn mark_read(app: App, arg: ChatConvArg) -> Result<(), RpcError> {
    let chat = app.state::<Chat>();
    let page = chat
        .runtime()
        .conversations(ListQuery {
            filter: ListFilter::All,
            cursor: None,
            limit: 200,
        })
        .await
        .map_err(|e| RpcError::new("chat_failed", e.to_string()))?;
    let seq = page
        .items
        .into_iter()
        .find(|item| item.id == arg.conv)
        .map(|item| item.last_seq)
        .unwrap_or(0);
    if seq > 0 {
        chat.runtime()
            .mark_read(arg.conv, seq)
            .await
            .map_err(|e| RpcError::new("chat_failed", e.to_string()))?;
    }
    Ok(())
}

async fn start_direct(app: App, arg: ChatDirectArg) -> Result<ConvId, RpcError> {
    let chat = app.state::<Chat>();
    let user_id = arg
        .user_id
        .rsplit(':')
        .next()
        .unwrap_or(&arg.user_id)
        .to_owned();
    let created = chat
        .runtime()
        .create(CreateConversation {
            kind: ConversationKind::Direct,
            members: vec![user_id],
            title: None,
        })
        .await
        .map_err(|e| RpcError::new("chat_failed", e.to_string()))?;
    Ok(created.id)
}

async fn join_invite(app: App, arg: ChatJoinArg) -> Result<ConvId, RpcError> {
    let chat = app.state::<Chat>();
    let joined = chat
        .runtime()
        .invite_join(&arg.token)
        .await
        .map_err(|e| RpcError::new("chat_failed", e.to_string()))?;
    Ok(joined.id)
}

async fn relogin_reopen(app: App, _: ()) -> Result<(), RpcError> {
    let link = app.state::<Link>();
    let provider = link.provider().view();
    if provider.mode.as_deref() == Some("relogin") && provider.phase != ProviderPhase::Idle {
        link.provider().reopen();
    } else {
        link.login().reopen();
    }
    Ok(())
}
