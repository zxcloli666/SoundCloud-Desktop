use std::ffi::c_void;

use scd_paint::Rect;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice,
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::DirectComposition::{
    DCompositionCreateDevice, IDCompositionDevice, IDCompositionSurface, IDCompositionTarget,
    IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM,
};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::core::Interface;

use crate::dirty::{PixelRect, copy_rgba_to_bgra_packed, logical_damage_to_pixels};
use crate::types::{PresentMode, SurfaceError};

pub(crate) struct DCompSeed {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    dcomp: IDCompositionDevice,
}

pub(crate) fn prepare_dcomp(present_mode: PresentMode) -> Option<DCompSeed> {
    if present_mode == PresentMode::Compatibility {
        return None;
    }
    let (device, context) = create_d3d11_device().ok()?;
    let dxgi_device: IDXGIDevice = device.cast().ok()?;
    let dcomp: IDCompositionDevice = unsafe { DCompositionCreateDevice(&dxgi_device).ok()? };
    Some(DCompSeed {
        device,
        context,
        dcomp,
    })
}

pub(crate) struct DCompPresenter {
    _device: ID3D11Device,
    context: ID3D11DeviceContext,
    dcomp: IDCompositionDevice,
    _target: IDCompositionTarget,
    visual: IDCompositionVisual,
    surface: IDCompositionSurface,
    width: u32,
    height: u32,
    full_needed: bool,
    scratch: Vec<u8>,
}

impl DCompPresenter {
    pub(crate) fn from_seed(
        seed: DCompSeed,
        hwnd: HWND,
        width: u32,
        height: u32,
    ) -> Result<Self, SurfaceError> {
        let w = width.max(1);
        let h = height.max(1);
        let DCompSeed {
            device,
            context,
            dcomp,
        } = seed;
        let target = unsafe {
            dcomp
                .CreateTargetForHwnd(hwnd, true)
                .map_err(|e| SurfaceError::Present(e.to_string()))?
        };
        let visual = unsafe {
            dcomp
                .CreateVisual()
                .map_err(|e| SurfaceError::Present(e.to_string()))?
        };
        let surface = create_dcomp_surface(&dcomp, w, h)?;
        unsafe {
            visual
                .SetContent(&surface)
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
            target
                .SetRoot(&visual)
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
            dcomp
                .Commit()
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
        }
        Ok(Self {
            _device: device,
            context,
            dcomp,
            _target: target,
            visual,
            surface,
            width: w,
            height: h,
            full_needed: true,
            scratch: Vec::new(),
        })
    }

    pub(crate) fn present(
        &mut self,
        rgba_premul: &[u8],
        width: u32,
        height: u32,
        scale: f64,
        damage: Option<Rect>,
    ) -> Result<usize, SurfaceError> {
        let expected = (width as usize) * (height as usize) * 4;
        if width == 0 || height == 0 || rgba_premul.len() < expected {
            return Err(SurfaceError::Present("invalid frame buffer".into()));
        }
        if self.width != width || self.height != height {
            self.surface = create_dcomp_surface(&self.dcomp, width, height)?;
            unsafe {
                self.visual
                    .SetContent(&self.surface)
                    .map_err(|e| SurfaceError::Present(e.to_string()))?;
            }
            self.width = width;
            self.height = height;
            self.full_needed = true;
        }

        let rect = if self.full_needed {
            PixelRect::full(width, height)
        } else {
            logical_damage_to_pixels(damage, width, height, scale)
        };
        let copied = copy_rgba_to_bgra_packed(rgba_premul, width, &mut self.scratch, rect);
        let update_rc = RECT {
            left: rect.x as i32,
            top: rect.y as i32,
            right: rect.right() as i32,
            bottom: rect.bottom() as i32,
        };
        let rect_opt = if self.full_needed {
            None
        } else {
            Some(&update_rc as *const RECT)
        };

        let mut offset = POINT::default();
        let tex: ID3D11Texture2D = unsafe {
            self.surface
                .BeginDraw(rect_opt, &mut offset)
                .map_err(|e| SurfaceError::Present(e.to_string()))?
        };
        let dst_box = D3D11_BOX {
            left: offset.x as u32,
            top: offset.y as u32,
            front: 0,
            right: (offset.x as u32).saturating_add(rect.width),
            bottom: (offset.y as u32).saturating_add(rect.height),
            back: 1,
        };
        unsafe {
            self.context.UpdateSubresource(
                &tex,
                0,
                Some(&dst_box),
                self.scratch.as_ptr().cast::<c_void>(),
                rect.width * 4,
                0,
            );
            drop(tex);
            self.surface
                .EndDraw()
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
            self.dcomp
                .Commit()
                .map_err(|e| SurfaceError::Present(e.to_string()))?;
        }
        self.full_needed = false;
        Ok(copied)
    }
}

fn create_dcomp_surface(
    dcomp: &IDCompositionDevice,
    width: u32,
    height: u32,
) -> Result<IDCompositionSurface, SurfaceError> {
    unsafe {
        dcomp
            .CreateSurface(
                width,
                height,
                DXGI_FORMAT_B8G8R8A8_UNORM,
                DXGI_ALPHA_MODE_PREMULTIPLIED,
            )
            .map_err(|e| SurfaceError::Present(e.to_string()))
    }
}

fn create_d3d11_device() -> Result<(ID3D11Device, ID3D11DeviceContext), SurfaceError> {
    for driver in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
        let mut device = None;
        let mut ctx = None;
        let res = unsafe {
            D3D11CreateDevice(
                None,
                driver,
                windows::Win32::Foundation::HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut ctx),
            )
        };
        if res.is_ok()
            && let (Some(d), Some(c)) = (device, ctx)
        {
            return Ok((d, c));
        }
    }
    Err(SurfaceError::Present("D3D11CreateDevice failed".into()))
}
