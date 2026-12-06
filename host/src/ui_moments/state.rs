use sc_library::ListKey;
use tokio::task::AbortHandle;

#[derive(Default)]
pub(crate) struct MomentsState {
    pub mounted: bool,
    pub start_urn: Option<String>,
    pub opened: Option<ListKey>,
    pub index: usize,
    pub direction: i8,
    pub played_urn: Option<String>,
    pub handed_urn: Option<String>,
    pub failed_urn: Option<String>,
    pub waveform_for: Option<String>,
    pub waveform_bars: Vec<f32>,
    pub play_task: Option<AbortHandle>,
    pub wave_task: Option<AbortHandle>,
    pub fail_task: Option<AbortHandle>,
}

impl MomentsState {
    pub(crate) fn reset_cursor(&mut self) {
        self.index = 0;
        self.direction = 0;
        self.played_urn = None;
        self.handed_urn = None;
        self.failed_urn = None;
        abort_opt(&mut self.play_task);
        abort_opt(&mut self.fail_task);
    }
}

pub(crate) fn replace_task(slot: &mut Option<AbortHandle>, next: AbortHandle) {
    if let Some(prev) = slot.replace(next) {
        prev.abort();
    }
}

pub(crate) fn abort_opt(slot: &mut Option<AbortHandle>) {
    if let Some(h) = slot.take() {
        h.abort();
    }
}
