use sc_app::{App, Builder, Slice, Store};
use scd_boot::{RENDER_MODE_KEY, RenderModeState};
use scd_settings::PerfMode;
use scd_themes::LOOK_KEY;
use scd_themes::look::LookSlice;
use serde::{Deserialize, Serialize};
use tokio::task::AbortHandle;
use ts_rs::TS;

use crate::ui_collection::helpers::set_if_changed;
use crate::ui_gate::{Batch, run_projection};

pub const UI_PERF_KEY: &str = "ui.perf";

const CRATE_LAYERS_LIGHT: u8 = 1;
const CRATE_LAYERS_MEDIUM: u8 = 3;
const CRATE_LAYERS_BEAUTY: u8 = 5;
const AUTH_RATIO_LIGHT: f64 = 0.0;
const AUTH_RATIO_MEDIUM: f64 = 0.5;
const AUTH_RATIO_BEAUTY: f64 = 1.0;
const TRAY_OPACITY_LIGHT: f64 = 0.92;
pub(crate) const TRAY_OPACITY_DEFAULT: f64 = 0.55;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PerfView {
    pub perf_mode: PerfMode,
    pub software: bool,
    pub light: bool,
    pub glow: bool,
    pub blur_scale: f64,
    pub crate_max_layers: u8,
    pub auth_star_ratio: f64,
    pub tray_stock_opacity: f64,
}

impl Default for PerfView {
    fn default() -> Self {
        perf_from(PerfMode::Beauty, false)
    }
}

pub fn perf_from(perf_mode: PerfMode, software: bool) -> PerfView {
    let light = perf_mode == PerfMode::Light || software;
    let glow = perf_mode == PerfMode::Beauty && !software;
    let (blur_scale, crate_max_layers, auth_star_ratio) = if light {
        (0.0, CRATE_LAYERS_LIGHT, AUTH_RATIO_LIGHT)
    } else if perf_mode == PerfMode::Medium {
        (0.5, CRATE_LAYERS_MEDIUM, AUTH_RATIO_MEDIUM)
    } else {
        (1.0, CRATE_LAYERS_BEAUTY, AUTH_RATIO_BEAUTY)
    };
    let tray_stock_opacity = if light {
        TRAY_OPACITY_LIGHT
    } else {
        TRAY_OPACITY_DEFAULT
    };
    PerfView {
        perf_mode,
        software,
        light,
        glow,
        blur_scale,
        crate_max_layers,
        auth_star_ratio,
        tray_stock_opacity,
    }
}

pub fn compute_perf(store: &Store) -> PerfView {
    let perf_mode = store
        .get(LOOK_KEY)
        .and_then(|s| serde_json::from_value::<LookSlice>((*s.value).clone()).ok())
        .map(|l| l.perf_mode)
        .unwrap_or(PerfMode::Beauty);
    let software = store
        .get(RENDER_MODE_KEY)
        .and_then(|s| serde_json::from_value::<RenderModeState>((*s.value).clone()).ok())
        .is_some_and(|r| r.software_rendering || r.safe_render);
    perf_from(perf_mode, software)
}

pub fn register(app: &mut Builder) -> Slice<PerfView> {
    let initial = compute_perf(app.store());
    app.slice(UI_PERF_KEY, initial)
}

pub fn bind(app: &App, slice: Slice<PerfView>) -> AbortHandle {
    let store = app.store().clone();
    let drawing = app.watch_drawing();
    set_if_changed(&slice, compute_perf(&store));
    app.runtime()
        .spawn(async move {
            run_projection(store.clone(), drawing, move |batch| {
                let hit = match &batch {
                    Batch::All => true,
                    Batch::Keys(keys) => keys.iter().any(|k| k == LOOK_KEY || k == RENDER_MODE_KEY),
                };
                if hit {
                    set_if_changed(&slice, compute_perf(&store));
                }
            })
            .await;
        })
        .abort_handle()
}
