//! The contract every Common Tone plugin is written against.

mod def;
pub mod engine;
mod history;
mod param;
pub mod paths;
mod shared;
pub mod sync;
pub mod viz;

pub use def::{Family, Kind, MeterSpec, PluginDef, Preset};
pub use engine::{CHUNK, Ctx, Engine, Note, Processor, Ramp, Timed, Transport};
pub use param::{ParamSpec, ParamSpec as P, Range, Refusal, Unit};
pub use history::History;
pub use shared::{AgentStatus, AtomicF32, Capture, Edit, Shared, access, now_ms};
pub use viz::Viz;
pub use serde_json;

#[cfg(test)]
mod tests;
