#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::time::Instant;

use crate::types::LyricsAlignLoad;

pub const AUTO_CPU_CEILING: f32 = 35.0;
pub const AUTO_GPU_CEILING: f32 = 35.0;
pub const MID_RUN_OTHER_CPU_CEILING: f32 = 45.0;
pub const MID_RUN_GPU_CEILING: f32 = 50.0;

#[derive(Debug, Clone, Copy)]
pub struct RawLoad {
    pub cpu_percent: f32,
    pub other_cpu_percent: f32,
    pub gpu_percent: Option<f32>,
}

impl RawLoad {
    pub fn is_calm(self) -> bool {
        self.cpu_percent < AUTO_CPU_CEILING
            && self.gpu_percent.is_none_or(|gpu| gpu < AUTO_GPU_CEILING)
    }

    pub fn should_yield_mid_run(self) -> bool {
        self.other_cpu_percent > MID_RUN_OTHER_CPU_CEILING
            || self
                .gpu_percent
                .is_some_and(|gpu| gpu > MID_RUN_GPU_CEILING)
    }

    pub fn to_view(self) -> LyricsAlignLoad {
        LyricsAlignLoad {
            cpu_percent: self.cpu_percent.round().clamp(0.0, 100.0) as u8,
            gpu_percent: self.gpu_percent.map(|g| g.round().clamp(0.0, 100.0) as u8),
        }
    }
}

pub struct LoadProbe {
    #[cfg(target_os = "macos")]
    inner: macos::PlatformProbe,
    #[cfg(target_os = "linux")]
    inner: linux::PlatformProbe,
    #[cfg(windows)]
    inner: windows::PlatformProbe,
    last_self_cpu_secs: Option<f64>,
    last_self_at: Option<Instant>,
    cpus: f64,
}

impl Default for LoadProbe {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadProbe {
    pub fn new() -> Self {
        let cpus = std::thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1) as f64;
        Self {
            #[cfg(target_os = "macos")]
            inner: macos::PlatformProbe::new(),
            #[cfg(target_os = "linux")]
            inner: linux::PlatformProbe::new(),
            #[cfg(windows)]
            inner: windows::PlatformProbe::new(),
            last_self_cpu_secs: None,
            last_self_at: None,
            cpus,
        }
    }

    pub fn sample(&mut self) -> Option<RawLoad> {
        let self_pct = self.sample_self_cpu_percent();
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        let (cpu_percent, gpu_percent) = self.inner.sample()?;
        #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
        let (cpu_percent, gpu_percent): (f32, Option<f32>) = (0.0, None);
        let other_cpu_percent = (cpu_percent - self_pct).clamp(0.0, 100.0);
        Some(RawLoad {
            cpu_percent,
            other_cpu_percent,
            gpu_percent,
        })
    }

    fn sample_self_cpu_percent(&mut self) -> f32 {
        let now = Instant::now();
        let Some(cur) = self_cpu_seconds() else {
            return 0.0;
        };
        let pct = match (self.last_self_cpu_secs, self.last_self_at) {
            (Some(prev), Some(prev_at)) => {
                let wall = now.duration_since(prev_at).as_secs_f64();
                if wall > 0.05 && cur >= prev {
                    (((cur - prev) / (wall * self.cpus)) * 100.0).clamp(0.0, 100.0) as f32
                } else {
                    0.0
                }
            }
            _ => 0.0,
        };
        self.last_self_cpu_secs = Some(cur);
        self.last_self_at = Some(now);
        pct
    }
}

#[cfg(unix)]
fn self_cpu_seconds() -> Option<f64> {
    let mut ru = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, ru.as_mut_ptr()) };
    if rc != 0 {
        return None;
    }
    let ru = unsafe { ru.assume_init() };
    let user = ru.ru_utime.tv_sec as f64 + ru.ru_utime.tv_usec as f64 * 1e-6;
    let sys = ru.ru_stime.tv_sec as f64 + ru.ru_stime.tv_usec as f64 * 1e-6;
    Some(user + sys)
}

#[cfg(windows)]
fn self_cpu_seconds() -> Option<f64> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    let mut creation = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut exit = creation;
    let mut kernel = creation;
    let mut user = creation;
    let ok = unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &mut creation,
            &mut exit,
            &mut kernel,
            &mut user,
        )
    };
    if ok == 0 {
        return None;
    }
    let ticks = filetime_u64(kernel).saturating_add(filetime_u64(user));
    Some(ticks as f64 * 1e-7)
}

#[cfg(windows)]
fn filetime_u64(ft: windows_sys::Win32::Foundation::FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

#[cfg(not(any(unix, windows)))]
fn self_cpu_seconds() -> Option<f64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_collects_cpu_sample_after_warmup() {
        let mut probe = LoadProbe::new();
        let _ = probe.sample();
        std::thread::sleep(std::time::Duration::from_millis(80));
        let second = probe
            .sample()
            .expect("second sample returns CPU percentage");
        assert!((0.0..=100.0).contains(&second.cpu_percent));
        if let Some(gpu) = second.gpu_percent {
            assert!((0.0..=100.0).contains(&gpu));
        }
    }
}
