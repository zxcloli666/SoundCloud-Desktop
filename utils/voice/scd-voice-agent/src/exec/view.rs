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

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Playing {
    pub urn: String,
    pub title: String,
    pub artist: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct View {
    pub track: Option<Playing>,
    pub queue: Vec<String>,
    pub position: f64,
    pub playing: bool,
    pub volume: u32,
    pub muted_volume: u32,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub liked: bool,
}

impl View {
    pub fn urn(&self) -> Option<&str> {
        self.track.as_ref().map(|track| track.urn.as_str())
    }

    pub fn same_track(&self, other: &View) -> bool {
        self.urn().is_some() && self.urn() == other.urn()
    }
}
