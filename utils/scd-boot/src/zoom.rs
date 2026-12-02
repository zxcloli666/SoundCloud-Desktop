use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const UI_SCALE_MIN: u16 = 80;
pub const UI_SCALE_MAX: u16 = 130;
pub const UI_SCALE_STEP: u16 = 10;
pub const UI_SCALE_DEFAULT: u16 = 100;
pub const WHEEL_NOTCH: f64 = 40.0;
pub const WHEEL_IDLE_MS: u64 = 220;
pub const BASE_ZOOM_DPR_THRESHOLD: f64 = 0.8;
pub const POPOVER_ZOOM_EPSILON: f64 = 0.02;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(deny_unknown_fields)]
pub struct ReportDprArgs {
    pub dpr: f64,
}

pub fn clamp_ui_scale(value: u16) -> u16 {
    let snapped = ((value + UI_SCALE_STEP / 2) / UI_SCALE_STEP) * UI_SCALE_STEP;
    snapped.clamp(UI_SCALE_MIN, UI_SCALE_MAX)
}

pub fn main_base_zoom(monitor_scale: f64, webview_dpr: f64) -> f64 {
    if monitor_scale.is_finite()
        && webview_dpr.is_finite()
        && monitor_scale > 1.0
        && webview_dpr > 0.0
        && webview_dpr < monitor_scale * BASE_ZOOM_DPR_THRESHOLD
    {
        monitor_scale / webview_dpr
    } else {
        1.0
    }
}

pub fn main_zoom(ui_scale: u16, monitor_scale: f64, webview_dpr: f64) -> f64 {
    main_base_zoom(monitor_scale, webview_dpr) * (f64::from(clamp_ui_scale(ui_scale)) / 100.0)
}

pub fn popover_zoom(monitor_scale: f64, webview_dpr: f64) -> Option<f64> {
    if !monitor_scale.is_finite()
        || !webview_dpr.is_finite()
        || monitor_scale <= 0.0
        || webview_dpr <= 0.0
    {
        return None;
    }
    let ratio = monitor_scale / webview_dpr;
    ((ratio - 1.0).abs() > POPOVER_ZOOM_EPSILON).then_some(ratio)
}
