use std::sync::Arc;

use sc_notify::{Alert, SoundKind};

pub type ClickCallback = Arc<dyn Fn(&str) + Send + Sync>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyStatus {
    Ready,
    NotDetermined,
    Denied,
    Disabled,
    Unavailable(String),
}

impl NotifyStatus {
    pub fn is_available(&self) -> bool {
        matches!(self, Self::Ready | Self::NotDetermined)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedAlert {
    pub id: String,
    pub title: String,
    pub body: String,
    pub sound: SoundKind,
    pub group: Option<String>,
}

impl PreparedAlert {
    pub fn from_alert(alert: Alert, fallback_title: &str) -> Self {
        let title = alert
            .title
            .filter(|text| !text.is_empty())
            .unwrap_or_else(|| fallback_title.to_owned());
        Self {
            id: alert.id,
            title,
            body: alert.body,
            sound: alert.sound,
            group: alert.group.filter(|group| !group.is_empty()),
        }
    }
}

pub trait NotifyDriver: Send + Sync {
    fn show(&self, alert: &PreparedAlert);

    fn status(&self) -> NotifyStatus {
        NotifyStatus::Ready
    }

    fn shutdown(&self) {}
}

pub struct NoopDriver {
    status: NotifyStatus,
}

impl NoopDriver {
    pub fn disabled() -> Self {
        Self {
            status: NotifyStatus::Disabled,
        }
    }

    #[cfg(not(target_os = "linux"))]
    #[allow(dead_code)]
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            status: NotifyStatus::Unavailable(reason.into()),
        }
    }
}

impl NotifyDriver for NoopDriver {
    fn show(&self, _alert: &PreparedAlert) {}

    fn status(&self) -> NotifyStatus {
        self.status.clone()
    }
}
