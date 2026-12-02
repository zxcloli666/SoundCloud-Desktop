use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub enum VoiceModelId {
    #[serde(rename = "silero-vad")]
    #[ts(rename = "silero-vad")]
    SileroVad,
    #[serde(rename = "sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16")]
    #[ts(rename = "sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16")]
    AsrRuVosk,
    #[serde(rename = "sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16")]
    #[ts(rename = "sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16")]
    AsrRuGiga,
    #[serde(rename = "sherpa-onnx-zipformer-gigaspeech-2023-12-12")]
    #[ts(rename = "sherpa-onnx-zipformer-gigaspeech-2023-12-12")]
    AsrEnGiga,
    #[serde(rename = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8")]
    #[ts(rename = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8")]
    AsrEnParakeet,
    #[serde(rename = "kokoro-multi-lang-v1_0")]
    #[ts(rename = "kokoro-multi-lang-v1_0")]
    Kokoro,
    #[serde(rename = "qwen-codec")]
    #[ts(rename = "qwen-codec")]
    QwenCodec,
    #[serde(rename = "qwen-loli")]
    #[ts(rename = "qwen-loli")]
    QwenLoli,
    #[serde(rename = "qwen-moriarty")]
    #[ts(rename = "qwen-moriarty")]
    QwenMoriarty,
    #[serde(rename = "qwen-engine-macos-aarch64")]
    #[ts(rename = "qwen-engine-macos-aarch64")]
    EngineMacArm,
    #[serde(rename = "qwen-engine-macos-x86_64")]
    #[ts(rename = "qwen-engine-macos-x86_64")]
    EngineMacIntel,
    #[serde(rename = "qwen-engine-linux-x86_64")]
    #[ts(rename = "qwen-engine-linux-x86_64")]
    EngineLinuxIntel,
    #[serde(rename = "qwen-engine-linux-aarch64")]
    #[ts(rename = "qwen-engine-linux-aarch64")]
    EngineLinuxArm,
    #[serde(rename = "qwen-engine-windows-x86_64")]
    #[ts(rename = "qwen-engine-windows-x86_64")]
    EngineWindows,
}

impl VoiceModelId {
    pub fn of(id: &str) -> Option<Self> {
        serde_json::from_value(serde_json::Value::String(id.to_owned())).ok()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_manifest_model_has_an_id() {
        let raw: serde_json::Value =
            serde_json::from_str(include_str!("../../voice-models/manifest.json")).unwrap();
        let listed: BTreeSet<&str> = raw["models"]
            .as_array()
            .unwrap()
            .iter()
            .map(|model| model["id"].as_str().unwrap())
            .collect();
        let known: BTreeSet<&str> = listed
            .iter()
            .copied()
            .filter(|id| VoiceModelId::of(id).is_some())
            .collect();
        assert_eq!(listed, known);
        assert_eq!(listed.len(), 14);
    }
}
