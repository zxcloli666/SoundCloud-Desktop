use std::num::NonZero;
use std::time::Duration;

pub use sc_dsp::{EQ_BANDS, EQ_FREQS, EqParams};

pub type ChannelCount = NonZero<u16>;
pub type SampleRate = NonZero<u32>;

pub fn frames_in(duration: Duration, sample_rate: SampleRate) -> usize {
    (duration.as_secs_f64() * sample_rate.get() as f64) as usize
}
