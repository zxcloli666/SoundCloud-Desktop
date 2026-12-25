use std::collections::HashMap;
use std::ptr;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows_sys::Win32::System::Threading::GetSystemTimes;

const ERROR_SUCCESS: u32 = 0;

pub struct PlatformProbe {
    prev_cpu: Option<(u64, u64, u64)>,
    gpu: Option<PdhGpu>,
}

struct PdhGpu {
    query: PDH_HQUERY,
    counter: PDH_HCOUNTER,
    primed: bool,
}

impl Drop for PdhGpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

unsafe impl Send for PdhGpu {}

impl PlatformProbe {
    pub fn new() -> Self {
        Self {
            prev_cpu: None,
            gpu: PdhGpu::open(),
        }
    }

    pub fn sample(&mut self) -> Option<(f32, Option<f32>)> {
        let cur = read_system_times()?;
        let cpu = match self.prev_cpu {
            Some((p_idle, p_kernel, p_user)) => {
                let d_idle = cur.0.saturating_sub(p_idle) as f64;
                let d_kernel = cur.1.saturating_sub(p_kernel) as f64;
                let d_user = cur.2.saturating_sub(p_user) as f64;
                let total = d_kernel + d_user;
                if total > 0.0 {
                    let busy = (d_kernel - d_idle).max(0.0) + d_user;
                    Some(((busy / total) * 100.0).clamp(0.0, 100.0) as f32)
                } else {
                    Some(0.0)
                }
            }
            None => None,
        };
        self.prev_cpu = Some(cur);
        let gpu = self.gpu.as_mut().and_then(PdhGpu::sample);
        Some((cpu?, gpu))
    }
}

fn read_system_times() -> Option<(u64, u64, u64)> {
    let mut idle = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let mut kernel = idle;
    let mut user = idle;
    let ok = unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) };
    if ok == 0 {
        return None;
    }
    Some((ft(idle), ft(kernel), ft(user)))
}

fn ft(v: FILETIME) -> u64 {
    ((v.dwHighDateTime as u64) << 32) | (v.dwLowDateTime as u64)
}

impl PdhGpu {
    fn open() -> Option<Self> {
        let mut query: PDH_HQUERY = ptr::null_mut();
        let status = unsafe { PdhOpenQueryW(ptr::null(), 0, &mut query) };
        if status != ERROR_SUCCESS {
            return None;
        }
        let path: Vec<u16> = "\\GPU Engine(*)\\Utilization Percentage\0"
            .encode_utf16()
            .collect();
        let mut counter: PDH_HCOUNTER = ptr::null_mut();
        let status = unsafe { PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) };
        if status != ERROR_SUCCESS {
            unsafe { PdhCloseQuery(query) };
            return None;
        }
        let mut this = Self {
            query,
            counter,
            primed: false,
        };
        let _ = this.sample();
        Some(this)
    }

    fn sample(&mut self) -> Option<f32> {
        let status = unsafe { PdhCollectQueryData(self.query) };
        if status != ERROR_SUCCESS {
            return None;
        }
        if !self.primed {
            self.primed = true;
            return None;
        }
        let mut buf_size = 0u32;
        let mut count = 0u32;
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut count,
                ptr::null_mut(),
            )
        };
        if status != PDH_MORE_DATA || buf_size == 0 || count == 0 {
            return None;
        }
        let mut raw = vec![0u64; (buf_size as usize).div_ceil(8)];
        let items = raw.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                self.counter,
                PDH_FMT_DOUBLE,
                &mut buf_size,
                &mut count,
                items,
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        let mut per_engine: HashMap<String, f64> = HashMap::new();
        for idx in 0..count as usize {
            let item = unsafe { &*items.add(idx) };
            if item.FmtValue.CStatus != ERROR_SUCCESS {
                continue;
            }
            let val = unsafe { item.FmtValue.Anonymous.doubleValue };
            if !val.is_finite() || val < 0.0 {
                continue;
            }
            let key = engine_group_key(item.szName.cast_const());
            *per_engine.entry(key).or_insert(0.0) += val;
        }
        per_engine
            .into_values()
            .fold(None, |acc: Option<f64>, v| {
                Some(acc.map_or(v, |cur| cur.max(v)))
            })
            .map(|v| (v as f32).clamp(0.0, 100.0))
    }
}

fn engine_group_key(name: *const u16) -> String {
    if name.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    unsafe {
        while *name.add(len) != 0 && len < 256 {
            len += 1;
        }
    }
    let slice = unsafe { std::slice::from_raw_parts(name, len) };
    let text = String::from_utf16_lossy(slice);
    if let Some(pos) = text.find("luid_") {
        return text[pos..].to_owned();
    }
    text
}
