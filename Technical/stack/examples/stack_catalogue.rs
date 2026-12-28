//! Export the actual plug-in's defaults, saved Rack states and plain Max settings.
use ct_core::Shared;
use serde_json::{Value, json};

fn main() {
    let d = &openata_stack::plugins()[0].def;
    let slots = d
        .params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let host = p.host.expect("every Stack knob has a host binding");
            json!({"id": p.id, "number": p.host_id(i).unwrap(), "name":p.name,
               "default":p.default,"min":p.min(),"max":p.max(),"steps":p.steps(),
               "automatable": host.automatable})
        })
        .collect::<Vec<_>>();
    let (bank, errors) = d.read_library();
    assert!(errors.is_empty(), "{errors:?}");
    let presets = bank
        .iter()
        .map(|entry| {
            let sh = Shared::new(d.params);
            sh.apply_sound("Export", &entry.sound, None);
            let state = d.save(&sh);
            assert_eq!(d.load(&state).unwrap(), sh.snapshot());
            json!({"name":entry.name, "controls":state["params"], "state":state})
        })
        .collect::<Vec<_>>();
    let effects = (0..=d.params[9].steps().unwrap())
        .map(|i| d.params[9].format(i as f32))
        .collect::<Vec<_>>();
    let doc: Value = json!({"format":1, "tool":d.slug, "id":d.clap_id(), "slots":slots, "effects":effects, "presets":presets});
    println!("{}", serde_json::to_string_pretty(&doc).unwrap());
}
