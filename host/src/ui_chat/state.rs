use std::collections::BTreeSet;

use sc_chat::{Device, UserRef};
use sc_library::ListKey;
use tokio::task::AbortHandle;

use super::types::{
    ChatAlertOutcome, ChatDeviceActionKind, ChatDeviceErrorCode, ChatErrorCode, ChatKeychainUiView,
    ChatReportTargetView,
};

#[derive(Default)]
pub(crate) struct AlertLocalState {
    pub device_id: Option<String>,
    pub device: Option<Device>,
    pub busy: Option<ChatDeviceActionKind>,
    pub outcome: Option<ChatAlertOutcome>,
    pub error: Option<ChatDeviceErrorCode>,
    pub auto_close: Option<AbortHandle>,
}

impl AlertLocalState {
    pub(crate) fn clear(&mut self) {
        if let Some(h) = self.auto_close.take() {
            h.abort();
        }
        self.device_id = None;
        self.device = None;
        self.busy = None;
        self.outcome = None;
        self.error = None;
    }
}

#[derive(Default)]
pub(crate) struct LocalState {
    pub new_chat_open: bool,
    pub new_chat_session: u32,
    pub new_chat_picked: Vec<UserRef>,
    pub new_chat_busy: bool,
    pub new_chat_error: Option<ChatErrorCode>,
    pub delete_conv: Option<String>,
    pub delete_busy: bool,
    pub delete_error: Option<ChatErrorCode>,
    pub report_target: Option<ChatReportTargetView>,
    pub report_close: Option<AbortHandle>,
    pub people_query: String,
    pub people_list: Option<ListKey>,
    pub keychain: ChatKeychainUiView,
    pub devices_mounted: bool,
    pub devices_load_failed: bool,
    pub devices_busy_id: Option<String>,
    pub devices_busy_kind: Option<ChatDeviceActionKind>,
    pub devices_error: Option<ChatDeviceErrorCode>,
    pub alert: AlertLocalState,
    pub toast_reply_conv: Option<String>,
    pub toast_reply_busy: bool,
    pub toast_reply_error: Option<ChatErrorCode>,
    pub news_busy_item: Option<String>,
    pub news_busy_action: Option<String>,
    pub busy_requests: BTreeSet<String>,
}
