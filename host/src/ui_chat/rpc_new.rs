use std::sync::PoisonError;

use sc_app::{App, Builder};
use sc_chat::{ConversationKind, CreateConversation};
use sc_chat_app::{Chat, ChatState, STATUS_KEY};
use sc_library::{Library, ListKey};
use sc_rpc::RpcError;

use super::ChatUiController;
use super::args::{ChatNewCreateArg, ChatNewToggleArg};
use super::build::{group_members_max, read_slice};
use super::build_devices::people_list_key;
use super::time::classify_chat_error;

impl ChatUiController {
    pub(crate) fn open_people_list(&self, app: &App, key: ListKey) {
        let key = key.normal();
        let prev = {
            let mut local = self.local.lock().unwrap_or_else(PoisonError::into_inner);
            if local.people_list.as_ref() == Some(&key) {
                return;
            }
            local.people_list.replace(key.clone())
        };
        let library = app.state::<Library>();
        library.open(key);
        if let Some(old) = prev {
            library.close(&old);
        }
    }

    pub(crate) fn close_people_list(&self, app: &App) {
        let prev = self
            .local
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .people_list
            .take();
        if let Some(old) = prev {
            app.state::<Library>().close(&old);
        }
    }
}

pub(crate) fn register_new_methods(app: &mut Builder) {
    app.method("ui.chat_open_new", open_new)
        .method("ui.chat_close_new", close_new)
        .method("ui.chat_new_toggle", new_toggle)
        .method("ui.chat_new_create", new_create)
        .method("ui.chat_new_saved", new_saved);
}

async fn open_new(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        local.new_chat_open = true;
        local.new_chat_session = local.new_chat_session.wrapping_add(1);
        local.new_chat_picked.clear();
        local.new_chat_busy = false;
        local.new_chat_error = None;
        local.people_query.clear();
    }
    let key = people_list_key("");
    ctrl.open_people_list(&app, key);
    if app.drawing() {
        ctrl.sync_modals(&app);
        ctrl.sync_people(&app);
    }
    Ok(())
}

async fn close_new(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.new_chat_busy {
            return Ok(());
        }
        local.new_chat_open = false;
        local.new_chat_picked.clear();
        local.new_chat_error = None;
    }
    ctrl.close_people_list(&app);
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn new_toggle(app: App, arg: ChatNewToggleArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>();
    let my_id = read_slice::<ChatState>(app.store(), STATUS_KEY).and_then(|s| s.user);
    let max = group_members_max(app.store()).saturating_sub(1) as usize;
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.new_chat_busy {
            return Ok(());
        }
        if my_id.as_deref() == Some(arg.user.id.as_str()) {
            return Ok(());
        }
        if let Some(pos) = local
            .new_chat_picked
            .iter()
            .position(|p| p.id == arg.user.id)
        {
            local.new_chat_picked.remove(pos);
        } else if local.new_chat_picked.len() < max {
            local.new_chat_picked.push(arg.user);
        }
        local.new_chat_error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    Ok(())
}

async fn finish_create(
    app: &App,
    ctrl: &ChatUiController,
    input: CreateConversation,
) -> Result<(), RpcError> {
    let res = app.state::<Chat>().runtime().create(input).await;
    match res {
        Ok(created) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.new_chat_open = false;
                local.new_chat_picked.clear();
                local.new_chat_busy = false;
                local.new_chat_error = None;
            }
            ctrl.close_people_list(app);
            if app.drawing() {
                ctrl.sync_modals(app);
            }
            ctrl.emit_open(Some(created.id));
        }
        Err(err) => {
            {
                let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
                local.new_chat_busy = false;
                local.new_chat_error = Some(classify_chat_error(&err.to_string()));
            }
            if app.drawing() {
                ctrl.sync_modals(app);
            }
        }
    }
    Ok(())
}

async fn new_create(app: App, arg: ChatNewCreateArg) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    let members: Vec<String> = {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.new_chat_busy || local.new_chat_picked.is_empty() {
            return Ok(());
        }
        local.new_chat_busy = true;
        local.new_chat_error = None;
        local.new_chat_picked.iter().map(|p| p.id.clone()).collect()
    };
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    let kind = if members.len() > 1 {
        ConversationKind::Group
    } else {
        ConversationKind::Direct
    };
    let title = if kind == ConversationKind::Group {
        arg.title
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
    } else {
        None
    };
    finish_create(
        &app,
        &ctrl,
        CreateConversation {
            kind,
            members,
            title,
        },
    )
    .await
}

async fn new_saved(app: App, _: ()) -> Result<(), RpcError> {
    let ctrl = app.state::<ChatUiController>().clone();
    {
        let mut local = ctrl.local.lock().unwrap_or_else(PoisonError::into_inner);
        if local.new_chat_busy {
            return Ok(());
        }
        local.new_chat_busy = true;
        local.new_chat_error = None;
    }
    if app.drawing() {
        ctrl.sync_modals(&app);
    }
    finish_create(
        &app,
        &ctrl,
        CreateConversation {
            kind: ConversationKind::Saved,
            members: Vec::new(),
            title: None,
        },
    )
    .await
}
