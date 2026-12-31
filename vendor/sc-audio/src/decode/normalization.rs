use std::time::Duration;

use rodio::Source;

use super::cache::AnalysisCache;
#[cfg(feature = "decode-opus")]
use super::opus::OpusSource;
use super::{Bytes, is_ogg_opus, open_decoder, scanned_duration};
use crate::error::Error;

const CACHE_VERSION: u8 = 3;
const CACHE_EXTENSION: &str = "gain";
const ANALYSIS_SAMPLES: usize = 48_000 * 2 * 30;
const BLOCK_SAMPLES: usize = 48_000 * 2 / 2;
const WINDOWS: usize = 10;
const SPREAD_MIN_SECS: u64 = 60;
const SEEK_PREROLL_SAMPLES: usize = 48_000 * 2 / 10;
const TARGET_RMS: f64 = 0.14;
const TARGET_PEAK: f64 = 0.95;
const MAX_BOOST_DB: f64 = 9.0;
const MAX_ATTENUATION_DB: f64 = -8.0;

#[cfg(test)]
pub fn resolve_gain(bytes: &Bytes, cache: Option<&AnalysisCache>) -> Result<f32, Error> {
    resolve_gain_checked(bytes, cache, || true)
}

pub fn resolve_gain_checked(
    bytes: &Bytes,
    cache: Option<&AnalysisCache>,
    mut keep_going: impl FnMut() -> bool,
) -> Result<f32, Error> {
    if !keep_going() {
        return Err(Error::Superseded);
    }
    if let Some(gain) = cache.and_then(read_cached_gain) {
        return Ok(gain);
    }
    let gain = measure(bytes, &mut keep_going)?;
    if !keep_going() {
        return Err(Error::Superseded);
    }
    if let Some(cache) = cache {
        cache.write(CACHE_EXTENSION, &format!("{CACHE_VERSION}:{gain:.6}"));
    }
    Ok(gain)
}

pub fn read_cached_gain(cache: &AnalysisCache) -> Option<f32> {
    let raw = cache.read(CACHE_EXTENSION)?;
    let (version, value) = raw.trim().split_once(':')?;
    if version != CACHE_VERSION.to_string() {
        return None;
    }
    value.parse::<f32>().ok()
}

fn measure(bytes: &Bytes, keep_going: &mut impl FnMut() -> bool) -> Result<f32, Error> {
    if !is_ogg_opus(bytes)
        && let Ok(source) = open_decoder(bytes)
    {
        let scanned = source
            .total_duration()
            .is_none()
            .then(|| scanned_duration(bytes))
            .flatten();
        return gain_from_samples(source, scanned, keep_going);
    }
    #[cfg(feature = "decode-opus")]
    {
        let source = OpusSource::new(bytes.clone()).map_err(Error::Decode)?;
        gain_from_samples(source, None, keep_going)
    }
    #[cfg(not(feature = "decode-opus"))]
    {
        Err(Error::Decode("ogg opus decoder feature is disabled".into()))
    }
}

fn spread_samples<S: Source<Item = f32>>(
    mut source: S,
    fallback_duration: Option<Duration>,
) -> impl Iterator<Item = f32> {
    let total = source
        .total_duration()
        .or(fallback_duration)
        .unwrap_or_default();
    let spread = total.as_secs() >= SPREAD_MIN_SECS;
    let window = ANALYSIS_SAMPLES / WINDOWS;
    let mut index = 0;
    let mut left = 0;
    std::iter::from_fn(move || {
        if left == 0 {
            if index == WINDOWS {
                return None;
            }
            let at = total.mul_f64((index as f64 + 0.5) / WINDOWS as f64);
            if spread && source.try_seek(at).is_ok() {
                source.by_ref().take(SEEK_PREROLL_SAMPLES).for_each(drop);
            }
            index += 1;
            left = window;
        }
        left -= 1;
        source.next()
    })
}

