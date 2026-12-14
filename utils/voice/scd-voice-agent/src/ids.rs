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
    #[serde(rename = "qwen-llm-2b")]
    #[ts(rename = "qwen-llm-2b")]
    QwenLlm2b,
    #[serde(rename = "qwen-llm-4b")]
    #[ts(rename = "qwen-llm-4b")]
    QwenLlm4b,
    #[serde(rename = "qwen-llm-9b")]
    #[ts(rename = "qwen-llm-9b")]
    QwenLlm9b,
    #[serde(rename = "qwen-llm-27b")]
    #[ts(rename = "qwen-llm-27b")]
    QwenLlm27b,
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
    #[serde(rename = "llm-engine-macos-aarch64")]
    #[ts(rename = "llm-engine-macos-aarch64")]
    LlmEngineMacArm,
    #[serde(rename = "llm-engine-macos-x86_64")]
    #[ts(rename = "llm-engine-macos-x86_64")]
    LlmEngineMacIntel,
    #[serde(rename = "llm-engine-linux-x86_64")]
    #[ts(rename = "llm-engine-linux-x86_64")]
    LlmEngineLinuxIntel,
    #[serde(rename = "llm-engine-linux-aarch64")]
    #[ts(rename = "llm-engine-linux-aarch64")]
    LlmEngineLinuxArm,
    #[serde(rename = "llm-engine-windows-x86_64")]
    #[ts(rename = "llm-engine-windows-x86_64")]
    LlmEngineWindows,
}

impl VoiceModelId {
    pub fn of(id: &str) -> Option<Self> {
        serde_json::from_value(serde_json::Value::String(id.to_owned())).ok()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SileroVad => "silero-vad",
            Self::AsrRuVosk => "sherpa-onnx-streaming-zipformer-small-ru-vosk-int8-2025-08-16",
            Self::AsrRuGiga => "sherpa-onnx-nemo-transducer-giga-am-v3-russian-2025-12-16",
            Self::AsrEnGiga => "sherpa-onnx-zipformer-gigaspeech-2023-12-12",
            Self::AsrEnParakeet => "sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8",
            Self::Kokoro => "kokoro-multi-lang-v1_0",
            Self::QwenCodec => "qwen-codec",
            Self::QwenLoli => "qwen-loli",
            Self::QwenMoriarty => "qwen-moriarty",
            Self::QwenLlm2b => "qwen-llm-2b",
            Self::QwenLlm4b => "qwen-llm-4b",
            Self::QwenLlm9b => "qwen-llm-9b",
            Self::QwenLlm27b => "qwen-llm-27b",
            Self::EngineMacArm => "qwen-engine-macos-aarch64",
            Self::EngineMacIntel => "qwen-engine-macos-x86_64",
            Self::EngineLinuxIntel => "qwen-engine-linux-x86_64",
            Self::EngineLinuxArm => "qwen-engine-linux-aarch64",
            Self::EngineWindows => "qwen-engine-windows-x86_64",
            Self::LlmEngineMacArm => "llm-engine-macos-aarch64",
            Self::LlmEngineMacIntel => "llm-engine-macos-x86_64",
            Self::LlmEngineLinuxIntel => "llm-engine-linux-x86_64",
            Self::LlmEngineLinuxArm => "llm-engine-linux-aarch64",
            Self::LlmEngineWindows => "llm-engine-windows-x86_64",
        }
    }

    pub fn is_qwen_llm(&self) -> bool {
        matches!(
            self,
            Self::QwenLlm2b | Self::QwenLlm4b | Self::QwenLlm9b | Self::QwenLlm27b
        )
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
        assert_eq!(listed.len(), 18);
    }
}
