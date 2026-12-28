//! Wraps Common Tone plugins as CLAP, and through `clap-wrapper` as VST3 and Audio Unit.
//!
//! A plugin library is one line: `ct_plugin::export!(&[&ct_keel::PLUGIN]);`

mod audio;
mod timeline;
mod entry;
mod main_thread;
mod pace;
#[cfg(test)]
mod tests;
mod window;

pub use clack_plugin;
pub use clap_wrapper;
pub use entry::{Source, Suite, au_subtype, au_type};

pub const VENDOR: &str = "Common Tone";
/// Audio Unit manufacturer code.
pub const AU_VENDOR: &str = "CmTn";

/// Exports CLAP, VST3 and (on macOS) Audio Unit entry points for a list of plugins.
#[macro_export]
macro_rules! export {
    ($plugins:expr) => {
        pub struct CommonTonePlugins;
        impl $crate::Source for CommonTonePlugins {
            fn plugins() -> &'static [&'static ::ct_ui::Plugin] {
                $plugins
            }
        }
        use $crate::clack_plugin;
        $crate::clack_plugin::clack_export_entry!($crate::Suite<CommonTonePlugins>);
        $crate::clap_wrapper::export_vst3!();
        #[cfg(target_os = "macos")]
        $crate::clap_wrapper::export_auv2!();
    };
}
