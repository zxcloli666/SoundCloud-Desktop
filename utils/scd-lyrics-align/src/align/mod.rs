mod signal;

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use ort::session::Session;
use ort::value::Tensor;

use crate::manifest::ModelSpec;
use crate::ort_bridge::SessionCache;
use crate::priority;
use crate::tokenize::{PreparedLyrics, Vocab, prepare_lyrics};
use crate::types::LyricsAlignErrorKind;
use crate::viterbi::{AlignOutput, align_emissions};

use signal::{normalize_zero_mean_unit_var, project_frame};

pub const MAX_AUDIO_SECS: usize = 20 * 60;

#[derive(Debug, Clone)]
pub enum AlignError {
    Cancelled,
    YieldedHighLoad,
    Kind(LyricsAlignErrorKind, String),
}

#[allow(clippy::too_many_arguments)]
pub fn run_alignment(
    cache: &SessionCache,
    spec: &ModelSpec,
    model_dir: &Path,
    pcm: &[f32],
    plain_text: &str,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(u8),
    mut should_yield: impl FnMut() -> bool,
) -> Result<AlignOutput, AlignError> {
    priority::lower_current_thread();
    if cancel.load(Ordering::Relaxed) {
        return Err(AlignError::Cancelled);
    }
    let onnx_path = spec.onnx_path(model_dir);
    let tokens_path = spec.tokens_path(model_dir);
    if !onnx_path.is_file() || tokens_path.as_ref().is_some_and(|p| !p.is_file()) {
        return Err(AlignError::Kind(
            LyricsAlignErrorKind::ModelMissing,
            "model files missing".to_owned(),
        ));
    }
    let vocab = Vocab::load(spec.profile, tokens_path.as_deref(), spec.blank_id)
        .map_err(|e| AlignError::Kind(LyricsAlignErrorKind::Failed, e))?;
    let prepared = prepare_lyrics(plain_text, &vocab);
    if prepared.lines.is_empty() || prepared.compact_want.is_empty() {
        return Err(AlignError::Kind(
            LyricsAlignErrorKind::NoPlainLyrics,
            "no alignable lyrics lines".to_owned(),
        ));
    }
    if pcm.len() < spec.receptive_field.max(spec.hop_samples * 2) {
        return Err(AlignError::Kind(
            LyricsAlignErrorKind::LowConfidence,
            "audio too short".to_owned(),
        ));
    }
    let emissions = extract_compact_emissions(
        cache,
        spec,
        &onnx_path,
        pcm,
        &prepared,
        cancel,
        &mut on_progress,
        &mut should_yield,
    )?;
    if cancel.load(Ordering::Relaxed) {
        return Err(AlignError::Cancelled);
    }
    let frame_ms = spec.hop_samples as f64 * 1000.0 / spec.sample_rate as f64;
    align_emissions(&prepared, &emissions, frame_ms)
        .map_err(|err| AlignError::Kind(err.into_kind(), format!("viterbi: {err:?}")))
}

#[allow(clippy::too_many_arguments)]
fn extract_compact_emissions(
    cache: &SessionCache,
    spec: &ModelSpec,
    onnx_path: &Path,
    pcm: &[f32],
    prepared: &PreparedLyrics,
    cancel: &AtomicBool,
    on_progress: &mut impl FnMut(u8),
    should_yield: &mut impl FnMut() -> bool,
) -> Result<Vec<f32>, AlignError> {
    let core = spec.window_core_secs * spec.sample_rate;
    let pad = spec.window_pad_secs * spec.sample_rate;
    let total_windows = pcm.len().div_ceil(core).max(1);
    let stride = prepared.unique_tokens.len() + 2;
    let est_frames = pcm.len() / spec.hop_samples + 4;
    let mut out = Vec::with_capacity(est_frames * stride);

    cache
        .with_session(onnx_path, |session| {
            for (win_idx, start) in (0..pcm.len()).step_by(core).enumerate() {
                if cancel.load(Ordering::Relaxed) {
                    return Err("__cancelled__".to_owned());
                }
                if win_idx > 0 && should_yield() {
                    return Err("__yield_high_load__".to_owned());
                }
                let from = start.saturating_sub(pad);
                let core_end = (start + core).min(pcm.len());
                let to = (core_end + pad).min(pcm.len());
                let min_len = spec.sample_rate.max(spec.receptive_field);
                let mut chunk = pcm[from..to].to_vec();
                let tail_pad = spec
                    .receptive_field
                    .saturating_sub(to.saturating_sub(core_end));
                if tail_pad > 0 {
                    chunk.resize(chunk.len() + tail_pad, 0.0);
                }
                if chunk.len() < min_len {
                    chunk.resize(min_len, 0.0);
                }
                if spec.normalize_waveform {
                    normalize_zero_mean_unit_var(&mut chunk);
                }
                let (frames, vocab_size, logits) = run_window(session, chunk)?;
                let left_frames = (start - from) / spec.hop_samples;
                let keep_frames = (core_end - start).div_ceil(spec.hop_samples);
                let end_frame = (left_frames + keep_frames).min(frames);
                for f in left_frames.min(frames)..end_frame {
                    let row = &logits[f * vocab_size..(f + 1) * vocab_size];
                    project_frame(
                        row,
                        prepared.blank_id,
                        &prepared.unique_tokens,
                        spec.outputs_log_probs,
                        &mut out,
                    );
                }
                let pct = (((win_idx + 1) * 95) / total_windows).min(95) as u8;
                on_progress(pct);
            }
            Ok(())
        })
        .map_err(|msg| {
            if msg == "__cancelled__" {
                AlignError::Cancelled
            } else if msg == "__yield_high_load__" {
                AlignError::YieldedHighLoad
            } else {
                AlignError::Kind(LyricsAlignErrorKind::Failed, msg)
            }
        })?;
    Ok(out)
}

fn run_window(session: &mut Session, chunk: Vec<f32>) -> Result<(usize, usize, Vec<f32>), String> {
    let len = chunk.len();
    let input_count = session.inputs.len();
    let wave =
        Tensor::from_array(([1usize, len], chunk)).map_err(|e| format!("tensor wave: {e}"))?;
    let outputs = if input_count >= 2 {
        let lens = Tensor::from_array(([1usize], vec![len as i64]))
            .map_err(|e| format!("tensor len: {e}"))?;
        session
            .run(ort::inputs![wave, lens])
            .map_err(|e| format!("ort run: {e}"))?
    } else {
        session
            .run(ort::inputs![wave])
            .map_err(|e| format!("ort run: {e}"))?
    };
    let (shape, data) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(|e| format!("extract logits: {e}"))?;
    let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
    let (frames, vocab_size) = match dims.as_slice() {
        [1, t, v] => (*t, *v),
        [t, v] => (*t, *v),
        other => return Err(format!("unexpected output tensor shape {other:?}")),
    };
    if frames == 0 || vocab_size == 0 || data.len() < frames * vocab_size {
        return Err("empty model output".to_owned());
    }
    Ok((frames, vocab_size, data[..frames * vocab_size].to_vec()))
}
