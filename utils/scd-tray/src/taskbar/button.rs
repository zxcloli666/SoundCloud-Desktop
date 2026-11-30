use crate::action::TrayAction;
use crate::labels::TrayLabels;

use super::glyph::Glyph;

pub const TIP_LENGTH: usize = 260;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Previous,
    PlayPause,
    Next,
}

impl Button {
    pub const ALL: [Self; 3] = [Self::Previous, Self::PlayPause, Self::Next];

    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|button| button.id() == id)
    }

    pub fn id(self) -> u32 {
        match self {
            Self::Previous => 1,
            Self::PlayPause => 2,
            Self::Next => 3,
        }
    }

    pub fn action(self) -> TrayAction {
        match self {
            Self::Previous => TrayAction::Previous,
            Self::PlayPause => TrayAction::PlayPause,
            Self::Next => TrayAction::Next,
        }
    }

    pub fn glyph(self, playing: bool) -> Glyph {
        match self {
            Self::Previous => Glyph::Previous,
            Self::PlayPause if playing => Glyph::Pause,
            Self::PlayPause => Glyph::Play,
            Self::Next => Glyph::Next,
        }
    }

    pub fn tip(self, labels: &TrayLabels, has_track: bool, playing: bool) -> [u16; TIP_LENGTH] {
        let label = match self {
            Self::Previous => labels.prev.as_str(),
            Self::PlayPause => labels.play_pause_for(has_track, playing),
            Self::Next => labels.next.as_str(),
        };
        let mut tip = [0; TIP_LENGTH];
        for (slot, unit) in tip
            .iter_mut()
            .zip(label.encode_utf16().take(TIP_LENGTH - 1))
        {
            *slot = unit;
        }
        tip
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_lead_back_to_their_buttons() {
        for button in Button::ALL {
            assert_eq!(Button::from_id(button.id()), Some(button));
        }
        assert_eq!(Button::from_id(0), None);
        assert_eq!(Button::from_id(4), None);
    }

    #[test]
    fn buttons_send_the_tray_actions() {
        assert_eq!(
            Button::ALL.map(Button::action),
            [
                TrayAction::Previous,
                TrayAction::PlayPause,
                TrayAction::Next
            ]
        );
    }

    #[test]
    fn the_middle_glyph_follows_the_player() {
        assert_eq!(Button::PlayPause.glyph(false), Glyph::Play);
        assert_eq!(Button::PlayPause.glyph(true), Glyph::Pause);
        assert_eq!(Button::Previous.glyph(true), Glyph::Previous);
        assert_eq!(Button::Next.glyph(true), Glyph::Next);
    }

    #[test]
    fn tips_are_terminated_and_follow_playback_state() {
        let labels = TrayLabels {
            prev: "Назад".into(),
            next: "x".repeat(400),
            ..TrayLabels::default()
        };
        let prev_tip = Button::Previous.tip(&labels, true, false);
        assert_eq!(String::from_utf16_lossy(&prev_tip[..5]), "Назад");
        assert_eq!(prev_tip[5], 0);
        assert_eq!(Button::Next.tip(&labels, true, false)[TIP_LENGTH - 1], 0);

        let paused_tip = Button::PlayPause.tip(&labels, true, false);
        assert_eq!(String::from_utf16_lossy(&paused_tip[..4]), "Play");
        let playing_tip = Button::PlayPause.tip(&labels, true, true);
        assert_eq!(String::from_utf16_lossy(&playing_tip[..5]), "Pause");
        let idle_tip = Button::PlayPause.tip(&labels, false, false);
        assert_eq!(String::from_utf16_lossy(&idle_tip[..12]), "Play / Pause");
    }
}
