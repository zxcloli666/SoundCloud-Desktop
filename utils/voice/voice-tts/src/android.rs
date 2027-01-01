use std::path::Path;

pub struct Kokoro;

pub struct Spoken {
    pub samples: Vec<f32>,
    pub sample_rate: i32,
    pub seconds_of_audio: f64,
    pub seconds_of_compute: f64,
}

impl Kokoro {
    pub fn open(_dir: &Path, _model: &str, _threads: i32) -> Option<Self> {
        None
    }

    pub fn speak(&self, _sentences: &[String], _sid: i32, _speed: f32) -> Option<Spoken> {
        None
    }
}
