use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::ids::VoiceModelId;

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceGpuBackend {
    Metal,
    Cuda,
    Vulkan,
    Cpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceModelFit {
    Ideal,
    Fits,
    Tight,
    CpuOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceHardwareInfo {
    #[serde(alias = "gpuName")]
    pub gpu_name: Option<String>,
    #[ts(type = "number")]
    #[serde(alias = "vramBytes")]
    pub vram_bytes: u64,
    #[ts(type = "number")]
    #[serde(alias = "ramBytes")]
    pub ram_bytes: u64,
    #[serde(alias = "unifiedMemory")]
    pub unified_memory: bool,
    pub backend: VoiceGpuBackend,
    #[serde(alias = "recommendedQwen")]
    pub recommended_qwen: VoiceModelId,
}

impl Default for VoiceHardwareInfo {
    fn default() -> Self {
        Self {
            gpu_name: None,
            vram_bytes: 0,
            ram_bytes: 0,
            unified_memory: false,
            backend: VoiceGpuBackend::Cpu,
            recommended_qwen: VoiceModelId::QwenLlm2b,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceQwenSpec {
    pub id: VoiceModelId,
    pub tier: &'static str,
    pub params: &'static str,
    pub size_bytes: u64,
    pub min_vram_bytes: u64,
    pub quality: u8,
}

pub const QWEN_CATALOG: [VoiceQwenSpec; 4] = [
    VoiceQwenSpec {
        id: VoiceModelId::QwenLlm2b,
        tier: "2b",
        params: "2B",
        size_bytes: 1_280_835_840,
        min_vram_bytes: 2 * GIB,
        quality: 2,
    },
    VoiceQwenSpec {
        id: VoiceModelId::QwenLlm4b,
        tier: "4b",
        params: "4B",
        size_bytes: 2_740_937_888,
        min_vram_bytes: 5 * GIB,
        quality: 3,
    },
    VoiceQwenSpec {
        id: VoiceModelId::QwenLlm9b,
        tier: "9b",
        params: "9B",
        size_bytes: 5_680_522_464,
        min_vram_bytes: 9 * GIB,
        quality: 4,
    },
    VoiceQwenSpec {
        id: VoiceModelId::QwenLlm27b,
        tier: "27b",
        params: "27B",
        size_bytes: 16_740_812_704,
        min_vram_bytes: 20 * GIB,
        quality: 5,
    },
];

pub fn qwen_spec(id: VoiceModelId) -> Option<&'static VoiceQwenSpec> {
    QWEN_CATALOG.iter().find(|spec| spec.id == id)
}

static HARDWARE: OnceLock<VoiceHardwareInfo> = OnceLock::new();

pub fn cached_hardware() -> Option<&'static VoiceHardwareInfo> {
    HARDWARE.get()
}

pub fn detect_hardware() -> &'static VoiceHardwareInfo {
    HARDWARE.get_or_init(probe_hardware)
}

pub fn recommend_qwen(hw: &VoiceHardwareInfo) -> VoiceModelId {
    if hw.backend == VoiceGpuBackend::Cpu || hw.vram_bytes < 6 * GIB {
        VoiceModelId::QwenLlm2b
    } else if hw.vram_bytes >= 22 * GIB {
        VoiceModelId::QwenLlm27b
    } else if hw.vram_bytes >= 10 * GIB {
        VoiceModelId::QwenLlm9b
    } else {
        VoiceModelId::QwenLlm4b
    }
}

pub fn fit_for(spec: &VoiceQwenSpec, hw: &VoiceHardwareInfo) -> VoiceModelFit {
    if hw.backend == VoiceGpuBackend::Cpu || hw.vram_bytes == 0 {
        return VoiceModelFit::CpuOnly;
    }
    let ideal = spec.min_vram_bytes.saturating_mul(13) / 10;
    let tight = spec.min_vram_bytes.saturating_mul(7) / 10;
    if hw.vram_bytes >= ideal {
        VoiceModelFit::Ideal
    } else if hw.vram_bytes >= spec.min_vram_bytes {
        VoiceModelFit::Fits
    } else if hw.vram_bytes >= tight {
        VoiceModelFit::Tight
    } else {
        VoiceModelFit::CpuOnly
    }
}

fn probe_hardware() -> VoiceHardwareInfo {
    let mut info = probe_platform();
    info.recommended_qwen = recommend_qwen(&info);
    info
}

#[cfg(target_os = "macos")]
fn probe_platform() -> VoiceHardwareInfo {
    let ram_bytes = sysctl_u64("hw.memsize").unwrap_or(0);
    let arm64 = sysctl_u64("sysctl.optional.arm64")
        .or_else(|| sysctl_u64("hw.optional.arm64"))
        .unwrap_or(0)
        == 1;
    let brand = sysctl_string("machdep.cpu.brand_string");
    if arm64 {
        VoiceHardwareInfo {
            gpu_name: brand,
            vram_bytes: ram_bytes.saturating_mul(65) / 100,
            ram_bytes,
            unified_memory: true,
            backend: VoiceGpuBackend::Metal,
            recommended_qwen: VoiceModelId::QwenLlm4b,
        }
    } else {
        VoiceHardwareInfo {
            gpu_name: brand,
            vram_bytes: 0,
            ram_bytes,
            unified_memory: false,
            backend: VoiceGpuBackend::Cpu,
            recommended_qwen: VoiceModelId::QwenLlm2b,
        }
    }
}

#[cfg(target_os = "macos")]
fn sysctl_u64(name: &str) -> Option<u64> {
    let out = std::process::Command::new("sysctl")
        .args(["-n", name])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

#[cfg(target_os = "macos")]
fn sysctl_string(name: &str) -> Option<String> {
    let out = std::process::Command::new("sysctl")
        .args(["-n", name])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

#[cfg(target_os = "linux")]
fn probe_platform() -> VoiceHardwareInfo {
    let ram_bytes = linux_mem_total().unwrap_or(0);
    if let Some((name, vram)) = linux_nvidia() {
        return VoiceHardwareInfo {
            gpu_name: Some(name),
            vram_bytes: vram,
            ram_bytes,
            unified_memory: false,
            backend: VoiceGpuBackend::Cuda,
            recommended_qwen: VoiceModelId::QwenLlm4b,
        };
    }
    if let Some(vram) = linux_drm_vram() {
        return VoiceHardwareInfo {
            gpu_name: None,
            vram_bytes: vram,
            ram_bytes,
            unified_memory: false,
            backend: VoiceGpuBackend::Vulkan,
            recommended_qwen: VoiceModelId::QwenLlm4b,
        };
    }
    VoiceHardwareInfo {
        gpu_name: None,
        vram_bytes: 0,
        ram_bytes,
        unified_memory: false,
        backend: VoiceGpuBackend::Cpu,
        recommended_qwen: VoiceModelId::QwenLlm2b,
    }
}

#[cfg(target_os = "linux")]
fn linux_mem_total() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/meminfo").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn linux_nvidia() -> Option<(String, u64)> {
    let out = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut best: Option<(String, u64)> = None;
    for line in text.lines() {
        let Some((name, mb_str)) = line.rsplit_once(',') else {
            continue;
        };
        let Ok(mb) = mb_str.trim().parse::<u64>() else {
            continue;
        };
        let bytes = mb.saturating_mul(MIB);
        if best.as_ref().is_none_or(|(_, prev)| bytes > *prev) {
            best = Some((name.trim().to_owned(), bytes));
        }
    }
    best
}

#[cfg(target_os = "linux")]
fn linux_drm_vram() -> Option<u64> {
    let entries = std::fs::read_dir("/sys/class/drm").ok()?;
    let mut best = 0u64;
    for entry in entries.flatten() {
        let path = entry.path().join("device/mem_info_vram_total");
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(bytes) = raw.trim().parse::<u64>()
        {
            best = best.max(bytes);
        }
    }
    (best > 0).then_some(best)
}

#[cfg(target_os = "windows")]
fn probe_platform() -> VoiceHardwareInfo {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ram_bytes = windows_ram_bytes().unwrap_or(0);
    let gpu = windows_gpu_info(CREATE_NO_WINDOW);
    match gpu {
        Some((name, vram)) if vram > 0 => {
            let backend = if name.to_ascii_lowercase().contains("nvidia") {
                VoiceGpuBackend::Cuda
            } else {
                VoiceGpuBackend::Vulkan
            };
            VoiceHardwareInfo {
                gpu_name: Some(name),
                vram_bytes: vram,
                ram_bytes,
                unified_memory: false,
                backend,
                recommended_qwen: VoiceModelId::QwenLlm4b,
            }
        }
        _ => VoiceHardwareInfo {
            gpu_name: None,
            vram_bytes: 0,
            ram_bytes,
            unified_memory: false,
            backend: VoiceGpuBackend::Cpu,
            recommended_qwen: VoiceModelId::QwenLlm2b,
        },
    }
}

#[cfg(target_os = "windows")]
fn windows_ram_bytes() -> Option<u64> {
    #[repr(C)]
    struct MemoryStatusEx {
        _dw_length: u32,
        _dw_memory_load: u32,
        ull_total_phys: u64,
        _ull_avail_phys: u64,
        _ull_total_page_file: u64,
        _ull_avail_page_file: u64,
        _ull_total_virtual: u64,
        _ull_avail_virtual: u64,
        _ull_avail_extended_virtual: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut status = MemoryStatusEx {
        _dw_length: u32::try_from(std::mem::size_of::<MemoryStatusEx>()).ok()?,
        _dw_memory_load: 0,
        ull_total_phys: 0,
        _ull_avail_phys: 0,
        _ull_total_page_file: 0,
        _ull_avail_page_file: 0,
        _ull_total_virtual: 0,
        _ull_avail_virtual: 0,
        _ull_avail_extended_virtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(std::ptr::from_mut(&mut status)) };
    (ok != 0 && status.ull_total_phys > 0).then_some(status.ull_total_phys)
}

#[cfg(target_os = "windows")]
fn windows_gpu_info(flags: u32) -> Option<(String, u64)> {
    windows_nvidia(flags).or_else(|| windows_registry_gpu(flags))
}

#[cfg(target_os = "windows")]
fn windows_nvidia(flags: u32) -> Option<(String, u64)> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .stdin(std::process::Stdio::null())
        .creation_flags(flags)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut best: Option<(String, u64)> = None;
    for line in text.lines() {
        let Some((name, mb_str)) = line.rsplit_once(',') else {
            continue;
        };
        let Ok(mb) = mb_str.trim().parse::<u64>() else {
            continue;
        };
        let bytes = mb.saturating_mul(MIB);
        if best.as_ref().is_none_or(|(_, prev)| bytes > *prev) {
            best = Some((name.trim().to_owned(), bytes));
        }
    }
    best
}

#[cfg(target_os = "windows")]
fn windows_registry_gpu(flags: u32) -> Option<(String, u64)> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("reg")
        .args([
            "query",
            r"HKLM\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}",
            "/s",
        ])
        .stdin(std::process::Stdio::null())
        .creation_flags(flags)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_reg_gpu(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_gpu(text: &str) -> Option<(String, u64)> {
    const CLASS_MARKER: &str = r"\{4d36e968-e325-11ce-bfc1-08002be10318}\";

    let mut best: Option<(String, u64)> = None;
    let mut in_adapter = false;
    let mut driver_desc: Option<String> = None;
    let mut qw_mem: Option<u64> = None;
    let mut dw_mem: Option<u64> = None;

    let flush = |best: &mut Option<(String, u64)>,
                 desc: &mut Option<String>,
                 qw: &mut Option<u64>,
                 dw: &mut Option<u64>| {
        let name = desc.take().filter(|n| !n.is_empty());
        let qw = qw.take().filter(|&v| v > 0);
        let dw = dw.take().filter(|&v| v > 0);
        if let (Some(name), Some(vram)) = (name, qw.or(dw))
            && best.as_ref().is_none_or(|(_, prev)| vram > *prev)
        {
            *best = Some((name, vram));
        }
    };

    for line in text.lines() {
        let trimmed = line.trim_end();
        if trimmed.is_empty() {
            continue;
        }
        if !trimmed.starts_with(char::is_whitespace) {
            flush(&mut best, &mut driver_desc, &mut qw_mem, &mut dw_mem);
            let lower = trimmed.to_ascii_lowercase();
            in_adapter = lower
                .split_once(CLASS_MARKER)
                .is_some_and(|(_, suffix)| suffix.starts_with('0') && !suffix.contains('\\'));
            continue;
        }
        if !in_adapter {
            continue;
        }
        let body = trimmed.trim_start();
        let Some((name, rest)) = body.split_once("    ") else {
            continue;
        };
        let Some((kind, raw)) = rest.trim_start().split_once("    ") else {
            continue;
        };
        let raw = raw.trim();
        if name.eq_ignore_ascii_case("DriverDesc") && kind.eq_ignore_ascii_case("REG_SZ") {
            driver_desc = Some(raw.to_owned());
        } else if name.eq_ignore_ascii_case("HardwareInformation.qwMemorySize") {
            qw_mem = parse_reg_u64(kind, raw);
        } else if name.eq_ignore_ascii_case("HardwareInformation.MemorySize") {
            dw_mem = parse_reg_u64(kind, raw);
        }
    }
    flush(&mut best, &mut driver_desc, &mut qw_mem, &mut dw_mem);
    best
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_u64(kind: &str, raw: &str) -> Option<u64> {
    if kind.eq_ignore_ascii_case("REG_QWORD") || kind.eq_ignore_ascii_case("REG_DWORD") {
        if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
            u64::from_str_radix(hex, 16).ok()
        } else {
            raw.parse().ok()
        }
    } else if kind.eq_ignore_ascii_case("REG_BINARY") {
        parse_reg_binary_le(raw)
    } else {
        None
    }
}

#[cfg(any(target_os = "windows", test))]
fn parse_reg_binary_le(hex: &str) -> Option<u64> {
    let bytes_len = if hex.len() >= 16 {
        8
    } else if hex.len() == 8 {
        4
    } else {
        return None;
    };
    let mut buf = [0u8; 8];
    for (i, slot) in buf.iter_mut().take(bytes_len).enumerate() {
        let pair = hex.get(i * 2..i * 2 + 2)?;
        *slot = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(u64::from_le_bytes(buf))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn probe_platform() -> VoiceHardwareInfo {
    VoiceHardwareInfo {
        gpu_name: None,
        vram_bytes: 0,
        ram_bytes: 0,
        unified_memory: false,
        backend: VoiceGpuBackend::Cpu,
        recommended_qwen: VoiceModelId::QwenLlm2b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(backend: VoiceGpuBackend, vram_gib: u64) -> VoiceHardwareInfo {
        VoiceHardwareInfo {
            gpu_name: Some("Test GPU".into()),
            vram_bytes: vram_gib * GIB,
            ram_bytes: 32 * GIB,
            unified_memory: backend == VoiceGpuBackend::Metal,
            backend,
            recommended_qwen: VoiceModelId::QwenLlm2b,
        }
    }

    #[test]
    fn recommends_by_vram_thresholds() {
        assert_eq!(
            recommend_qwen(&hw(VoiceGpuBackend::Cpu, 32)),
            VoiceModelId::QwenLlm2b
        );
        assert_eq!(
            recommend_qwen(&hw(VoiceGpuBackend::Cuda, 4)),
            VoiceModelId::QwenLlm2b
        );
        assert_eq!(
            recommend_qwen(&hw(VoiceGpuBackend::Cuda, 6)),
            VoiceModelId::QwenLlm4b
        );
        assert_eq!(
            recommend_qwen(&hw(VoiceGpuBackend::Cuda, 10)),
            VoiceModelId::QwenLlm9b
        );
        assert_eq!(
            recommend_qwen(&hw(VoiceGpuBackend::Metal, 22)),
            VoiceModelId::QwenLlm27b
        );
    }

    #[test]
    fn computes_fit_tiers() {
        let spec_4b = QWEN_CATALOG
            .iter()
            .find(|s| s.id == VoiceModelId::QwenLlm4b)
            .unwrap();
        assert_eq!(
            fit_for(spec_4b, &hw(VoiceGpuBackend::Cpu, 16)),
            VoiceModelFit::CpuOnly
        );
        assert_eq!(
            fit_for(spec_4b, &hw(VoiceGpuBackend::Cuda, 2)),
            VoiceModelFit::CpuOnly
        );
        assert_eq!(
            fit_for(spec_4b, &hw(VoiceGpuBackend::Cuda, 4)),
            VoiceModelFit::Tight
        );
        assert_eq!(
            fit_for(spec_4b, &hw(VoiceGpuBackend::Cuda, 5)),
            VoiceModelFit::Fits
        );
        assert_eq!(
            fit_for(spec_4b, &hw(VoiceGpuBackend::Cuda, 8)),
            VoiceModelFit::Ideal
        );
    }

    #[test]
    fn parses_windows_display_registry_output() {
        let sample = "\
HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}
    Class    REG_SZ    Display

HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000
    DriverDesc    REG_SZ    Intel(R) UHD Graphics
    HardwareInformation.MemorySize    REG_BINARY    00000040

HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0001
    DriverDesc    REG_SZ    AMD Radeon RX 7900 XTX
    HardwareInformation.MemorySize    REG_DWORD    0x80000000
    HardwareInformation.qwMemorySize    REG_QWORD    0x600000000

HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0001\\Settings
    DriverDesc    REG_SZ    Nested Should Ignore
    HardwareInformation.qwMemorySize    REG_QWORD    0x1000000000

HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0002
    DriverDesc    REG_SZ    Microsoft Basic Display Adapter
";
        assert_eq!(
            parse_reg_gpu(sample),
            Some(("AMD Radeon RX 7900 XTX".to_owned(), 24 * GIB))
        );

        let binary_qw = "\
HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000
    DriverDesc    REG_SZ    NVIDIA GeForce RTX 4080
    HardwareInformation.qwMemorySize    REG_BINARY    0000000004000000
";
        assert_eq!(
            parse_reg_gpu(binary_qw),
            Some(("NVIDIA GeForce RTX 4080".to_owned(), 16 * GIB))
        );

        let basic_only = "\
HKEY_LOCAL_MACHINE\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000
    DriverDesc    REG_SZ    Microsoft Basic Display Adapter
";
        assert_eq!(parse_reg_gpu(basic_only), None);
    }
}
