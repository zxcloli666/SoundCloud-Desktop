use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum AppIcon {
    #[default]
    Ember,
    Mono,
    Glass,
    Dusk,
    Wave,
    Porcelain,
    Sakura,
    Vinyl,
    Aurora,
    Neon,
    Moon,
    Holo,
    Paper,
    Pixel,
    Jelly,
    Gold,
    Phones,
    Cat,
    Synthwave,
    Cassette,
    Classic,
}
