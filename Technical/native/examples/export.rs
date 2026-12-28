//! Write a machine-readable Rack and preset catalogue to stdout.
use ct_core::Shared;
use serde_json::{Value, json};

fn main() {
    let ids_only = std::env::args().any(|s| s == "--ids");
    let tools: Vec<Value> = openata::plugins()
        .iter()
        .map(|plugin| {
            let d = &plugin.def;
            let slots: Vec<Value> = d
                .params
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    p.host_id(i)
                        .map(|number| json!({"id":p.id,"number":number,"name":p.name,"entries":p.steps().map(|n|n+1)}))
                })
                .collect();
            let mut t = json!({"tool":d.slug,"id":d.clap_id(),"slots":slots});
            if !ids_only {
                let sounds = d.library();
                let bank: Value = serde_json::from_str(d.bank).unwrap();
                let mut presets = vec![];
                for e in std::iter::once(None).chain(sounds.iter().map(Some)) {
                    let sh = Shared::new(d.params);
                    let mut name = "Default";
                    let mut origin = Value::Null;
                    if let Some(e) = e {
                        sh.apply_sound("Export", &e.sound, None);
                        name = &e.name;
                        origin = bank["presets"].as_array().unwrap().iter().find(|p| p["name"] == name).unwrap()["origin"].clone();
                    }
                    presets.push(json!({"name":name,"state":d.save(&sh),"knobs":&sh.snapshot()[..d.params.len()],"origin":origin}));
                }
                t["presets"] = Value::Array(presets);
            }
            t
        })
        .collect();
    let doc = json!({"format":1,"tools":tools});
    if ids_only {
        println!("{}", serde_json::to_string_pretty(&doc).unwrap());
    } else {
        println!("{doc}");
    }
}
