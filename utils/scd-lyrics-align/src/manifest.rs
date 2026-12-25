use std::path::{Path, PathBuf};

use voice_models::Manifest;

pub const DEFAULT_STORAGE_BASE: &str = "https://storage.scnative.dev/lyrics-models";
pub const ACTIVE_MODEL_ID: &str = "omniasr-ctc-300m-v2-int8";

const EMBEDDED_MANIFEST: &str = include_str!("../manifest.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelProfile {
    OmniAsrCtc,
    MmsFa,
}

#[derive(Debug, Clone)]
pub struct ModelSpec {
    pub id: &'static str,
    pub profile: ModelProfile,
    pub onnx_file: &'static str,
    pub tokens_file: Option<&'static str>,
    pub input_name: Option<&'static str>,
    pub sample_rate: usize,
    pub hop_samples: usize,
    pub receptive_field: usize,
    pub window_core_secs: usize,
    pub window_pad_secs: usize,
    pub normalize_waveform: bool,
    pub outputs_log_probs: bool,
    pub blank_id: usize,
}

pub fn active_spec() -> ModelSpec {
    ModelSpec {
        id: ACTIVE_MODEL_ID,
        profile: ModelProfile::OmniAsrCtc,
        onnx_file: "model.int8.onnx",
        tokens_file: Some("tokens.txt"),
        input_name: Some("x"),
        sample_rate: 16_000,
        hop_samples: 320,
        receptive_field: 400,
        window_core_secs: 16,
        window_pad_secs: 2,
        normalize_waveform: true,
        outputs_log_probs: false,
        blank_id: 0,
    }
}

pub fn mms_fa_spec(id: &'static str, onnx_file: &'static str) -> ModelSpec {
    ModelSpec {
        id,
        profile: ModelProfile::MmsFa,
        onnx_file,
        tokens_file: None,
        input_name: None,
        sample_rate: 16_000,
        hop_samples: 320,
        receptive_field: 400,
        window_core_secs: 26,
        window_pad_secs: 2,
        normalize_waveform: false,
        outputs_log_probs: true,
        blank_id: 0,
    }
}

impl ModelSpec {
    pub fn onnx_path(&self, dir: &Path) -> PathBuf {
        dir.join(self.onnx_file)
    }

    pub fn tokens_path(&self, dir: &Path) -> Option<PathBuf> {
        self.tokens_file.map(|file| dir.join(file))
    }
}

pub fn embedded_manifest(storage_base: &str) -> Manifest {
    let base = format!("{}/lyrics-models", storage_base.trim_end_matches('/'));
    Manifest::parse_at(EMBEDDED_MANIFEST, &base)
        .expect("embedded lyrics-align manifest is valid")
        .on(&voice_models::platform())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_manifest_matches_active_spec() {
        let manifest = embedded_manifest("https://storage.scnative.dev");
        let spec = active_spec();
        let model = manifest
            .get(spec.id)
            .expect("active model must exist in embedded manifest");
        assert_eq!(model.license, "Apache-2.0");
        assert_eq!(model.unpacked_size, 365_932_083);
        assert_eq!(model.files.len(), 2);
        assert_eq!(model.files[0].path, spec.onnx_file);
        assert_eq!(model.files[1].path, spec.tokens_file.unwrap());
        for file in &model.files {
            assert_eq!(file.sha256.len(), 64);
            assert!(file.sha256.chars().all(|c| c.is_ascii_hexdigit()));
            assert!(
                file.url
                    .starts_with("https://storage.scnative.dev/lyrics-models/")
            );
        }
    }
}
