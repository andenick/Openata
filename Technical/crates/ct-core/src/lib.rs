//! The contract every Common Tone plugin is written against.

pub mod camera;
pub mod clock;
mod def;
pub mod engine;
mod history;
mod library;
pub mod media;
pub mod movement;
mod param;
pub mod paths;
mod shared;
pub mod sync;
mod touch;
pub mod viz;

pub use def::{Family, Kind, MeterSpec, PluginDef, Preset};
pub use engine::{CHUNK, Ctx, Engine, Note, Processor, Ramp, Timed, Transport};
pub use param::{HostParam, ParamSpec, ParamSpec as P, Range, Refusal, Unit};
pub use history::{History, Sound};
pub use library::Entry;
pub use movement::{Movement, Route, Source};
pub use shared::{AgentStatus, AtomicF32, Capture, Edit, Recorder, Shared, access, now_ms, recording};
pub use touch::{Finger, Touch};
pub use viz::Viz;
pub use serde_json;

#[cfg(test)]
mod tests;
