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
#[serde(rename_all = "camelCase")]
pub struct VoiceHardwareInfo {
    pub gpu_name: Option<String>,
    #[ts(type = "number")]
    pub vram_bytes: u64,
    #[ts(type = "number")]
    pub ram_bytes: u64,
    pub unified_memory: bool,
    pub backend: VoiceGpuBackend,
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
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let ram_bytes = windows_ram_bytes(CREATE_NO_WINDOW).unwrap_or(0);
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
fn windows_ram_bytes(flags: u32) -> Option<u64> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
        ])
        .creation_flags(flags)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

#[cfg(target_os = "windows")]
fn windows_gpu_info(flags: u32) -> Option<(String, u64)> {
    if let Some(found) = windows_nvidia(flags) {
        return Some(found);
    }
    if let Some(found) = windows_registry_gpu(flags) {
        return Some(found);
    }
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_VideoController | ForEach-Object { \"$($_.Name)|$($_.AdapterRAM)\" }",
        ])
        .creation_flags(flags)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_gpu_lines(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(target_os = "windows")]
fn windows_nvidia(flags: u32) -> Option<(String, u64)> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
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
    let script = "Get-ItemProperty -Path 'HKLM:\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0*' -ErrorAction SilentlyContinue | Where-Object { $_.'HardwareInformation.qwMemorySize' } | ForEach-Object { $v = $_.'HardwareInformation.qwMemorySize'; $n = if ($v -is [byte[]] -and $v.Length -ge 8) { [BitConverter]::ToUInt64($v, 0) } else { [uint64]$v }; \"$($_.DriverDesc)|$n\" }";
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(flags)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    parse_gpu_lines(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(target_os = "windows")]
fn parse_gpu_lines(text: &str) -> Option<(String, u64)> {
    let mut best: Option<(String, u64)> = None;
    for line in text.lines() {
        let Some((name, ram_str)) = line.split_once('|') else {
            continue;
        };
        let Ok(vram) = ram_str.trim().parse::<u64>() else {
            continue;
        };
        if vram > 0 && best.as_ref().is_none_or(|(_, prev)| vram > *prev) {
            best = Some((name.trim().to_owned(), vram));
        }
    }
    best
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
}
