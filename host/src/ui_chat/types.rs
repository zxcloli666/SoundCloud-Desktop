use sc_chat::{ChatPhase, Device, KeyStorage, ListFilter, Millis, Tier, UserRef};
use sc_chat_app::ChatGate;
use sc_chat_runtime::{DeviceLimit, ResetPlan};
use sc_link::{LoginError, LoginPhase, LoginStage};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub use super::types_actions::{
    ChatAlertActionKind, ChatAlertOutcome, ChatCountdownView, ChatDeleteTargetView,
    ChatDeviceActionKind, ChatDeviceErrorCode, ChatErrorCode, ChatKeychainUiView, ChatModalsUiView,
    ChatNewChatUiView, ChatRelativeTime, ChatReportPhase, ChatReportTargetView, ChatRequestAction,
    ChatRowTimeKind, ChatRowTimeView, ChatSoonTimeView, ChatSpanPart, ChatSpanUnit,
    ChatToastsUiView,
};

pub const UI_CHAT_SHELL_KEY: &str = "ui.chat_shell";
pub const UI_CHAT_BADGE_KEY: &str = "ui.chat_badge";
pub const UI_CHAT_DOCK_KEY: &str = "ui.chat_dock";
pub const UI_CHAT_LIST_KEY: &str = "ui.chat_list";
pub const UI_CHAT_RELOGIN_KEY: &str = "ui.chat_relogin";
pub const UI_CHAT_DEVICES_KEY: &str = "ui.chat_devices";
pub const UI_CHAT_PEOPLE_KEY: &str = "ui.chat_people";
pub const UI_CHAT_MODALS_KEY: &str = "ui.chat_modals";
pub const UI_CHAT_TOASTS_KEY: &str = "ui.chat_toasts";
pub const UI_CHAT_TIME_FAMILY: &str = "ui_chat_time:";
pub const UI_CHAT_OPEN_EVENT: &str = "ui.chat_open";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ChatDesktopOs {
    Macos,
    Windows,
    #[default]
    Linux,
}

