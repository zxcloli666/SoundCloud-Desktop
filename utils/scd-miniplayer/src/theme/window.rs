use scd_themes::mini_player::{
    BleedEdges, MiniPlayerTheme, SceneStateOverride, WindowMaterialSpec, WindowShape, WindowSpec,
};

use crate::model::{MiniPlayerMode, MiniPlayerModel};
use crate::slot_style::ThemeWindowMetrics;
use crate::slots::{
    GAME_COMPACT_HEIGHT, GAME_COMPACT_RADIUS, GAME_COMPACT_WIDTH, LayoutVariant, NORMAL_HEIGHT,
    NORMAL_RADIUS, NORMAL_WIDTH,
};

pub fn register_theme_assets(
    cache: &mut scd_paint::ImageCache,
    theme: &scd_themes::LoadedMiniPlayerTheme,
    prefix: &str,
) -> Vec<String> {
    let mut keys = Vec::with_capacity(theme.assets.len());
    for (name, bytes) in &theme.assets {
        let key = format!("{prefix}{name}");
        let res = if name.ends_with(".svg") {
            cache.insert_svg(&key, bytes)
        } else {
            cache.insert_encoded(&key, bytes)
        };
        if let Err(err) = res {
            tracing::warn!(asset = %name, %err, "mini-player theme asset decode failed");
        } else {
            keys.push(key);
        }
    }
    keys
}

pub fn resolve_window_metrics(
    model: &MiniPlayerModel,
    theme: Option<&MiniPlayerTheme>,
) -> ThemeWindowMetrics {
    let variant = model.layout_variant();
    let (mut w, mut h, mut r) = default_dims(variant);
    let mut bleed = BleedEdges::default();
    let mut material = None;

    if let Some(t) = theme {
        let apply_base_size = variant != LayoutVariant::GameCompact;
        apply_window_dims(
            &t.window,
            apply_base_size,
            &mut w,
            &mut h,
            &mut r,
            &mut bleed,
            &mut material,
        );
        for st in matching_states(t, model) {
            if let Some(win) = &st.window {
                apply_window_dims(win, true, &mut w, &mut h, &mut r, &mut bleed, &mut material);
            }
        }
    }
    let total_w = w + bleed.left + bleed.right;
    let total_h = h + bleed.top + bleed.bottom;
    ThemeWindowMetrics {
        width: f64::from(total_w),
        height: f64::from(total_h),
        corner_radius: f64::from(r),
        bleed: [
            f64::from(bleed.top),
            f64::from(bleed.right),
            f64::from(bleed.bottom),
            f64::from(bleed.left),
        ],
        material,
    }
}

pub(crate) fn default_dims(variant: LayoutVariant) -> (f32, f32, f32) {
    match variant {
        LayoutVariant::Normal | LayoutVariant::GameFull => {
            (NORMAL_WIDTH, NORMAL_HEIGHT, NORMAL_RADIUS)
        }
        LayoutVariant::GameCompact => {
            (GAME_COMPACT_WIDTH, GAME_COMPACT_HEIGHT, GAME_COMPACT_RADIUS)
        }
    }
}

pub(crate) fn apply_window_dims(
    win: &WindowSpec,
    apply_size: bool,
    w: &mut f32,
    h: &mut f32,
    r: &mut f32,
    bleed: &mut BleedEdges,
    material: &mut Option<WindowMaterialSpec>,
) {
    if apply_size {
        if let Some(width) = win.width {
            *w = width;
        }
        if let Some(height) = win.height {
            *h = height;
        }
    }
    if let Some(b) = &win.bleed {
        *bleed = b.edges();
    }
    if let Some(m) = win.material {
        *material = Some(m);
    }
    if let Some(shape) = &win.shape {
        *r = match shape {
            WindowShape::Rect | WindowShape::Path { .. } => 0.0,
            WindowShape::Pill => (*h).min(*w) * 0.5,
            WindowShape::RoundedRect { radius } => radius.max_radius(),
        };
    }
}

pub(crate) fn matching_states<'a>(
    theme: &'a MiniPlayerTheme,
    model: &MiniPlayerModel,
) -> Vec<&'a SceneStateOverride> {
    let mut out = Vec::new();
    let playing = model.logged_in && model.track.as_ref().is_some_and(|t| t.playing);
    if playing {
        if let Some(s) = &theme.states.playing {
            out.push(s);
        }
    } else if let Some(s) = &theme.states.paused {
        out.push(s);
    }
    if model.mode == MiniPlayerMode::Game {
        if let Some(s) = &theme.states.game {
            out.push(s);
        }
        match model.layout_variant() {
            LayoutVariant::GameCompact => {
                if let Some(s) = &theme.states.game_compact {
                    out.push(s);
                }
            }
            LayoutVariant::GameFull => {
                if let Some(s) = &theme.states.game_full {
                    out.push(s);
                }
            }
            LayoutVariant::Normal => {}
        }
    }
    if model.click_through
        && let Some(s) = &theme.states.click_through
    {
        out.push(s);
    }
    out
}
