//! Realtime DSP building blocks for Klopfer.
//!
//! Synced from komponist's `sampler-core` (klang-studio/komponist, commit `7f8bcf5c`, 2026-11-28),
//! which began as a copy of this crate. Only this header differs from that copy, so a later sync
//! can take the files as they are; issue and PR numbers in the comments refer to komponist.
//!
//! Nothing in here depends on the plugin framework, so everything can be unit tested in isolation.
//! None of the `process`/`render` style functions allocate.

#[cfg(test)]
mod baseline_support;
pub mod biquad;
pub mod engine;
pub mod envelope;
pub mod interp;
pub mod layers;
#[cfg(test)]
mod lfo_baseline;
pub mod lofi;
pub mod modulation;
pub mod pad;
mod pitch;
mod playback;
pub mod sample;
pub mod slicing;
pub mod stretch;
pub mod svf;
mod voice;

pub use engine::{
    Engine, MAX_VOICES, NUM_OUTPUTS, NUM_PADS, NUM_SAMPLE_SLOTS, PADS_PER_BANK, SampleSource,
    slot_index,
};
pub use layers::{LayerInfo, LayerMode, NUM_LAYERS, PadLayers};
pub use modulation::{LfoShape, ModSlot, ModSource, ModTarget};
pub use pad::{EnvParams, FilterMode, PadParams, PadSettings};
pub use playback::{PlaybackDirection, PlaybackLoop, PlaybackRegion, SampleTrigger};
pub use sample::Sample;
