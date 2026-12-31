use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
    DeleteObject, HBITMAP,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO};

const ICON_SIZE: i32 = 16;

pub(crate) struct ToolbarIcons {
    pub prev: HICON,
    pub play: HICON,
    pub pause: HICON,
    pub next: HICON,
}

unsafe impl Send for ToolbarIcons {}
unsafe impl Sync for ToolbarIcons {}

impl Drop for ToolbarIcons {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyIcon(self.prev);
            let _ = DestroyIcon(self.play);
            let _ = DestroyIcon(self.pause);
            let _ = DestroyIcon(self.next);
        }
    }
}

pub(crate) fn build_icons() -> Option<ToolbarIcons> {
    Some(ToolbarIcons {
        prev: create_glyph_icon(|x, y| {
            (x <= 3 && (3..=12).contains(&y))
                || ((5..=12).contains(&x) && (y - 8).abs() <= (x - 5) / 2)
        })?,
        play: create_glyph_icon(|x, y| (4..=12).contains(&x) && (y - 8).abs() <= (12 - x) / 2)?,
        pause: create_glyph_icon(|x, y| {
            (3..=12).contains(&y) && ((4..=6).contains(&x) || (9..=11).contains(&x))
        })?,
        next: create_glyph_icon(|x, y| {
            (x >= 12 && (3..=12).contains(&y))
                || ((3..=10).contains(&x) && (y - 8).abs() <= (10 - x) / 2)
        })?,
    })
}

fn create_glyph_icon(draw: impl Fn(i32, i32) -> bool) -> Option<HICON> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: ICON_SIZE,
            biHeight: -ICON_SIZE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    let color: HBITMAP =
        unsafe { CreateDIBSection(None, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) }.ok()?;
    if bits.is_null() {
        let _ = unsafe { DeleteObject(color.into()) };
        return None;
    }
    let pixels = unsafe {
        std::slice::from_raw_parts_mut(bits as *mut u32, (ICON_SIZE * ICON_SIZE) as usize)
    };
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            pixels[(y * ICON_SIZE + x) as usize] = if draw(x, y) { 0xFFFF_FFFF } else { 0 };
        }
    }
    let mask = unsafe { CreateBitmap(ICON_SIZE, ICON_SIZE, 1, 1, None) };
    let info = ICONINFO {
        fIcon: true.into(),
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
    let icon = unsafe { CreateIconIndirect(&info) }.ok();
    let _ = unsafe { DeleteObject(color.into()) };
    let _ = unsafe { DeleteObject(mask.into()) };
    icon
}
