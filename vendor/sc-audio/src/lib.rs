mod analyser;
mod clock;
#[cfg(test)]
mod clock_tests;
mod crossfade;
mod declick;
mod decode;
pub mod effects;
mod engine;
pub mod eq;
mod error;
mod event;
#[cfg(test)]
mod headroom_tests;
pub mod master;
mod output;
mod pitch;
mod preview;
mod silence;
mod sound;
#[cfg(test)]
mod testing;
mod types;

pub use analyser::{Frame, NUM_BINS};
pub use clock::ClockSample;
pub use crossfade::{Crossfade, Curve};
pub use decode::{
    ByteStream, DecodeMonoError, FileByteStream, Input, MONO_16K_RATE, StartAt, decode_mono_16k,
    decode_mono_16k_bytes, decode_mono_16k_head, decode_mono_16k_head_bytes, is_ogg_opus,
};
pub use engine::{Engine, EngineConfig, LoadOptions, Loaded};
pub use error::Error;
pub use event::Event;
pub use output::{OutputDevice, OutputProbe, OutputTick, PowerMode, StepConfig};
pub use preview::{Preview, PreviewEvent, PreviewRequest};
pub use sc_audio_diag::{AudioSnapshot, AudioStats, AudioTraceRing, TraceEntry, TraceKind, WavTap};
pub use types::{EQ_BANDS, EQ_FREQS};
