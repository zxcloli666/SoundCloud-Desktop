use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_USER_TAGS_KEY: &str = "ui.user_tags";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum TagRole {
    Developer,
    Moderator,
    Admin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UserTagView {
    #[serde(alias = "user_urn")]
    pub user_urn: String,
    #[serde(default)]
    pub role: Option<TagRole>,
    #[serde(default, alias = "custom_label")]
    pub custom_label: Option<String>,
    #[serde(default)]
    pub gradient: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TagGradientPreset {
    pub id: String,
    pub colors: [String; 2],
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UserTagsView {
    pub tags: BTreeMap<String, UserTagView>,
    pub presets: Vec<TagGradientPreset>,
    pub saving: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TagsFetchArgs {
    pub urns: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TagsSetMeArgs {
    pub label: String,
    pub gradient: String,
}

pub fn default_presets() -> Vec<TagGradientPreset> {
    vec![
        TagGradientPreset {
            id: "aurora".to_string(),
            colors: ["#38bdf8".to_string(), "#a855f7".to_string()],
        },
        TagGradientPreset {
            id: "sunset".to_string(),
            colors: ["#ff6b4a".to_string(), "#f59e0b".to_string()],
        },
        TagGradientPreset {
            id: "cyber".to_string(),
            colors: ["#06b6d4".to_string(), "#ec4899".to_string()],
        },
        TagGradientPreset {
            id: "neon".to_string(),
            colors: ["#22c55e".to_string(), "#14b8a6".to_string()],
        },
        TagGradientPreset {
            id: "flame".to_string(),
            colors: ["#ef4444".to_string(), "#f97316".to_string()],
        },
        TagGradientPreset {
            id: "ocean".to_string(),
            colors: ["#3b82f6".to_string(), "#06b6d4".to_string()],
        },
        TagGradientPreset {
            id: "royal".to_string(),
            colors: ["#8b5cf6".to_string(), "#ec4899".to_string()],
        },
        TagGradientPreset {
            id: "void".to_string(),
            colors: ["#64748b".to_string(), "#334155".to_string()],
        },
    ]
}
