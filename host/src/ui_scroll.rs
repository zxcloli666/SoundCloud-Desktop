use sc_app::{App, Builder, Slice};
use sc_rpc::RpcError;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;

pub const UI_SCROLL_KEY: &str = "ui.scroll";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct UiScroll {
    pub pathname: String,
    pub page_top: f64,
    pub list_top: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct UiScrollArgs {
    pub pathname: String,
    #[serde(default)]
    pub page_top: Option<f64>,
    #[serde(default)]
    pub list_top: Option<f64>,
}

#[derive(Clone)]
pub struct ScrollController {
    slice: Slice<UiScroll>,
}

impl ScrollController {
    pub(crate) fn current(&self) -> UiScroll {
        self.slice.get()
    }

    pub(crate) fn set_scroll(&self, args: UiScrollArgs) -> UiScroll {
        let pathname = normalize_pathname(&args.pathname);
        let current = self.slice.get();
        let same_route = current.pathname == pathname;
        let page_top = match args.page_top {
            Some(value) => clean_offset(value),
            None if same_route => current.page_top,
            None => 0.0,
        };
        let list_top = match args.list_top {
            Some(value) => clean_offset(value),
            None if same_route => current.list_top,
            None => 0.0,
        };
        let next = UiScroll {
            pathname,
            page_top,
            list_top,
        };
        set_if_changed(&self.slice, next.clone());
        next
    }

    pub(crate) fn reset_for_route(&self, pathname: &str) {
        let normalized = normalize_pathname(pathname);
        let current = self.slice.get();
        if current.pathname == normalized {
            return;
        }
        set_if_changed(
            &self.slice,
            UiScroll {
                pathname: normalized,
                page_top: 0.0,
                list_top: 0.0,
            },
        );
    }
}

pub fn register(app: &mut Builder) {
    let controller = ScrollController {
        slice: app.slice(UI_SCROLL_KEY, UiScroll::default()),
    };
    app.provide(controller);
    app.method("ui.set_scroll", set_scroll);
}

async fn set_scroll(app: App, args: UiScrollArgs) -> Result<UiScroll, RpcError> {
    let controller = app.state::<ScrollController>();
    if !app.window().get().visible {
        return Ok(controller.current());
    }
    Ok(controller.set_scroll(args))
}

pub(crate) fn normalize_pathname(raw: &str) -> String {
    let no_query = raw.split('?').next().unwrap_or("/");
    let no_hash = no_query.split('#').next().unwrap_or("/");
    let trimmed = no_hash.trim();
    if trimmed.is_empty() || trimmed == "/" || trimmed == "/index.html" {
        return "/".to_owned();
    }
    let clean = trimmed.trim_end_matches('/');
    if clean.is_empty() {
        "/".to_owned()
    } else if clean.starts_with('/') {
        clean.to_owned()
    } else {
        format!("/{clean}")
    }
}

fn clean_offset(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value.round()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pathname_normalization_strips_query_hash_and_trailing_slashes() {
        assert_eq!(normalize_pathname(""), "/");
        assert_eq!(normalize_pathname("/"), "/");
        assert_eq!(normalize_pathname("/index.html"), "/");
        assert_eq!(
            normalize_pathname("/library/likes/?foo=1#bar"),
            "/library/likes"
        );
        assert_eq!(normalize_pathname("settings///"), "/settings");
    }

    #[test]
    fn offsets_clamp_non_finite_and_negative_values() {
        assert_eq!(clean_offset(-12.5), 0.0);
        assert_eq!(clean_offset(f64::NAN), 0.0);
        assert_eq!(clean_offset(f64::INFINITY), 0.0);
        assert_eq!(clean_offset(412.6), 413.0);
    }
}
