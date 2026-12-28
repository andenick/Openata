//! Openata FX Stack is a separate insert. Slot identity and signal order are independent.
use ct_core::{Family, HostParam, Kind, P, PluginDef, Preset};
use ct_ui::Plugin;
use std::sync::LazyLock;

mod dsp;
#[cfg(test)]
mod tests;
mod view;

const N: usize = 6;
const MIX: usize = 6;
const OUTPUT: usize = 7;
const ORDER: usize = 8;
const COUNT: usize = 9 + 4 * N;
const SLOT: [&str; N] = ["A", "B", "C", "D", "E", "F"];
const FX: [&str; 9] = [
    "Drive",
    "Low pass",
    "Chorus",
    "Echo",
    "Room",
    "Pulse",
    "Width",
    "Compressor",
    "Crush",
];
const DIVISION: [&str; 7] = ["1/16", "1/8", "1/8 dot", "1/4", "1/4 dot", "1/2", "Bar"];
const BEATS: [f32; 6] = [0.25, 0.5, 0.75, 1., 1.5, 2.];
fn division(a: f32) -> usize {
    ((a * 6.).round() as usize).min(6)
}
fn base(slot: usize) -> usize {
    9 + slot * 4
}
fn text(s: String) -> &'static str {
    s.leak()
}

// A Lehmer code gives each legal order exactly one value. No duplicate or
// missing slot can occur, even mid-restore or after an invalid host gesture.
const WEIGHT: [usize; N] = [120, 24, 6, 2, 1, 1];
fn decode(mut code: usize) -> [usize; N] {
    let mut order = [0, 1, 2, 3, 4, 5];
    code = code.min(719);
    for (i, w) in WEIGHT.into_iter().enumerate() {
        let n = code / w;
        order[i..=i + n].rotate_right(1);
        code %= w;
    }
    order
}
fn encode(order: [usize; N]) -> usize {
    (0..N)
        .map(|i| WEIGHT[i] * order[i + 1..].iter().filter(|&&s| s < order[i]).count())
        .sum()
}

fn parameters() -> &'static [P] {
    let mut p = Vec::with_capacity(COUNT);
    for (i, id) in SLOT.into_iter().enumerate() {
        p.push(
            P::pct(
                text(format!("{}_mix", id.to_lowercase())),
                text(format!("Mix {id}")),
                [0.32, 0.5, 0.23, 0.19, 0.16, 0.48][i],
            )
            .desc("Blend this slot with its input. The letter stays with the effect."),
        );
    }
    p.push(P::pct("mix", "Stack mix", 1.).desc("Crossfade the full stack with the untouched input."));
    p.push(P::db("output", "Output", -36., 6., 0.).desc("Trim both channels after the final blend."));
    p.push(
        P::int("order", "Signal order", 0, 719, 0)
            .desc("Use the arrows to change signal order without moving automation."),
    );
    for (i, id) in SLOT.into_iter().enumerate() {
        let key = |field: &str| text(format!("{}_{field}", id.to_lowercase()));
        let name = |label: &str| text(format!("{id} {label}"));
        p.push(
            P::choice(key("effect"), name("Effect"), &FX, [0, 7, 2, 3, 4, 6][i])
                .desc("Choose the processor in this slot. The same effect can appear several times."),
        );
        p.push(P::toggle(key("on"), name("On"), true).desc("Bypass this slot without changing its controls."));
        p.push(
            P::pct(key("x"), name("Control 1"), [0.28, 0.45, 0.32, 0.4, 0.45, 0.6][i])
                .desc("First control of the selected effect. Its function is shown on the row."),
        );
        p.push(
            P::pct(key("y"), name("Control 2"), [0.75, 0.35, 0.5, 0.41, 0.6, 0.5][i])
                .desc("Second control of the selected effect. Its function is shown on the row."),
        );
    }
    for (i, k) in p.iter_mut().enumerate() {
        k.host = Some(Box::leak(Box::new(HostParam {
            number: Some(1000 + i as u32 * 10),
            automatable: i != ORDER,
            modes: 0,
            defaults: &[],
            targets: &[],
        })));
    }
    p.leak()
}
const PRESETS: &[Preset] = &[
    Preset {
        name: "Studio path",
        desc: "Soft drive, gentle compression and a short stereo ambience.",
        values: &[],
    },
    Preset {
        name: "Blank canvas",
        desc: "Start dry and turn on one letter at a time.",
        values: &[
            ("a_on", 0.),
            ("b_on", 0.),
            ("c_on", 0.),
            ("d_on", 0.),
            ("e_on", 0.),
            ("f_on", 0.),
        ],
    },
    Preset {
        name: "Two clocks",
        desc: "Eighth and dotted eighth echoes in series.",
        values: &[
            ("a_on", 0.),
            ("b_on", 0.),
            ("c_effect", 3.),
            ("c_x", 0.2),
            ("c_mix", 0.42),
            ("d_mix", 0.39),
            ("e_mix", 0.1),
        ],
    },
    Preset {
        name: "Night radio",
        desc: "Reduce the resolution before cutting the top end.",
        values: &[
            ("a_effect", 8.),
            ("a_x", 0.8),
            ("a_y", 0.19),
            ("a_mix", 0.8),
            ("b_effect", 1.),
            ("b_x", 0.63),
            ("b_mix", 1.),
            ("c_on", 0.),
            ("d_on", 0.),
            ("e_mix", 0.1),
            ("f_x", 0.1),
        ],
    },
    Preset {
        name: "Breathing room",
        desc: "A quarter-note pulse follows the reverb.",
        values: &[
            ("a_on", 0.),
            ("b_on", 0.),
            ("c_on", 0.),
            ("d_on", 0.),
            ("e_mix", 0.55),
            ("e_x", 0.8),
            ("f_effect", 5.),
            ("f_x", 0.5),
            ("f_mix", 1.),
            ("f_y", 0.94),
        ],
    },
    Preset {
        name: "Soft edges",
        desc: "Compress before drive and let the stereo field drift.",
        values: &[
            ("order", 120.),
            ("a_x", 0.55),
            ("c_mix", 0.45),
            ("c_x", 0.21),
            ("d_on", 0.),
            ("f_x", 0.73),
        ],
    },
    Preset {
        name: "Pad play",
        desc: "Studio path with each wet blend at ten percent.",
        values: &[
            ("a_mix", 0.1),
            ("b_mix", 0.1),
            ("c_mix", 0.1),
            ("d_mix", 0.1),
            ("e_mix", 0.1),
            ("f_mix", 0.1),
        ],
    },
];

pub static PLUGIN: LazyLock<Plugin> = LazyLock::new(|| Plugin {
    def: PluginDef {
        slug: "fx-stack",
        name: "Openata FX Stack",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Six stereo effects in the order you choose",
        guide: "Sound flows from top to bottom. Click an effect to replace it and drag values up or down. The arrows move a letter with its settings. Wet blends each effect with its input. Stack mix and Output finish the chain. Echo and Pulse follow the clock. Switching effects clears that slot’s tail.",
        params: parameters(),
        presets: PRESETS,
        bank: "",
        meters: &[],
        sidechain: false,
        new: dsp::new,
    },
    hero: view::draw,
    hero_params: &[0..COUNT],
});
pub fn plugins() -> &'static [&'static Plugin] {
    static ALL: LazyLock<[&'static Plugin; 1]> = LazyLock::new(|| [&*PLUGIN]);
    &*ALL
}
ct_plugin::export!(plugins());
