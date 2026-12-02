use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::enums::PerfMode;
use crate::types::DesktopSettings;

pub const PERF_NOTICE_EVENT: &str = "perf.notice";
pub const PROBE_DELAY_MS: u64 = 5000;
pub const RESAMPLE_DELAY_MS: u64 = 5000;
pub const PROBE_DURATION_MS: u64 = 3000;
pub const SLOW_FRAME_MS: f64 = 40.0;
pub const TOAST_DURATION_MS: u64 = 10000;
pub const SOFTWARE_RENDERER_PATTERNS: &[&str] =
    &["swiftshader", "basic render", "llvmpipe", "softpipe"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PerfNoticeKind {
    SoftwareRenderingAutoLight,
    PerfAutoLight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PerfNotice {
    pub kind: PerfNoticeKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PerfProbeInput {
    pub webgl_available: bool,
    pub renderer: Option<String>,
    pub median_frame_ms: f64,
    pub resample_frame_ms: Option<f64>,
    pub focused_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum PerfProbeOutcome {
    Passed,
    SwitchedToLight,
    Ignored,
}

pub fn is_software_renderer(renderer: Option<&str>) -> bool {
    let Some(name) = renderer else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    SOFTWARE_RENDERER_PATTERNS
        .iter()
        .any(|pattern| lower.contains(pattern))
}

pub(crate) fn still_on_default(settings: &DesktopSettings) -> bool {
    settings.perf_mode == PerfMode::Beauty && !settings.perf_mode_user_set
}

pub(crate) fn evaluate_probe(
    settings: &mut DesktopSettings,
    input: &PerfProbeInput,
    is_linux: bool,
) -> PerfProbeOutcome {
    if settings.perf_probed || !still_on_default(settings) {
        return PerfProbeOutcome::Ignored;
    }
    let software_gpu =
        !is_linux && (!input.webgl_available || is_software_renderer(input.renderer.as_deref()));
    let slow_frames = input.median_frame_ms > SLOW_FRAME_MS
        && input
            .resample_frame_ms
            .is_some_and(|resample| resample > SLOW_FRAME_MS);
    if software_gpu || slow_frames {
        settings.perf_mode = PerfMode::Light;
        settings.perf_probed = true;
        return PerfProbeOutcome::SwitchedToLight;
    }
    if input.focused_visible {
        settings.perf_probed = true;
    }
    PerfProbeOutcome::Passed
}
