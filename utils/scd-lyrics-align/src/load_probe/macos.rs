use std::ffi::CString;
use std::ptr;

use core_foundation::base::{CFAllocatorRef, CFType, TCFType};
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef, CFMutableDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use mach2::kern_return::KERN_SUCCESS;
use mach2::mach_init::mach_host_self;
use mach2::message::mach_msg_type_number_t;

const HOST_CPU_LOAD_INFO: i32 = 3;
const HOST_CPU_LOAD_INFO_COUNT: mach_msg_type_number_t = 4;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct HostCpuLoadInfo {
    cpu_ticks: [u32; 4],
}

unsafe extern "C" {
    fn host_statistics(
        host_priv: u32,
        flavor: i32,
        host_info_out: *mut i32,
        host_info_out_cnt: *mut mach_msg_type_number_t,
    ) -> i32;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const libc::c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingServices(
        main_port: u32,
        matching: CFDictionaryRef,
        existing: *mut u32,
    ) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IORegistryEntryCreateCFProperties(
        entry: u32,
        properties: *mut CFMutableDictionaryRef,
        allocator: CFAllocatorRef,
        options: u32,
    ) -> i32;
    fn IOObjectRelease(object: u32) -> i32;
}

pub struct PlatformProbe {
    prev_ticks: Option<[u32; 4]>,
}

impl PlatformProbe {
    pub fn new() -> Self {
        Self { prev_ticks: None }
    }

    pub fn sample(&mut self) -> Option<(f32, Option<f32>)> {
        let cur = read_cpu_ticks()?;
        let cpu = match self.prev_ticks {
            Some(prev) => {
                let d_user = cur[0].wrapping_sub(prev[0]) as f64;
                let d_sys = cur[1].wrapping_sub(prev[1]) as f64;
                let d_idle = cur[2].wrapping_sub(prev[2]) as f64;
                let d_nice = cur[3].wrapping_sub(prev[3]) as f64;
                let total = d_user + d_sys + d_idle + d_nice;
                if total > 0.0 {
                    Some((((d_user + d_sys + d_nice) / total) * 100.0).clamp(0.0, 100.0) as f32)
                } else {
                    Some(0.0)
                }
            }
            None => None,
        };
        self.prev_ticks = Some(cur);
        let cpu = cpu?;
        let gpu = read_gpu_percent();
        Some((cpu, gpu))
    }
}

fn read_cpu_ticks() -> Option<[u32; 4]> {
    let mut info = HostCpuLoadInfo::default();
    let mut count = HOST_CPU_LOAD_INFO_COUNT;
    let kr = unsafe {
        host_statistics(
            mach_host_self(),
            HOST_CPU_LOAD_INFO,
            (&mut info as *mut HostCpuLoadInfo).cast::<i32>(),
            &mut count,
        )
    };
    if kr != KERN_SUCCESS {
        return None;
    }
    Some(info.cpu_ticks)
}

fn read_gpu_percent() -> Option<f32> {
    let name = CString::new("IOAccelerator").ok()?;
    let matching = unsafe { IOServiceMatching(name.as_ptr()) };
    if matching.is_null() {
        return None;
    }
    let mut iterator: u32 = 0;
    let kr = unsafe { IOServiceGetMatchingServices(0, matching.cast(), &mut iterator) };
    if kr != KERN_SUCCESS || iterator == 0 {
        return None;
    }
    let mut max_util: Option<f32> = None;
    let perf_key = CFString::from_static_string("PerformanceStatistics");
    let keys = [
        CFString::from_static_string("Device Utilization %"),
        CFString::from_static_string("Renderer Utilization %"),
        CFString::from_static_string("Tiler Utilization %"),
    ];
    loop {
        let service = unsafe { IOIteratorNext(iterator) };
        if service == 0 {
            break;
        }
        let mut props_ref: CFMutableDictionaryRef = ptr::null_mut();
        let res =
            unsafe { IORegistryEntryCreateCFProperties(service, &mut props_ref, ptr::null(), 0) };
        unsafe { IOObjectRelease(service) };
        if res != KERN_SUCCESS || props_ref.is_null() {
            continue;
        }
        let props: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_create_rule(props_ref.cast()) };
        if let Some(stats_raw) = props.find(&perf_key)
            && let Some(stats_untyped) = stats_raw.downcast::<CFDictionary>()
        {
            let stats: CFDictionary<CFString, CFType> =
                unsafe { CFDictionary::wrap_under_get_rule(stats_untyped.as_concrete_TypeRef()) };
            for key in &keys {
                if let Some(val) = stats.find(key)
                    && let Some(num) = val.downcast::<CFNumber>()
                    && let Some(pct) = num.to_f64()
                {
                    let clamped = (pct as f32).clamp(0.0, 100.0);
                    max_util = Some(max_util.map_or(clamped, |cur| cur.max(clamped)));
                    break;
                }
            }
        }
    }
    unsafe { IOObjectRelease(iterator) };
    max_util
}
