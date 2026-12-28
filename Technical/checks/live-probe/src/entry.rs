//! The list of plugins in this file.

use crate::frame::{Frame, FrameHost, FrameMain};
use crate::plugins;
use clack_extensions::clap_wrapper::vst3::{PluginFactoryAsVST3Impl, PluginFactoryAsVST3Wrapper, PluginInfoAsVST3};
use clack_plugin::{entry::prelude::*, host::HostInfo, plugin::features::*, prelude::PluginDescriptor};
use ct_core::Kind;
use std::ffi::CStr;

pub struct Entry {
    clap: PluginFactoryWrapper<Factory>,
    vst3: PluginFactoryAsVST3Wrapper<Factory>,
}
impl clack_plugin::entry::Entry for Entry {
    fn new(_bundle: Option<&CStr>) -> Result<Self, EntryLoadError> {
        Ok(Self {
            clap: PluginFactoryWrapper::new(Factory::new()),
            vst3: PluginFactoryAsVST3Wrapper::new(Some(c"Openata"), None, None, Factory::new()),
        })
    }
    fn declare_factories<'a>(&'a self, b: &mut EntryFactories<'a>) {
        b.register_factory(&self.clap).register_factory(&self.vst3);
    }
}

struct Factory(Vec<PluginDescriptor>);
impl Factory {
    fn new() -> Self {
        let descriptor = |p: &plugins::Probe| {
            let def = &p.plugin.def;
            let kind: &[&CStr] = if def.kind == Kind::Instrument { &[INSTRUMENT, SYNTHESIZER, STEREO] } else { &[AUDIO_EFFECT, UTILITY, STEREO] };
            PluginDescriptor::new(p.id, def.name)
                .with_vendor(p.maker)
                .with_version(env!("CARGO_PKG_VERSION"))
                .with_description(def.tagline)
                .with_features(kind.iter().copied())
        };
        Self(plugins::all().iter().map(descriptor).collect())
    }
}
impl PluginFactoryImpl for Factory {
    fn plugin_count(&self) -> u32 {
        self.0.len() as u32
    }
    fn plugin_descriptor(&self, index: u32) -> Option<&PluginDescriptor> {
        self.0.get(index as usize)
    }
    fn create_plugin<'a>(&'a self, host: HostInfo<'a>, id: &CStr) -> Option<PluginInstance<'a>> {
        let i = self.0.iter().position(|d| d.id() == Some(id))?;
        let probe = &plugins::all()[i];
        Some(PluginInstance::new::<Frame>(host, &self.0[i], move |h| Ok(FrameHost::new(h, probe)), |h, s| Ok(FrameMain::new(h, s))))
    }
}
impl PluginFactoryAsVST3Impl for Factory {
    fn get_vst3_info(&self, _index: u32) -> Option<&PluginInfoAsVST3<'_>> {
        None
    }
}
