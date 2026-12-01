use crate::types::{PlaybackState, TrackMetadata};

pub trait MediaKeysDriver: Send + Sync {
    fn set_metadata(&self, metadata: &TrackMetadata);

    fn set_playback(&self, playback: PlaybackState);

    fn clear(&self);

    fn attach_window(&self, _hwnd: isize) {}

    fn periodic_position_sync(&self) -> bool {
        false
    }

    fn shutdown(&self) {
        self.clear();
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct NoopDriver;

impl MediaKeysDriver for NoopDriver {
    fn set_metadata(&self, _metadata: &TrackMetadata) {}

    fn set_playback(&self, _playback: PlaybackState) {}

    fn clear(&self) {}
}
