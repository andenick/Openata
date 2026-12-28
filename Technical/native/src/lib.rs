//! The Openata library has separate host identities so existing sessions still use the original suite.
use ct_core::{Family, Kind, P, PluginDef, Processor};
use ct_ui::Plugin;
use serde_json::Value;
use std::sync::LazyLock;
mod catalogue;
mod fm;
mod guitar;
mod headroom;
mod layer;
mod multi;
mod play;
mod rack;
mod sampler;
mod view;

type Factory = fn() -> Box<dyn Processor>;
static FACTORIES: [Factory; 54] = include!(concat!(env!("OUT_DIR"), "/constructors.rs"));

struct Plan {
    slug: &'static str,
    params: &'static [P],
    sources: Vec<Source>,
    modes: bool,
    chain: bool,
    selector: Option<usize>,
}
impl Plan {
    fn index(&self, id: &str) -> Option<usize> {
        self.params.iter().position(|s| s.id == id)
    }
}
struct Source {
    def: &'static PluginDef,
    /// One destination slot per original control, plus polarity.
    routes: Vec<(usize, bool)>,
    enabled: Option<usize>,
}
fn construct<const I: usize>() -> Box<dyn Processor> {
    let plan = &CATALOGUE.0[I];
    rack::new(plan)
}
fn text(s: impl Into<String>) -> &'static str {
    Box::leak(s.into().into_boxed_str())
}
fn field(v: &Value, k: &str) -> &'static str {
    text(v[k].as_str().unwrap())
}
type Catalogue = (Vec<Plan>, Vec<&'static Plugin>);
static CATALOGUE: LazyLock<Catalogue> = LazyLock::new(|| {
    let doc: Value = serde_json::from_str(include_str!("../../docs/tools.json")).unwrap();
    doc["tools"]
        .as_array()
        .unwrap()
        .iter()
        .zip(FACTORIES)
        .map(|(t, new)| {
            let plan = catalogue::build(t);
            let kind = if t["kind"] == "instrument" {
                Kind::Instrument
            } else {
                Kind::Effect
            };
            let first = plan.sources.first().map(|s| s.def);
            let def = PluginDef {
                slug: plan.slug,
                name: field(t, "host_name"),
                kind,
                family: first
                    .map(|d| d.family)
                    .unwrap_or(if kind == Kind::Instrument { Family::Synth } else { Family::Motion }),
                tagline: field(t, "about"),
                guide: first.map(|d| d.guide).unwrap_or_else(|| field(t, "about")),
                params: plan.params,
                presets: &[],
                bank: catalogue::bank(&plan, t),
                meters: first.map_or(&[][..], |d| d.meters),
                sidechain: plan.sources.iter().any(|s| s.def.sidechain),
                new,
            };
            let plugin: &'static Plugin = Box::leak(Box::new(Plugin {
                def,
                hero: view::draw,
                hero_params: &[],
            }));
            (plan, plugin)
        })
        .unzip()
});
pub fn plugins() -> &'static [&'static Plugin] {
    &CATALOGUE.1
}
ct_plugin::export!(plugins());

#[cfg(test)]
mod tests;
