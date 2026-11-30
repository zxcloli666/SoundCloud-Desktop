use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const TRACK_COLUMN_MIN: u16 = 40;
pub const TRACK_COLUMN_MAX: u16 = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum TrackColumnId {
    Plays,
    Likes,
    Size,
    Time,
}

impl TrackColumnId {
    const ALL: [TrackColumnId; 4] = [Self::Plays, Self::Likes, Self::Size, Self::Time];
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default)]
pub struct TrackColumns {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub plays: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub likes: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub size: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub time: Option<u16>,
}

impl TrackColumns {
    fn slot(&mut self, id: TrackColumnId) -> &mut Option<u16> {
        match id {
            TrackColumnId::Plays => &mut self.plays,
            TrackColumnId::Likes => &mut self.likes,
            TrackColumnId::Size => &mut self.size,
            TrackColumnId::Time => &mut self.time,
        }
    }

    pub fn set(&mut self, id: TrackColumnId, width: Option<f64>) {
        *self.slot(id) = width.filter(|w| w.is_finite()).map(clamp_width);
    }

    pub fn clamp(&mut self) {
        for id in TrackColumnId::ALL {
            let slot = self.slot(id);
            *slot = slot.map(|w| clamp_width(f64::from(w)));
        }
    }
}

fn clamp_width(width: f64) -> u16 {
    width
        .round()
        .clamp(f64::from(TRACK_COLUMN_MIN), f64::from(TRACK_COLUMN_MAX)) as u16
}
