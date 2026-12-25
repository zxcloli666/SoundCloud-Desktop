use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::fs;
use std::path::Path;
use std::ptr;

#[repr(C)]
struct NvmlUtilization {
    gpu: c_uint,
    memory: c_uint,
}

type NvmlInit = unsafe extern "C" fn() -> c_int;
type NvmlShutdown = unsafe extern "C" fn() -> c_int;
type NvmlDeviceGetCount = unsafe extern "C" fn(*mut c_uint) -> c_int;
type NvmlDeviceGetHandleByIndex = unsafe extern "C" fn(c_uint, *mut *mut c_void) -> c_int;
type NvmlDeviceGetUtilizationRates =
    unsafe extern "C" fn(*mut c_void, *mut NvmlUtilization) -> c_int;

struct Nvml {
    lib: *mut c_void,
    shutdown: NvmlShutdown,
    get_count: NvmlDeviceGetCount,
    get_handle: NvmlDeviceGetHandleByIndex,
    get_util: NvmlDeviceGetUtilizationRates,
}

unsafe impl Send for Nvml {}

impl Drop for Nvml {
    fn drop(&mut self) {
        unsafe {
            let _ = (self.shutdown)();
            libc::dlclose(self.lib);
        }
    }
}

impl Nvml {
    fn open() -> Option<Self> {
        let lib_name = CStr::from_bytes_with_nul(b"libnvidia-ml.so.1\0").ok()?;
        let lib = unsafe { libc::dlopen(lib_name.as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL) };
        if lib.is_null() {
            return None;
        }
        unsafe {
            let init = load_sym::<NvmlInit>(lib, b"nvmlInit_v2\0")
                .or_else(|| load_sym::<NvmlInit>(lib, b"nvmlInit\0"));
            let shutdown = load_sym::<NvmlShutdown>(lib, b"nvmlShutdown\0");
            let get_count = load_sym::<NvmlDeviceGetCount>(lib, b"nvmlDeviceGetCount_v2\0")
                .or_else(|| load_sym::<NvmlDeviceGetCount>(lib, b"nvmlDeviceGetCount\0"));
            let get_handle =
                load_sym::<NvmlDeviceGetHandleByIndex>(lib, b"nvmlDeviceGetHandleByIndex_v2\0")
                    .or_else(|| {
                        load_sym::<NvmlDeviceGetHandleByIndex>(lib, b"nvmlDeviceGetHandleByIndex\0")
                    });
            let get_util =
                load_sym::<NvmlDeviceGetUtilizationRates>(lib, b"nvmlDeviceGetUtilizationRates\0");
            let (Some(init), Some(shutdown), Some(get_count), Some(get_handle), Some(get_util)) =
                (init, shutdown, get_count, get_handle, get_util)
            else {
                libc::dlclose(lib);
                return None;
            };
            if init() != 0 {
                libc::dlclose(lib);
                return None;
            }
            Some(Self {
                lib,
                shutdown,
                get_count,
                get_handle,
                get_util,
            })
        }
    }

    fn max_gpu_percent(&self) -> Option<f32> {
        let mut count: c_uint = 0;
        if unsafe { (self.get_count)(&mut count) } != 0 || count == 0 {
            return None;
        }
        let mut best: Option<f32> = None;
        for idx in 0..count {
            let mut handle: *mut c_void = ptr::null_mut();
            if unsafe { (self.get_handle)(idx, &mut handle) } != 0 || handle.is_null() {
                continue;
            }
            let mut util = NvmlUtilization { gpu: 0, memory: 0 };
            if unsafe { (self.get_util)(handle, &mut util) } == 0 {
                let pct = (util.gpu as f32).clamp(0.0, 100.0);
                best = Some(best.map_or(pct, |cur| cur.max(pct)));
            }
        }
        best
    }
}

unsafe fn load_sym<T>(lib: *mut c_void, name: &[u8]) -> Option<T> {
    let ptr = unsafe { libc::dlsym(lib, name.as_ptr().cast::<c_char>()) };
    if ptr.is_null() {
        return None;
    }
    Some(unsafe { std::mem::transmute_copy(&ptr) })
}

pub struct PlatformProbe {
    prev_cpu: Option<(u64, u64)>,
    nvml: Option<Nvml>,
    flatpak: bool,
}

impl PlatformProbe {
    pub fn new() -> Self {
        let flatpak = Path::new("/.flatpak-info").exists();
        let nvml = if flatpak { None } else { Nvml::open() };
        Self {
            prev_cpu: None,
            nvml,
            flatpak,
        }
    }

    pub fn sample(&mut self) -> Option<(f32, Option<f32>)> {
        let cur = read_proc_stat()?;
        let cpu = match self.prev_cpu {
            Some((prev_busy, prev_total)) => {
                let d_busy = cur.0.saturating_sub(prev_busy) as f64;
                let d_total = cur.1.saturating_sub(prev_total) as f64;
                if d_total > 0.0 {
                    Some(((d_busy / d_total) * 100.0).clamp(0.0, 100.0) as f32)
                } else {
                    Some(0.0)
                }
            }
            None => None,
        };
        self.prev_cpu = Some(cur);
        let cpu = cpu?;
        let gpu = if self.flatpak {
            None
        } else {
            read_gpu_percent(self.nvml.as_ref())
        };
        Some((cpu, gpu))
    }
}

fn read_proc_stat() -> Option<(u64, u64)> {
    let raw = fs::read_to_string("/proc/stat").ok()?;
    let line = raw.lines().next()?;
    let nums: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|p| p.parse::<u64>().ok())
        .collect();
    if nums.len() < 4 {
        return None;
    }
    let idle = nums[3].saturating_add(nums.get(4).copied().unwrap_or(0));
    let total: u64 = nums.iter().copied().sum();
    Some((total.saturating_sub(idle), total))
}

fn read_gpu_percent(nvml: Option<&Nvml>) -> Option<f32> {
    let mut best = nvml.and_then(Nvml::max_gpu_percent);
    if let Ok(entries) = fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if !name.starts_with("card") || name.contains('-') {
                continue;
            }
            let busy_path = entry.path().join("device/gpu_busy_percent");
            if let Ok(raw) = fs::read_to_string(busy_path)
                && let Ok(val) = raw.trim().parse::<f32>()
            {
                let clamped = val.clamp(0.0, 100.0);
                best = Some(best.map_or(clamped, |cur| cur.max(clamped)));
            }
        }
    }
    best
}
