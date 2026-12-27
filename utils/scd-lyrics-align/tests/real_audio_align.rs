use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sc_audio::decode_mono_16k;
use scd_lyrics_align::align::run_alignment;
use scd_lyrics_align::manifest::active_spec;
use scd_lyrics_align::ort_bridge::SessionCache;

fn parse_lrc_lines(raw: &str) -> Vec<(f64, String)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix('[') else {
            continue;
        };
        let Some((stamp, text)) = rest.split_once(']') else {
            continue;
        };
        let Some((mins, secs)) = stamp.split_once(':') else {
            continue;
        };
        let (Ok(m), Ok(s)) = (mins.parse::<f64>(), secs.parse::<f64>()) else {
            continue;
        };
        let clean = text.trim();
        if clean.is_empty() || (clean.starts_with('[') && clean.ends_with(']')) {
            continue;
        }
        out.push((m * 60.0 + s, clean.to_owned()));
    }
    out
}

#[test]
#[ignore]
fn aligns_real_song_end_to_end_against_reference_lrc() {
    let model_dir = PathBuf::from(
        std::env::var("SCD_ALIGN_MODEL_DIR").expect("set SCD_ALIGN_MODEL_DIR to model folder"),
    );
    let audio_path = PathBuf::from(
        std::env::var("SCD_ALIGN_AUDIO").expect("set SCD_ALIGN_AUDIO to real audio file"),
    );
    let lrc_path = PathBuf::from(
        std::env::var("SCD_ALIGN_LRC").expect("set SCD_ALIGN_LRC to reference lrc file"),
    );
    let max_med_ms: f64 = std::env::var("SCD_ALIGN_MAX_MED_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000.0);

    let ref_raw = fs::read_to_string(&lrc_path).expect("read reference lrc");
    let ref_lines = parse_lrc_lines(&ref_raw);
    assert!(!ref_lines.is_empty(), "reference lrc has no timed lines");
    let plain_text = ref_lines
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    let decode_start = Instant::now();
    let pcm = decode_mono_16k(&audio_path, None, None).expect("decode_mono_16k");
    let decode_ms = decode_start.elapsed().as_millis();

    let cache = SessionCache::default();
    let spec = active_spec();
    let cancel = AtomicBool::new(false);
    let mut progress_steps = Vec::new();
    let align_start = Instant::now();
    let output = run_alignment(
        &cache,
        &spec,
        &model_dir,
        &pcm,
        &plain_text,
        &cancel,
        |pct| progress_steps.push(pct),
        || false,
    )
    .expect("run_alignment on real singing audio");
    let align_secs = align_start.elapsed().as_secs_f64();

    let got_lines = parse_lrc_lines(&output.lrc);
    assert_eq!(
        got_lines.len(),
        ref_lines.len(),
        "aligned line count must match plain input lines"
    );

    let mut signed_ms: Vec<f64> = got_lines
        .iter()
        .zip(&ref_lines)
        .map(|((g, _), (r, _))| (g - r) * 1000.0)
        .collect();
    let mut abs_ms: Vec<f64> = signed_ms.iter().map(|d| d.abs()).collect();
    abs_ms.sort_by(f64::total_cmp);
    signed_ms.sort_by(f64::total_cmp);
    let med_ms = abs_ms[abs_ms.len() / 2];
    let p90_ms = abs_ms[(abs_ms.len() * 9) / 10];
    let bias_ms = signed_ms[signed_ms.len() / 2];
    let mut shf_ms: Vec<f64> = got_lines
        .iter()
        .zip(&ref_lines)
        .map(|((g, _), (r, _))| ((g - r) * 1000.0 - bias_ms).abs())
        .collect();
    shf_ms.sort_by(f64::total_cmp);
    let shf_med_ms = shf_ms[shf_ms.len() / 2];
    let within_500 =
        abs_ms.iter().filter(|&&d| d <= 500.0).count() as f64 * 100.0 / abs_ms.len() as f64;
    let within_1000 =
        abs_ms.iter().filter(|&&d| d <= 1000.0).count() as f64 * 100.0 / abs_ms.len() as f64;

    let words_present = output.synced_words.is_some();
    if let Some(words) = output.synced_words.as_deref() {
        assert_eq!(
            sc_lyrics::strip_word_tags(words),
            output.lrc,
            "synced_words stripped of tags must match synced_lrc exactly"
        );
    }

    eprintln!(
        "REAL_ALIGN audio={} lines={} audio_s={:.1} decode_ms={} align_s={:.2} med_ms={:.0} shf_med_ms={:.0} p90_ms={:.0} <=500ms={:.1}% <=1s={:.1}% avg_lp={:.2} collapsed={:.2} word_collapsed={:.2} words={} progress_steps={}",
        audio_path.file_name().unwrap().to_string_lossy(),
        got_lines.len(),
        pcm.len() as f64 / 16000.0,
        decode_ms,
        align_secs,
        med_ms,
        shf_med_ms,
        p90_ms,
        within_500,
        within_1000,
        output.avg_log_prob,
        output.collapsed_share,
        output.word_collapsed_share,
        words_present,
        progress_steps.len(),
    );

    assert!(
        med_ms <= max_med_ms,
        "median error {med_ms:.0}ms exceeded cap {max_med_ms:.0}ms"
    );
    assert!(!progress_steps.is_empty());
}
