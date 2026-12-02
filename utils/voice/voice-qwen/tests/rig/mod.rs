#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use voice_qwen::{CPU, Paths, Qwen, Request, Sampling, Sink};

pub const SAMPLING: Sampling = Sampling {
    temperature: 0.6,
    top_p: 0.9,
    sub_temperature: 0.6,
};

pub const PHRASE: usize = 12000;
pub const DEVICE: f32 = 0.5;
pub const PROCESSOR: f32 = 0.25;
pub const HOUR: u64 = 60 * 60;
pub const DAY: u64 = 24 * HOUR;
pub const HEALTHY: &str = "FAKE0 speaks\nCPU speaks";
pub const BROKEN: &str = "FAKE0 dies\nCPU speaks";

#[derive(Default)]
pub struct Heard {
    pub samples: Vec<f32>,
    pub again: usize,
    pub stop_at_once: bool,
}

impl Sink for Heard {
    fn audio(&mut self, samples: Vec<f32>) {
        self.samples.extend(samples);
    }

    fn wanted(&self) -> bool {
        !self.stop_at_once
    }

    fn again(&mut self) {
        self.again += 1;
    }
}

pub struct TempPaths {
    paths: Paths,
    dir: PathBuf,
}

impl std::ops::Deref for TempPaths {
    type Target = Paths;

    fn deref(&self) -> &Self::Target {
        &self.paths
    }
}

impl Drop for TempPaths {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub fn machine(name: &str, plan: &str) -> TempPaths {
    let dir = std::env::temp_dir().join(format!("voice-qwen-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let built = PathBuf::from(env!("CARGO_BIN_EXE_fake-qwen"));
    let program = dir.join(built.file_name().unwrap());
    place(&built, &program);
    fs::write(dir.join("plan"), plan).unwrap();
    let paths = Paths {
        program,
        talker: dir.join("plan"),
        codec: dir.join("plan"),
    };
    TempPaths { paths, dir }
}

#[cfg(unix)]
pub fn place(built: &Path, program: &Path) {
    std::os::unix::fs::symlink(built, program).unwrap();
}

#[cfg(not(unix))]
pub fn place(built: &Path, program: &Path) {
    if fs::hard_link(built, program).is_err() {
        fs::copy(built, program).unwrap();
    }
}

pub fn phrase() -> Request<'static> {
    Request {
        text: "Включаю.",
        speaker: "loli",
        lang: "auto",
        seed: 1,
        max_tokens: 100,
        sampling: SAMPLING,
    }
}

pub fn heard(qwen: &mut Qwen, paths: &Paths) -> Result<Heard, String> {
    let mut heard = Heard::default();
    qwen.say(paths, &phrase(), &mut heard)?;
    Ok(heard)
}

pub fn said(qwen: &mut Qwen, paths: &Paths) -> Result<Vec<f32>, String> {
    Ok(heard(qwen, paths)?.samples)
}

pub fn chosen(paths: &Paths) -> Option<String> {
    fs::read_to_string(paths.choice()).ok()
}

pub fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    since.as_secs()
}

pub fn stops(paths: &Paths) -> Option<(usize, u64)> {
    let chosen = chosen(paths)?;
    let mut words = chosen.split(' ');
    assert_eq!(words.next(), Some(CPU), "{chosen}");
    let times = words.next()?.parse().unwrap();
    let ago = now() - words.next()?.parse::<u64>().unwrap();
    Some((times, ago))
}

pub fn stopped(paths: &Paths, times: usize) -> bool {
    stops(paths).is_some_and(|(stops, ago)| stops == times && ago < HOUR)
}

pub fn remembered(name: &str, plan: &str, choice: String) -> TempPaths {
    let paths = machine(name, plan);
    fs::write(paths.choice(), choice).unwrap();
    paths
}

pub fn plan(paths: &Paths, plan: &str) {
    fs::write(&paths.talker, plan).unwrap();
}