impl ChatDesktopOs {
    pub fn current() -> Self {
        match std::env::consts::OS {
            "macos" => Self::Macos,
            "windows" => Self::Windows,
            _ => Self::Linux,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatShellUiView {
    pub shown: bool,
    pub nav_visible: bool,
    pub settings_shown: bool,
    pub holds_local_store: bool,
    pub phase: ChatPhase,
    pub gate: ChatGate,
    pub user: Option<String>,
    pub device: Option<String>,
    pub tier: Option<Tier>,
    pub online: bool,
    pub send_paused: bool,
    pub key_storage: KeyStorage,
    pub reset_plan: ResetPlan,
    pub device_limit: Option<DeviceLimit>,
    pub device_limit_soon: Option<ChatSoonTimeView>,
    pub checking: bool,
    pub os: ChatDesktopOs,
    pub group_members_max: u32,
    pub text_max: u32,
    pub media_enabled: bool,
    pub public_id: Option<String>,
    pub room_code: Option<String>,
    pub room_title: Option<String>,
    pub room_conv_id: Option<String>,
    pub room_unread: u32,
    #[ts(type = "number")]
    pub storage_used: u64,
    #[ts(type = "number")]
    pub storage_quota: u64,
    pub storage_full: bool,
    pub news_busy_item: Option<String>,
    pub news_busy_action: Option<String>,
}

impl Default for ChatShellUiView {
    fn default() -> Self {
        Self {
            shown: false,
            nav_visible: false,
            settings_shown: false,
            holds_local_store: false,
            phase: ChatPhase::Off,
            gate: ChatGate::Off,
            user: None,
            device: None,
            tier: None,
            online: false,
            send_paused: false,
            key_storage: KeyStorage::Os,
            reset_plan: ResetPlan::InPlace,
            device_limit: None,
            device_limit_soon: None,
            checking: false,
            os: ChatDesktopOs::current(),
            group_members_max: 200,
            text_max: 4096,
            media_enabled: false,
            public_id: None,
            room_code: None,
            room_title: None,
            room_conv_id: None,
            room_unread: 0,
            storage_used: 0,
            storage_quota: 0,
            storage_full: false,
            news_busy_item: None,
            news_busy_action: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatBadgeUiView {
    pub count: u32,
    pub mention: bool,
    pub unread: u32,
    pub requests: u32,
    pub label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDockUiView {
    pub hotkey: String,
    pub default_hotkey: String,
    pub dock_open: bool,
    pub dock_width: u32,
    pub tabs: Vec<String>,
    pub active: String,
    pub owner: Option<String>,
}

impl Default for ChatDockUiView {
    fn default() -> Self {
        let base = scd_chat::DockLayout::default();
        Self {
            hotkey: base.hotkey.clone(),
            default_hotkey: base.hotkey,
            dock_open: base.dock_open,
            dock_width: base.dock_width,
            tabs: Vec::new(),
            active: base.active,
            owner: base.owner,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatListUiView {
    pub filter: ListFilter,
    pub ids: Vec<String>,
    pub more: bool,
    pub loading: bool,
    pub requests: Vec<String>,
    pub busy_requests: Vec<String>,
    pub public_id: Option<String>,
    pub news_visible: bool,
}

impl Default for ChatListUiView {
    fn default() -> Self {
        Self {
            filter: ListFilter::All,
            ids: Vec::new(),
            more: false,
            loading: false,
            requests: Vec::new(),
            busy_requests: Vec::new(),
            public_id: None,
            news_visible: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatReloginUiView {
    pub phase: LoginPhase,
    pub stage: Option<LoginStage>,
    pub url: Option<String>,
    pub error: Option<LoginError>,
    pub browser_failed: bool,
    pub callback_slow: bool,
    pub sealed: bool,
    pub provider: Option<String>,
    pub keychain: ChatKeychainUiView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ChatDeviceHint {
    TooYoung,
    OlderThanMe,
    NeedOlder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeviceRowView {
    pub device: Device,
    pub waiting: bool,
    pub opens_at: Millis,
    pub progress_milli: u16,
    pub seen: ChatRelativeTime,
    pub confirm_hint: Option<ChatDeviceHint>,
    pub remove_hint: Option<ChatDeviceHint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatConfirmerView {
    pub id: String,
    pub name: String,
    pub platform: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatHistoryBannerView {
    pub unlocks_at: Millis,
    pub alone: bool,
    pub confirmers: Vec<ChatConfirmerView>,
    pub countdown: ChatCountdownView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDeviceAlertView {
    pub device: Device,
    pub queued: u32,
    pub opens_at: Millis,
    pub waiting: bool,
    pub progress_milli: u16,
    pub added: ChatRelativeTime,
    pub countdown: Option<ChatCountdownView>,
    pub busy: Option<ChatDeviceActionKind>,
    pub outcome: Option<ChatAlertOutcome>,
    pub error: Option<ChatDeviceErrorCode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatDevicesUiView {
    pub loaded: bool,
    pub load_failed: bool,
    pub devices: Vec<ChatDeviceRowView>,
    pub active_count: u32,
    pub max_devices: u32,
    pub young: Option<ChatCountdownView>,
    pub history_locked: Option<ChatHistoryBannerView>,
    pub alert: Option<ChatDeviceAlertView>,
    pub busy_device: Option<String>,
    pub busy_kind: Option<ChatDeviceActionKind>,
    pub action_error: Option<ChatDeviceErrorCode>,
}

impl Default for ChatDevicesUiView {
    fn default() -> Self {
        Self {
            loaded: false,
            load_failed: false,
            devices: Vec::new(),
            active_count: 0,
            max_devices: 10,
            young: None,
            history_locked: None,
            alert: None,
            busy_device: None,
            busy_kind: None,
            action_error: None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct ChatPeopleUiView {
    pub query: String,
    pub searching: bool,
    pub loading: bool,
    pub items: Vec<UserRef>,
}
