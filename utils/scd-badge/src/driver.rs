use sc_notify::BadgeState;

pub trait BadgeDriver: Send + Sync {
    fn apply(&self, state: BadgeState);

    fn attach_window(&self, _hwnd: isize) {}

    fn shutdown(&self) {}
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoopDriver;

impl BadgeDriver for NoopDriver {
    fn apply(&self, _state: BadgeState) {}
}
