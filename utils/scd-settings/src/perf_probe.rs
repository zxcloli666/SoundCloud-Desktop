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
#[serde(rename_all = "snake_case")]
pub enum PerfNoticeKind {
    #[serde(alias = "softwareRenderingAutoLight")]
    SoftwareRenderingAutoLight,
    #[serde(alias = "perfAutoLight")]
    PerfAutoLight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct PerfNotice {
    pub kind: PerfNoticeKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct PerfProbeInput {
    #[serde(alias = "webglAvailable")]
    pub webgl_available: bool,
    pub renderer: Option<String>,
    #[serde(alias = "medianFrameMs")]
    pub median_frame_ms: f64,
    #[serde(alias = "resampleFrameMs")]
    pub resample_frame_ms: Option<f64>,
    #[serde(alias = "focusedVisible")]
    pub focused_visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PerfProbePlan {
    None,
    Sample {
        #[ts(type = "number")]
        delay_ms: u64,
        #[ts(type = "number")]
        duration_ms: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum PerfProbeOutcome {
    Passed,
    #[serde(alias = "switchedToLight")]
    SwitchedToLight,
    Ignored,
    Resample {
        #[ts(type = "number")]
        delay_ms: u64,
        #[ts(type = "number")]
        duration_ms: u64,
    },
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

pub(crate) fn probe_plan(settings: &DesktopSettings) -> PerfProbePlan {
    if settings.perf_probed || !still_on_default(settings) {
        return PerfProbePlan::None;
    }
    PerfProbePlan::Sample {
        delay_ms: PROBE_DELAY_MS,
        duration_ms: PROBE_DURATION_MS,
    }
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
    if software_gpu {
        settings.perf_mode = PerfMode::Light;
        settings.perf_probed = true;
        return PerfProbeOutcome::SwitchedToLight;
    }
    if input.median_frame_ms > SLOW_FRAME_MS {
        match input.resample_frame_ms {
            None => {
                return PerfProbeOutcome::Resample {
                    delay_ms: RESAMPLE_DELAY_MS,
                    duration_ms: PROBE_DURATION_MS,
                };
            }
            Some(resample) if resample > SLOW_FRAME_MS => {
                settings.perf_mode = PerfMode::Light;
                settings.perf_probed = true;
                return PerfProbeOutcome::SwitchedToLight;
            }
            Some(_) => {}
        }
    }
    if input.focused_visible {
        settings.perf_probed = true;
    }
    PerfProbeOutcome::Passed
}
