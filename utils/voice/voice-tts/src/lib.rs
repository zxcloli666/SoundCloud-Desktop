#[cfg(not(target_os = "android"))]
mod kokoro;
#[cfg(target_os = "android")]
mod android;

#[cfg(not(target_os = "android"))]
pub use kokoro::{Kokoro, Spoken};
#[cfg(target_os = "android")]
pub use android::{Kokoro, Spoken};
