use thiserror::Error;

#[derive(Debug, Error)]
pub enum PaintError {
    #[error("invalid render dimensions {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },
    #[error("invalid color: {0}")]
    InvalidColor(String),
    #[error("image decode failed: {0}")]
    ImageDecode(String),
    #[error("svg parse failed: {0}")]
    SvgParse(String),
    #[error("font load failed: {0}")]
    FontLoad(String),
    #[error("png encode failed: {0}")]
    PngEncode(String),
    #[error("render panicked: {0}")]
    RenderPanic(String),
}
