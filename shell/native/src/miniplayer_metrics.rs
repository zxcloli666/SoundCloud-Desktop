#[cfg(not(target_os = "windows"))]
use scd_miniplayer::MonitorRect;
use scd_miniplayer::{
    BACKDROP_BLUR_MIN_ALPHA, MiniPlayerGameLook, MiniPlayerMode, ThemeWindowMetrics,
};
use scd_surface::{WindowMaterial, WindowMode};
use scd_themes::mini_player::WindowMaterialSpec;

pub(crate) fn default_metrics(
    mode: MiniPlayerMode,
    look: MiniPlayerGameLook,
) -> ThemeWindowMetrics {
    if mode == MiniPlayerMode::Game && look == MiniPlayerGameLook::Compact {
        ThemeWindowMetrics {
            width: f64::from(scd_miniplayer::GAME_COMPACT_WIDTH),
            height: f64::from(scd_miniplayer::GAME_COMPACT_HEIGHT),
            corner_radius: f64::from(scd_miniplayer::GAME_COMPACT_RADIUS),
            bleed: [0.0; 4],
            material: None,
        }
    } else {
        ThemeWindowMetrics {
            width: f64::from(scd_miniplayer::NORMAL_WIDTH),
            height: f64::from(scd_miniplayer::NORMAL_HEIGHT),
            corner_radius: f64::from(scd_miniplayer::NORMAL_RADIUS),
            bleed: [0.0; 4],
            material: None,
        }
    }
}

pub(crate) fn surface_mode_for(mode: MiniPlayerMode) -> WindowMode {
    match mode {
        MiniPlayerMode::Normal => WindowMode::Normal,
        MiniPlayerMode::Game => WindowMode::OverlayNoFocus,
    }
}

pub(crate) fn surface_material_for(
    solid: bool,
    alpha: f32,
    override_mat: Option<WindowMaterialSpec>,
) -> WindowMaterial {
    if solid || alpha < BACKDROP_BLUR_MIN_ALPHA {
        return WindowMaterial::None;
    }
    match override_mat {
        Some(WindowMaterialSpec::None) => WindowMaterial::None,
        Some(WindowMaterialSpec::Acrylic) => WindowMaterial::Acrylic,
        Some(WindowMaterialSpec::Vibrancy) => WindowMaterial::Vibrancy,
        Some(WindowMaterialSpec::Auto) | None => {
            if cfg!(target_os = "macos") {
                WindowMaterial::Vibrancy
            } else if cfg!(target_os = "windows") {
                WindowMaterial::Acrylic
            } else {
                WindowMaterial::KdeBlur
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn monitor_scale_at(
    pt: scd_tray::Point,
    monitors: &[MonitorRect],
    fallback: f64,
) -> f64 {
    let x = f64::from(pt.x);
    let y = f64::from(pt.y);
    monitors
        .iter()
        .find(|m| {
            let s = m.screen;
            x >= s.x && x < s.x + s.width && y >= s.y && y < s.y + s.height
        })
        .or_else(|| monitors.iter().find(|m| m.is_primary))
        .or_else(|| monitors.first())
        .map(|m| m.screen.scale.max(1.0))
        .unwrap_or(fallback.max(1.0))
}

#[cfg(not(target_os = "windows"))]
pub(crate) fn logical_to_physical(
    lx: f64,
    ly: f64,
    monitors: &[MonitorRect],
    fallback_scale: f64,
) -> scd_tray::Point {
    let scale = monitors
        .iter()
        .find(|m| {
            let s = m.screen;
            let sc = s.scale.max(1.0);
            let rx = s.x / sc;
            let ry = s.y / sc;
            let rw = s.width / sc;
            let rh = s.height / sc;
            lx >= rx && lx < rx + rw && ly >= ry && ly < ry + rh
        })
        .map(|m| m.screen.scale.max(1.0))
        .unwrap_or(fallback_scale.max(1.0));
    scd_tray::Point {
        x: (lx * scale).round() as i32,
        y: (ly * scale).round() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_material_disables_blur_when_solid_or_below_threshold() {
        assert_eq!(surface_material_for(true, 0.8, None), WindowMaterial::None);
        assert_eq!(surface_material_for(false, 0.0, None), WindowMaterial::None);
        assert_eq!(
            surface_material_for(false, 0.15, Some(WindowMaterialSpec::Vibrancy)),
            WindowMaterial::None
        );
        assert_eq!(
            surface_material_for(false, BACKDROP_BLUR_MIN_ALPHA - 0.01, None),
            WindowMaterial::None
        );
        assert_ne!(
            surface_material_for(false, BACKDROP_BLUR_MIN_ALPHA, None),
            WindowMaterial::None
        );
        assert_eq!(
            surface_material_for(false, 0.55, Some(WindowMaterialSpec::None)),
            WindowMaterial::None
        );
    }
}
