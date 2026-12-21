use sc_app::Store;
use scd_settings::LayoutScope;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::layouts::build_layouts_view;
use super::types::LayoutResetGroup;

pub const UI_LAYOUT_MENU_KEY: &str = "ui.layout_menu";

const TWO_COLUMN_MIN: usize = 9;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LayoutMenuEntryView {
    pub id: String,
    pub hidden: bool,
    pub locked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct LayoutMenuView {
    pub open: bool,
    pub scope: Option<LayoutScope>,
    pub entries: Vec<LayoutMenuEntryView>,
    pub pristine: bool,
    pub reset_group: Option<LayoutResetGroup>,
    pub two_columns: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct LayoutMenuOpenArgs {
    pub scope: LayoutScope,
}

pub(crate) fn reset_group_of(scope: LayoutScope) -> LayoutResetGroup {
    match scope {
        LayoutScope::Sidebar | LayoutScope::Quick => LayoutResetGroup::Sidebar,
        LayoutScope::Library => LayoutResetGroup::Library,
        LayoutScope::Home | LayoutScope::Stations => LayoutResetGroup::Home,
        LayoutScope::Player => LayoutResetGroup::Player,
        LayoutScope::Deck => LayoutResetGroup::Deck,
    }
}

pub(crate) fn build_layout_menu_view(store: &Store, scope: Option<LayoutScope>) -> LayoutMenuView {
    let Some(scope) = scope else {
        return LayoutMenuView::default();
    };
    let layouts = build_layouts_view(store);
    let entries: Vec<LayoutMenuEntryView> = match scope {
        LayoutScope::Player => layouts
            .player
            .entries
            .into_iter()
            .map(|e| LayoutMenuEntryView {
                id: e.id,
                hidden: e.hidden,
                locked: false,
            })
            .collect(),
        LayoutScope::Deck => layouts
            .deck
            .entries
            .into_iter()
            .map(|e| LayoutMenuEntryView {
                id: e.id,
                hidden: e.hidden,
                locked: false,
            })
            .collect(),
        LayoutScope::Sidebar => map_items(layouts.sidebar),
        LayoutScope::Quick => map_items(layouts.quick),
        LayoutScope::Library => map_items(layouts.library),
        LayoutScope::Home => map_items(layouts.home),
        LayoutScope::Stations => map_items(layouts.stations),
    };
    let reset_group = reset_group_of(scope);
    let pristine = match reset_group {
        LayoutResetGroup::Sidebar => layouts.sidebar_default,
        LayoutResetGroup::Library => layouts.library_default,
        LayoutResetGroup::Home => layouts.home_default,
        LayoutResetGroup::Player => layouts.player_default,
        LayoutResetGroup::Deck => layouts.deck_default,
    };
    let two_columns = entries.len() >= TWO_COLUMN_MIN;
    LayoutMenuView {
        open: true,
        scope: Some(scope),
        entries,
        pristine,
        reset_group: Some(reset_group),
        two_columns,
    }
}

fn map_items(items: Vec<super::types::LayoutItemView>) -> Vec<LayoutMenuEntryView> {
    items
        .into_iter()
        .map(|e| LayoutMenuEntryView {
            id: e.id,
            hidden: e.hidden,
            locked: e.locked,
        })
        .collect()
}
