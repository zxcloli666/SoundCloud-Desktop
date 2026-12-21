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
#[serde(rename_all = "snake_case")]
pub struct UserTagView {
    #[serde(alias = "user_urn")]
    pub user_urn: String,
    #[serde(default)]
    pub role: Option<TagRole>,
    #[serde(default, alias = "custom_label")]
    pub custom_label: Option<String>,
    #[serde(default)]
    pub gradient: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(default, alias = "active_tag_id")]
    pub active_tag_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UserTagsView {
    pub tags: BTreeMap<String, UserTagView>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct TagsFetchArgs {
    pub urns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UnlockedTagView {
    pub id: String,
    #[serde(alias = "user_urn")]
    pub user_urn: String,
    pub slug: String,
    pub label: String,
    #[serde(default)]
    pub gradient: Option<String>,
    #[serde(default)]
    pub style: Option<String>,
    #[serde(alias = "granted_at")]
    pub granted_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct MyTagsView {
    #[serde(default, alias = "active_tag_id")]
    pub active_tag_id: Option<String>,
    #[serde(default)]
    pub unlocked: Vec<UnlockedTagView>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct TagSetActiveArgs {
    pub tag_id: Option<String>,
}
