#[cfg(not(target_os = "android"))]
mod batch;
#[cfg(not(target_os = "android"))]
mod exact;
#[cfg(not(target_os = "android"))]
mod listener;
mod resample;
#[cfg(not(target_os = "android"))]
mod spoken;
#[cfg(not(target_os = "android"))]
mod streaming;
mod wav;

#[cfg(target_os = "android")]
mod listener_android;

#[cfg(not(target_os = "android"))]
pub use exact::ExactKind;
#[cfg(target_os = "android")]
pub use listener_android::ExactKind;

#[cfg(not(target_os = "android"))]
pub use listener::{Event, Listener, Model, Options};
#[cfg(target_os = "android")]
pub use listener_android::{Event, Listener, Model, Options};

pub use resample::to_16k;
pub use wav::read_mono;

pub const SAMPLE_RATE: i32 = 16_000;
