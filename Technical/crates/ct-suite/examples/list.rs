//! Prints what the packaging script needs to know about each plugin, as JSON.
use ct_core::serde_json::{Value, json};
fn main() {
    let all: Vec<Value> = ct_registry::all()
        .iter()
        .map(|p| {
            let d = &p.def;
            json!({ "slug": d.slug, "name": d.name, "id": d.clap_id(), "tagline": d.tagline, "family": d.family.name(),
                    "params": d.params.len(), "presets": d.library().len(), "au_type": ct_plugin::au_type(d),
                    "au_subtype": ct_plugin::au_subtype(d), "au_vendor": ct_plugin::AU_VENDOR })
        })
        .collect();
    println!("{}", Value::Array(all));
}
