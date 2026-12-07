use wayland_client::QueueHandle;
use wayland_client::protocol::{wl_buffer, wl_compositor, wl_surface};
use wayland_protocols_plasma::blur::client::{org_kde_kwin_blur, org_kde_kwin_blur_manager};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

use crate::dirty::{PixelRect, copy_rgba_to_bgra_rect, distinct_rects};
use crate::platform::linux_wayland_shm::{RegistryState, ShmSlot};
use crate::types::{SurfaceCapabilities, WindowMaterial};

pub(crate) fn copy_slot_damage(
    slot: &mut ShmSlot,
    same_slot: bool,
    prev_damage: Option<PixelRect>,
    rgba_premul: &[u8],
    width: u32,
    height: u32,
    curr: PixelRect,
) -> (wl_buffer::WlBuffer, usize) {
    let rects = if !slot.initialized {
        [Some(PixelRect::full(width, height)), None]
    } else if same_slot {
        [Some(curr), None]
    } else {
        distinct_rects(curr, prev_damage)
    };
    let stride = (width as usize) * 4;
    let mut bytes = 0usize;
    for r in rects.into_iter().flatten() {
        bytes += copy_rgba_to_bgra_rect(rgba_premul, width, &mut slot.mmap, stride, r);
    }
    slot.initialized = true;
    (slot.buffer.clone(), bytes)
}

pub(crate) fn create_overlay_layer_surface(
    layer_shell: &ZwlrLayerShellV1,
    comp: &wl_compositor::WlCompositor,
    qh: &QueueHandle<RegistryState>,
    width: u32,
    height: u32,
    pos_x: i32,
    pos_y: i32,
) -> (wl_surface::WlSurface, ZwlrLayerSurfaceV1) {
    let surf = comp.create_surface(qh, ());
    let ls = layer_shell.get_layer_surface(
        &surf,
        None,
        Layer::Overlay,
        "soundcloud-overlay".to_string(),
        qh,
        (),
    );
    ls.set_keyboard_interactivity(KeyboardInteractivity::None);
    ls.set_anchor(Anchor::Top | Anchor::Left);
    ls.set_size(width, height);
    ls.set_margin(pos_y, 0, 0, pos_x);
    ls.set_exclusive_zone(-1);
    surf.commit();
    (surf, ls)
}

pub(crate) fn apply_wayland_input_region(
    surface: &wl_surface::WlSurface,
    compositor: Option<&wl_compositor::WlCompositor>,
    qh: &QueueHandle<RegistryState>,
    click_through: bool,
) {
    if click_through {
        if let Some(comp) = compositor {
            let region = comp.create_region(qh, ());
            surface.set_input_region(Some(&region));
            region.destroy();
        }
    } else {
        surface.set_input_region(None);
    }
    surface.commit();
}

pub(crate) fn apply_wayland_blur(
    blur_slot: &mut Option<org_kde_kwin_blur::OrgKdeKwinBlur>,
    surface: &wl_surface::WlSurface,
    mgr: Option<&org_kde_kwin_blur_manager::OrgKdeKwinBlurManager>,
    qh: &QueueHandle<RegistryState>,
    material: WindowMaterial,
) {
    if let Some(prev) = blur_slot.take() {
        prev.release();
    }
    let want = matches!(material, WindowMaterial::KdeBlur | WindowMaterial::Auto);
    if want && let Some(m) = mgr {
        let blur = m.create(surface, qh, ());
        blur.commit();
        surface.commit();
        *blur_slot = Some(blur);
    }
}

pub(crate) fn wayland_capabilities(
    has_layer_shell: bool,
    has_kde_blur: bool,
    material: WindowMaterial,
) -> SurfaceCapabilities {
    let active_material =
        if has_kde_blur && matches!(material, WindowMaterial::KdeBlur | WindowMaterial::Auto) {
            WindowMaterial::KdeBlur
        } else {
            WindowMaterial::None
        };
    SurfaceCapabilities {
        backend: "linux-wayland-shm",
        pacer: "wayland-frame-callback",
        on_top_no_focus: has_layer_shell,
        click_through: true,
        active_material,
        on_top_unavailable_reason: if has_layer_shell {
            None
        } else {
            Some("compositor lacks zwlr_layer_shell_v1 (GNOME Wayland)".into())
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gnome_wayland_reports_on_top_unavailable() {
        let caps = wayland_capabilities(false, false, WindowMaterial::Auto);
        assert!(!caps.on_top_no_focus);
        assert_eq!(caps.active_material, WindowMaterial::None);
        assert!(caps.on_top_unavailable_reason.is_some());
    }

    #[test]
    fn kde_wayland_reports_layer_shell_and_blur() {
        let caps = wayland_capabilities(true, true, WindowMaterial::KdeBlur);
        assert!(caps.on_top_no_focus);
        assert_eq!(caps.active_material, WindowMaterial::KdeBlur);
        assert!(caps.on_top_unavailable_reason.is_none());
    }

    #[test]
    fn wlroots_wayland_reports_layer_shell_without_kde_blur() {
        let caps = wayland_capabilities(true, false, WindowMaterial::Auto);
        assert!(caps.on_top_no_focus);
        assert_eq!(caps.active_material, WindowMaterial::None);
    }
}
