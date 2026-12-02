const LOLI: &[u8] = include_bytes!("../../assets/preview-loli.wav");
const MORIARTY: &[u8] = include_bytes!("../../assets/preview-moriarty.wav");
const HEART: &[u8] = include_bytes!("../../assets/preview-af-heart.wav");
const MICHAEL: &[u8] = include_bytes!("../../assets/preview-am-michael.wav");

pub fn clip(voice: &str) -> Option<&'static [u8]> {
    match voice {
        "loli" => Some(LOLI),
        "moriarty" => Some(MORIARTY),
        "af_heart" => Some(HEART),
        "am_michael" => Some(MICHAEL),
        _ => None,
    }
}
