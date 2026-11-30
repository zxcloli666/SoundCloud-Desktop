use image::RgbaImage;

pub trait IconDriver: Send + Sync {
    fn apply(&self, icon: Option<&RgbaImage>) -> Result<(), String>;

    fn attach_window(&self, _hwnd: isize) {}
}

pub struct NoopDriver;

impl IconDriver for NoopDriver {
    fn apply(&self, _icon: Option<&RgbaImage>) -> Result<(), String> {
        Ok(())
    }
}
