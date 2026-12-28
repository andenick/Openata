use crate::main_thread::{Host, Main, Wrapper};
use clack_extensions::clap_wrapper::{
    auv2::{PluginFactoryAsAUv2Impl, PluginFactoryAsAUv2Wrapper, PluginInfoAsAUv2},
    vst3::{PluginFactoryAsVST3Impl, PluginFactoryAsVST3Wrapper, PluginInfoAsVST3},
};
use clack_plugin::{entry::prelude::*, plugin::features, host::HostInfo, prelude::PluginDescriptor};
use ct_core::{Family, Kind, PluginDef};
use std::{ffi::CStr, marker::PhantomData};

/// The plugins one library contains.
pub trait Source: Send + Sync + 'static {
    fn plugins() -> &'static [&'static ct_ui::Plugin];
}

pub struct Suite<S: Source> {
    clap: PluginFactoryWrapper<Factory<S>>,
    vst3: PluginFactoryAsVST3Wrapper<Factory<S>>,
    au: PluginFactoryAsAUv2Wrapper<Factory<S>>,
}

#[cfg(feature = "agent")]
impl<S: Source> Drop for Suite<S> {
    /// The host is done with the library and may unload it next, so no thread of ours may be left.
    fn drop(&mut self) {
        ct_bridge::shutdown();
    }
}

struct Factory<S> {
    descriptors: Vec<PluginDescriptor>,
    source: PhantomData<S>,
}

impl<S: Source> Entry for Suite<S> {
    fn new(_bundle: Option<&CStr>) -> Result<Self, EntryLoadError> {
        let openata = S::plugins().first().is_some_and(|p| p.def.clap_id().starts_with("org.openata."));
        let vendor = if openata { c"Openata" } else { c"Common Tone" };
        Ok(Self {
            clap: PluginFactoryWrapper::new(Factory::new()),
            vst3: PluginFactoryAsVST3Wrapper::new(Some(vendor), None, None, Factory::new()),
            au: PluginFactoryAsAUv2Wrapper::new(if openata { c"OpNa" } else { c"CmTn" }, vendor, Factory::new()),
        })
    }
    fn declare_factories<'a>(&'a self, b: &mut EntryFactories<'a>) {
        b.register_factory(&self.clap).register_factory(&self.vst3).register_factory(&self.au);
    }
}

fn descriptor(def: &PluginDef) -> PluginDescriptor {
    use features::*;
    let kind = match def.kind {
        Kind::Effect => AUDIO_EFFECT,
        Kind::Instrument => INSTRUMENT,
        Kind::Midi => NOTE_EFFECT,
    };
    let family: &[&CStr] = match def.family {
        Family::Dynamics => &[COMPRESSOR],
        Family::Tone => &[EQUALIZER, FILTER],
        Family::Colour => &[DISTORTION],
        Family::Space => &[REVERB, DELAY],
        Family::Motion => &[CHORUS, PHASER],
        Family::Pitch => &[PITCH_SHIFTER],
        Family::Utility => &[UTILITY, MIXING],
        Family::Synth => &[SYNTHESIZER],
        Family::Drum => &[DRUM],
        Family::Midi => &[],
    };
    PluginDescriptor::new(&def.clap_id(), def.name)
        .with_vendor(if def.clap_id().starts_with("org.openata.") { "Openata" } else { crate::VENDOR })
        .with_version(env!("CARGO_PKG_VERSION"))
        .with_description(def.tagline)
        .with_features(std::iter::once(kind).chain(family.iter().copied()).chain([STEREO]))
}

impl<S: Source> Factory<S> {
    fn new() -> Self {
        Self { descriptors: S::plugins().iter().map(|p| descriptor(&p.def)).collect(), source: PhantomData }
    }
}

impl<S: Source> PluginFactoryImpl for Factory<S> {
    fn plugin_count(&self) -> u32 {
        self.descriptors.len() as u32
    }
    fn plugin_descriptor(&self, index: u32) -> Option<&PluginDescriptor> {
        self.descriptors.get(index as usize)
    }
    fn create_plugin<'a>(&'a self, host: HostInfo<'a>, id: &CStr) -> Option<PluginInstance<'a>> {
        let i = self.descriptors.iter().position(|d| d.id() == Some(id))?;
        let plugin = S::plugins()[i];
        Some(PluginInstance::new::<Wrapper>(
            host,
            &self.descriptors[i],
            move |host| Ok(Host::new(host, plugin)),
            |host, shared| Ok(Main::new(host, shared)),
        ))
    }
}

impl<S: Source> PluginFactoryAsVST3Impl for Factory<S> {
    fn get_vst3_info(&self, _index: u32) -> Option<&PluginInfoAsVST3<'_>> {
        // The wrapper's defaults are what we want: a component id hashed from the CLAP id, and
        // categories from the features.
        None
    }
}

/// The plugin's four-character Audio Unit type.
pub fn au_type(def: &PluginDef) -> &'static str {
    match def.kind {
        Kind::Effect => "aufx",
        Kind::Instrument => "aumu",
        Kind::Midi => "aumi",
    }
}
/// The plugin's four-character Audio Unit subtype, derived from the slug so it never changes.
pub fn au_subtype(def: &PluginDef) -> String {
    let mut h = def.slug.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    (0..4)
        .map(|_| {
            let c = b"abcdefghijklmnopqrstuvwxyz0123456789"[(h % 36) as usize];
            h /= 36;
            c as char
        })
        .collect()
}
impl<S: Source> PluginFactoryAsAUv2Impl for Factory<S> {
    fn get_auv2_info(&self, index: u32) -> Option<PluginInfoAsAUv2> {
        let def = &S::plugins().get(index as usize)?.def;
        Some(PluginInfoAsAUv2::new(au_type(def), &au_subtype(def)))
    }
}
