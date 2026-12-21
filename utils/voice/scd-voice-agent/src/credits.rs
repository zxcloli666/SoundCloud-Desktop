use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceCreditGroup {
    Data,
    Models,
    Code,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VoiceCreditUse {
    Stress,
    Lexicon,
    Vad,
    AsrRu,
    AsrEn,
    VoiceEn,
    VoiceData,
    VoiceBase,
    Engine,
    Tensor,
    Runtime,
    Inference,
    Echo,
    Resample,
    Stretch,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub struct VoiceCredit {
    pub id: String,
    pub name: String,
    pub by: Option<String>,
    pub license: String,
    pub url: String,
    pub group: VoiceCreditGroup,
    pub use_kind: VoiceCreditUse,
}

pub const CREDIT_GROUPS: [VoiceCreditGroup; 3] = [
    VoiceCreditGroup::Data,
    VoiceCreditGroup::Models,
    VoiceCreditGroup::Code,
];

fn item(
    id: &str,
    name: &str,
    by: Option<&str>,
    license: &str,
    url: &str,
    group: VoiceCreditGroup,
    use_kind: VoiceCreditUse,
) -> VoiceCredit {
    VoiceCredit {
        id: id.to_owned(),
        name: name.to_owned(),
        by: by.map(str::to_owned),
        license: license.to_owned(),
        url: url.to_owned(),
        group,
        use_kind,
    }
}

pub fn credits() -> Vec<VoiceCredit> {
    use VoiceCreditGroup as G;
    use VoiceCreditUse as U;
    vec![
        item(
            "wiktionary",
            "Wiktionary",
            Some("English Wiktionary contributors, kaikki.org"),
            "CC BY-SA 4.0",
            "https://en.wiktionary.org/wiki/Wiktionary:Copyrights",
            G::Data,
            U::Stress,
        ),
        item(
            "misaki",
            "misaki",
            Some("hexgrad"),
            "Apache-2.0",
            "https://github.com/hexgrad/misaki",
            G::Data,
            U::Lexicon,
        ),
        item(
            "silero-vad",
            "Silero VAD",
            Some("snakers4"),
            "MIT",
            "https://github.com/snakers4/silero-vad",
            G::Models,
            U::Vad,
        ),
        item(
            "vosk",
            "Vosk",
            Some("Alpha Cephei"),
            "Apache-2.0",
            "https://alphacephei.com/vosk/models",
            G::Models,
            U::AsrRu,
        ),
        item(
            "gigaam",
            "GigaAM v3",
            Some("salute-developers"),
            "MIT",
            "https://github.com/salute-developers/GigaAM",
            G::Models,
            U::AsrRu,
        ),
        item(
            "icefall-gigaspeech",
            "Zipformer (GigaSpeech)",
            Some("k2-fsa icefall"),
            "Apache-2.0",
            "https://github.com/k2-fsa/icefall",
            G::Models,
            U::AsrEn,
        ),
        item(
            "parakeet",
            "Parakeet TDT 0.6B v2",
            Some("NVIDIA"),
            "CC BY 4.0",
            "https://huggingface.co/nvidia/parakeet-tdt-0.6b-v2",
            G::Models,
            U::AsrEn,
        ),
        item(
            "kokoro",
            "Kokoro-82M",
            Some("hexgrad"),
            "Apache-2.0",
            "https://huggingface.co/hexgrad/Kokoro-82M",
            G::Models,
            U::VoiceEn,
        ),
        item(
            "siwis",
            "SIWIS",
            None,
            "CC BY",
            "https://datashare.ed.ac.uk/handle/10283/2353",
            G::Models,
            U::VoiceData,
        ),
        item(
            "koniwa",
            "Koniwa",
            Some("koniwa"),
            "CC BY",
            "https://github.com/koniwa/koniwa",
            G::Models,
            U::VoiceData,
        ),
        item(
            "qwen-tts",
            "Qwen3-TTS",
            Some("Qwen"),
            "Apache-2.0",
            "https://huggingface.co/Qwen/Qwen3-TTS-12Hz-1.7B-Base",
            G::Models,
            U::VoiceBase,
        ),
        item(
            "qwentts",
            "qwentts.cpp",
            Some("ServeurpersoCom"),
            "MIT",
            "https://github.com/ServeurpersoCom/qwentts.cpp",
            G::Models,
            U::Engine,
        ),
        item(
            "ggml",
            "ggml",
            Some("The ggml authors"),
            "MIT",
            "https://github.com/ggml-org/ggml",
            G::Models,
            U::Tensor,
        ),
        item(
            "sherpa-onnx",
            "sherpa-onnx",
            Some("k2-fsa"),
            "Apache-2.0",
            "https://github.com/k2-fsa/sherpa-onnx",
            G::Code,
            U::Runtime,
        ),
        item(
            "onnxruntime",
            "ONNX Runtime",
            Some("Microsoft"),
            "MIT",
            "https://github.com/microsoft/onnxruntime",
            G::Code,
            U::Inference,
        ),
        item(
            "sonora",
            "sonora",
            Some("dignifiedquire"),
            "BSD-3-Clause",
            "https://github.com/dignifiedquire/sonora",
            G::Code,
            U::Echo,
        ),
        item(
            "rubato",
            "Rubato",
            Some("HEnquist"),
            "MIT",
            "https://github.com/HEnquist/rubato",
            G::Code,
            U::Resample,
        ),
        item(
            "signalsmith-stretch",
            "Signalsmith Stretch",
            Some("Signalsmith Audio, Colin Marc"),
            "MIT",
            "https://github.com/colinmarc/signalsmith-stretch-rs",
            G::Code,
            U::Stretch,
        ),
    ]
}
