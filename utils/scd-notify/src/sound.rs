use sc_notify::SoundKind;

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

pub const fn uses_custom_sound(kind: SoundKind) -> bool {
    !matches!(kind, SoundKind::Silent)
}

pub const fn macos_sound(_kind: SoundKind) -> MacSound {
    MacSound::Silent
}

pub const fn windows_sound(_kind: SoundKind) -> Option<&'static str> {
    None
}

pub const fn linux_sound(_kind: SoundKind) -> LinuxSound {
    LinuxSound {
        name: None,
        suppress: true,
    }
}
