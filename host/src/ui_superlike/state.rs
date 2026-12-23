use sc_app::Slice;

use super::SuperlikeLimitView;

#[derive(Default)]
pub(super) struct LimitState {
    pub(super) session: u64,
    pub(super) wanted_urn: Option<String>,
    pub(super) busy_urn: Option<String>,
    pub(super) list_open: bool,
    pub(super) slice: Option<Slice<SuperlikeLimitView>>,
}

impl LimitState {
    pub(super) fn open(&mut self, urn: String) {
        self.session = self.session.wrapping_add(1);
        self.wanted_urn = Some(urn);
        self.busy_urn = None;
    }

    pub(super) fn finish(&mut self, session: Option<u64>, close: bool) -> bool {
        if self.wanted_urn.is_none() || session.is_some_and(|id| id != self.session) {
            return false;
        }
        self.busy_urn = None;
        if close {
            self.wanted_urn = None;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::LimitState;

    #[test]
    fn old_pick_cannot_close_or_unlock_a_reopened_dialog() {
        let mut state = LimitState::default();
        state.open("track".into());
        let old = state.session;
        assert!(state.finish(None, true));
        assert!(!state.finish(Some(old), false));
        state.open("track".into());
        state.busy_urn = Some("source".into());
        assert!(!state.finish(Some(old), false));
        assert!(!state.finish(Some(old), true));
        assert_eq!(state.busy_urn.as_deref(), Some("source"));
        assert!(state.finish(Some(state.session), true));
        assert!(state.wanted_urn.is_none());
    }
}
