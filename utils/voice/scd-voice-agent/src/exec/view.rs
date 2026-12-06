#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

impl Repeat {
    pub fn name(self) -> &'static str {
        match self {
            Repeat::Off => "off",
            Repeat::One => "one",
            Repeat::All => "all",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Playing {
    pub urn: String,
    pub title: String,
    pub artist: String,
    pub duration: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SleepView {
    TrackEnd,
    EndsAt(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomView {
    pub host: bool,
    pub code: String,
    pub listeners: usize,
    pub open: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub track: Option<Playing>,
    pub queue: Vec<String>,
    pub up_next: Vec<Playing>,
    pub position: f64,
    pub playing: bool,
    pub volume: u32,
    pub muted_volume: u32,
    pub rate: f64,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub liked: bool,
    pub disliked: bool,
    pub superliked: bool,
    pub sleep: Option<SleepView>,
    pub effect: Option<String>,
    pub room: Option<RoomView>,
    pub app_language: String,
    pub page: String,
}

impl Default for View {
    fn default() -> Self {
        Self {
            track: None,
            queue: Vec::new(),
            up_next: Vec::new(),
            position: 0.0,
            playing: false,
            volume: 0,
            muted_volume: 0,
            rate: sc_player::RATE_DEFAULT,
            shuffle: false,
            repeat: Repeat::Off,
            liked: false,
            disliked: false,
            superliked: false,
            sleep: None,
            effect: None,
            room: None,
            app_language: "en".to_owned(),
            page: String::new(),
        }
    }
}

impl View {
    pub fn urn(&self) -> Option<&str> {
        self.track.as_ref().map(|track| track.urn.as_str())
    }

    pub fn same_track(&self, other: &View) -> bool {
        self.urn().is_some() && self.urn() == other.urn()
    }
}
