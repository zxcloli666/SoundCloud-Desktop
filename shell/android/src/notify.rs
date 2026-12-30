use std::sync::Arc;

use scd_notify::{NotifyDriver, NotifyStatus, PreparedAlert, SoundKind};
use serde_json::json;

use crate::jni_bridge::JniBridge;

pub(crate) struct AndroidNotifyDriver {
    bridge: Arc<JniBridge>,
}

impl AndroidNotifyDriver {
    pub(crate) fn new(bridge: Arc<JniBridge>) -> Self {
        Self { bridge }
    }
}

impl NotifyDriver for AndroidNotifyDriver {
    fn show(&self, alert: &PreparedAlert) {
        let payload = json!({
            "id": alert.id,
            "title": alert.title,
            "body": alert.body,
            "group": alert.group.clone().unwrap_or_default(),
            "silent": matches!(alert.sound, SoundKind::Silent),
        });
        if let Err(error) = self.bridge.chat_notification(&payload.to_string()) {
            eprintln!("scd-android: notification failed: {error}");
        }
    }

    fn status(&self) -> NotifyStatus {
        NotifyStatus::Ready
    }
}
