use sc_notify::SoundKind;

pub const MACOS_MESSAGE_SOUND: &str = "Tink";
pub const WINDOWS_DEFAULT_SOUND: &str = "ms-winsoundevent:Notification.Default";
pub const WINDOWS_MESSAGE_SOUND: &str = "ms-winsoundevent:Notification.IM";
pub const LINUX_MESSAGE_SOUND: &str = "message-new-instant";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacSound {
    Silent,
    Default,
    Named(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinuxSound {
    pub name: Option<&'static str>,
    pub suppress: bool,
}

pub const fn macos_sound(kind: SoundKind) -> MacSound {
    match kind {
        SoundKind::Silent => MacSound::Silent,
        SoundKind::Default => MacSound::Default,
        SoundKind::Message => MacSound::Named(MACOS_MESSAGE_SOUND),
    }
}

pub const fn windows_sound(kind: SoundKind) -> Option<&'static str> {
    match kind {
        SoundKind::Silent => None,
        SoundKind::Default => Some(WINDOWS_DEFAULT_SOUND),
        SoundKind::Message => Some(WINDOWS_MESSAGE_SOUND),
    }
}

pub const fn linux_sound(kind: SoundKind) -> LinuxSound {
    match kind {
        SoundKind::Silent => LinuxSound {
            name: None,
            suppress: true,
        },
        SoundKind::Default => LinuxSound {
            name: None,
            suppress: false,
        },
        SoundKind::Message => LinuxSound {
            name: Some(LINUX_MESSAGE_SOUND),
            suppress: false,
        },
    }
}