fn gain_from_samples<S: Source<Item = f32>>(
    source: S,
    fallback_duration: Option<Duration>,
    keep_going: &mut impl FnMut() -> bool,
) -> Result<f32, Error> {
    let mut peak = 0.0f64;
    let mut count = 0usize;
    let mut block_sum_sq = 0.0f64;
    let mut block_count = 0usize;
    let mut block_powers = Vec::new();

    for sample in spread_samples(source, fallback_duration) {
        let value = sample as f64;
        let abs = value.abs();
        peak = peak.max(abs);
        block_sum_sq += value * value;
        block_count += 1;
        count += 1;

        if block_count >= BLOCK_SAMPLES {
            if !keep_going() {
                return Err(Error::Superseded);
            }
            block_powers.push(block_sum_sq / block_count as f64);
            block_sum_sq = 0.0;
            block_count = 0;
        }
    }

    if block_count > 0 {
        block_powers.push(block_sum_sq / block_count as f64);
    }

    if count == 0 {
        return Ok(1.0);
    }

    if block_powers.is_empty() {
        return Ok(1.0);
    }

    block_powers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let keep_from = ((block_powers.len() as f64) * 0.4).floor() as usize;
    let kept = &block_powers[keep_from.min(block_powers.len().saturating_sub(1))..];
    let gated_power = kept.iter().copied().sum::<f64>() / kept.len() as f64;
    let rms = gated_power.sqrt().max(1e-6);
    let target_gain = TARGET_RMS / rms;
    let peak_safe_gain = if peak > 0.0 {
        TARGET_PEAK / peak
    } else {
        target_gain
    };

    let max_boost = 10f64.powf(MAX_BOOST_DB / 20.0);
    let max_attenuation = 10f64.powf(MAX_ATTENUATION_DB / 20.0);
    let gain = target_gain
        .min(peak_safe_gain)
        .clamp(max_attenuation, max_boost);

    if (gain - 1.0).abs() < 0.05 {
        Ok(1.0)
    } else {
        Ok(gain as f32)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::testing::wav;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sc-audio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn gain_of(amplitude: f32) -> f32 {
        resolve_gain(&wav(4.0, 440.0, amplitude), None).unwrap()
    }

    #[test]
    fn quiet_tracks_are_boosted_up_to_the_limit() {
        let limit = 10f32.powf(MAX_BOOST_DB as f32 / 20.0);
        assert!((gain_of(0.02) - limit).abs() < 0.01);
    }

    #[test]
    fn loud_tracks_are_turned_down_up_to_the_limit() {
        let limit = 10f32.powf(MAX_ATTENUATION_DB as f32 / 20.0);
        assert!((gain_of(0.9) - limit).abs() < 0.01);
    }

    #[test]
    fn tracks_near_the_target_are_left_alone() {
        assert_eq!(gain_of(0.2), 1.0);
    }

    #[test]
    fn silence_is_not_amplified_past_the_limit() {
        let limit = 10f32.powf(MAX_BOOST_DB as f32 / 20.0);
        assert!(gain_of(0.0) <= limit + 0.01);
    }

    #[test]
    fn the_gain_is_measured_once_per_key() {
        let dir = temp_dir("gain");
        let cache = AnalysisCache::new(dir.clone(), "track:1".into());
        let bytes = wav(2.0, 440.0, 0.02);
        let measured = resolve_gain(&bytes, Some(&cache)).unwrap();
        assert!(measured > 2.0);
        cache.write(CACHE_EXTENSION, &format!("{CACHE_VERSION}:1.250000"));
        assert_eq!(resolve_gain(&bytes, Some(&cache)).unwrap(), 1.25);
        cache.write(CACHE_EXTENSION, "1:1.250000");
        assert!((resolve_gain(&bytes, Some(&cache)).unwrap() - measured).abs() < 1e-5);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn garbage_is_a_decode_error() {
        let bytes: Bytes = vec![1u8; 4096].into();
        assert!(matches!(resolve_gain(&bytes, None), Err(Error::Decode(_))));
    }
}
