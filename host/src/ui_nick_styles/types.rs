use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_NICK_STYLES_KEY: &str = "ui.nick_styles";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NickStyleView {
    #[serde(alias = "user_urn")]
    pub user_urn: String,
    #[serde(default = "default_font_kind", alias = "font_kind")]
    pub font_kind: String,
    #[serde(default, alias = "font_id")]
    pub font_id: Option<String>,
    #[serde(default, alias = "font_url")]
    pub font_url: Option<String>,
    #[serde(default, alias = "gradient_colors")]
    pub gradient_colors: Vec<String>,
    #[serde(default = "default_angle", alias = "gradient_angle")]
    pub gradient_angle: i16,
    #[serde(default = "default_speed", alias = "gradient_speed")]
    pub gradient_speed: i16,
    #[serde(default, alias = "glow_color")]
    pub glow_color: Option<String>,
    #[serde(default, alias = "glow_intensity")]
    pub glow_intensity: i16,
}

fn default_font_kind() -> String {
    "default".to_owned()
}
fn default_angle() -> i16 {
    120
}
fn default_speed() -> i16 {
    4
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NickStylesView {
    pub styles: BTreeMap<String, NickStyleView>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NickStylesFetchArgs {
    pub urns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct NickStyleSaveArgs {
    pub font_kind: String,
    pub font_id: Option<String>,
    pub gradient_colors: Vec<String>,
    pub gradient_angle: i16,
    pub gradient_speed: i16,
    pub glow_color: Option<String>,
    pub glow_intensity: i16,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CustomFontMetaView {
    pub id: String,
    #[serde(alias = "owner_urn")]
    pub owner_urn: String,
    pub name: String,
    pub status: String,
    #[serde(default, alias = "reject_reason")]
    pub reject_reason: Option<String>,
    pub format: String,
    #[serde(alias = "size_bytes")]
    pub size_bytes: i32,
    #[serde(alias = "created_at")]
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CustomFontUploadArgs {
    pub name: String,
    pub data_base64: String,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct CustomFontDeleteArgs {
    pub id: String,
}
