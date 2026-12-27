//! Skew: a frequency shifter and ring modulator inside a feedback loop.

mod dsp;
pub mod picture;

use ct_core::*;
use ct_ui::Plugin;

const SYNCS: &[&str] = &["Free", "1/32", "1/16", "1/8T", "1/16D", "1/8", "1/4T", "1/8D", "1/4", "1/4D", "1/2"];
/// Quarter notes, for every entry after Free.
pub(crate) const SYNC_BEATS: [f64; 10] = [0.125, 0.25, 1.0 / 3.0, 0.375, 0.5, 2.0 / 3.0, 0.75, 1.0, 1.5, 2.0];

params! {
    SHIFT = P::skew("shift", "Shift", 0.0, 5000.0, 60.0, 0.4).unit(Unit::Hz).desc("Moves every partial by this many Hz. Under 2 Hz is slow swirling, 5 to 30 Hz is beating and roughness, above 50 Hz turns notes into bells and robots.");
    DIRECTION = P::choice("direction", "Direction", &["Up", "Down", "Ring"], 0).desc("Up and Down slide all partials one way. Ring goes both ways at once, the classic ring modulator.");
    FEEDBACK = P::pct("feedback", "Feedback", 0.6).desc("Sends the shifted sound round again, shifting it further each time. More gives longer spirals and deeper swirls. A limiter keeps it from running away.");
    DELAY = P::skew("delay", "Delay", 0.5, 2000.0, 60.0, 4.0).unit(Unit::Ms).desc("Time for one round of the loop. Under 15 ms is a flanger that never turns back, longer makes echoes that climb or sink.");
    MOTION = P::pct("motion", "Motion", 0.0).desc("Lets the LFO swing the shift, at 100 % between zero and double.");
    TONE = P::bipolar("tone", "Tone", 0.0).desc("Filter inside the loop. Left makes every round darker, right makes it thinner.");
    WIDTH = P::pct("width", "Width", 0.3).desc("Difference between left and right. At 50 % the right side does not shift, at 100 % it shifts the opposite way. In Ring it turns the phase between the sides.");
    MIX = P::pct("mix", "Mix", 0.5).desc("Balance of original and shifted sound. 50 % swirls most, 100 % is the pure shift.");
    LFO_RATE = P::log("lfo_rate", "LFO rate", 0.02, 20.0, 0.25).unit(Unit::Hz).group("Motion").desc("Speed of the LFO that Motion brings in.");
    LFO_SHAPE = P::choice("lfo_shape", "LFO shape", &["Sine", "Triangle", "Ramp", "Wander", "Steps"], 0).group("Motion").desc("Sine and Triangle swing, Ramp climbs and drops, Wander drifts at random, Steps jumps at random.");
    FOLLOW = P::bipolar("follow", "Follow level", 0.0).group("Motion").desc("Loud playing pushes the shift up to four octaves higher, or lower to the left. Good on drums and plucks.");
    SYNC = P::choice("delay_sync", "Delay sync", SYNCS, 0).group("Loop").desc("Locks the loop to a note length. Free uses the Delay knob.");
    LATE = P::toggle("delay_first", "Echo only", false).group("Loop").desc("On: the shifted sound arrives after the delay, as an echo. Off: it starts at once and only its repeats are delayed.");
    LOW = P::hz("low_bypass", "Low bypass", 20.0, 500.0, 20.0).group("Loop").desc("Below this frequency the sound passes unshifted, which keeps bass in tune. 20 Hz is off.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "skew",
        name: "Skew",
        kind: Kind::Effect,
        family: Family::Pitch,
        tagline: "Frequency shifter and ring modulator with a feedback loop",
        guide: "Use Skew for endless flanging, inharmonic colour and spiral echoes. It adds a fixed number of Hz to every partial, so unlike a pitch shifter it breaks harmonic relations: notes stay in tune only below about 3 Hz. Three starting points. Swirl: shift 0.1 to 1 Hz, delay 2 to 10 ms, feedback 50 to 80 %, mix 50 %. Clang: shift 80 to 800 Hz, feedback 0, mix 100 %, or direction Ring. Spiral echo: delay_first on, delay 200 to 500 ms or synced, shift 5 to 40 Hz, feedback 50 to 75 %, mix 30 %, tone left. Raise low_bypass to about 150 Hz to keep bass solid. With Width above 0 and a shift of a few Hz the sound wanders between the sides; in mono that becomes tremolo, so check mono.",
        params: PARAMS,
        presets: &[
            Preset { name: "Endless rise", desc: "Barber-pole flanger that climbs forever; pads, noise, guitars", values: &[("shift", 0.22), ("feedback", 0.78), ("delay", 2.6), ("width", 0.12)] },
            Preset { name: "Slow undertow", desc: "The same illusion sinking, darker and wider", values: &[("shift", 0.12), ("direction", 1.0), ("feedback", 0.7), ("delay", 7.5), ("tone", -0.25), ("width", 0.6)] },
            Preset { name: "Spiral echo", desc: "Synced echoes that creep upwards and darken", values: &[("shift", 14.0), ("feedback", 0.68), ("delay_sync", 7.0), ("delay_first", 1.0), ("tone", -0.3), ("mix", 0.35), ("width", 0.2)] },
            Preset { name: "Falling echo", desc: "Echoes that sink and widen, for dub sends", values: &[("shift", 32.0), ("direction", 1.0), ("feedback", 0.75), ("delay_sync", 5.0), ("delay_first", 1.0), ("tone", -0.45), ("mix", 0.4), ("width", 0.35), ("low_bypass", 90.0)] },
            Preset { name: "Metal drums", desc: "Turns toms and hats into struck metal, kick stays put", values: &[("shift", 210.0), ("feedback", 0.35), ("delay", 3.0), ("mix", 0.7), ("low_bypass", 130.0), ("width", 0.15)] },
            Preset { name: "Robot voice", desc: "Ring modulation just low enough to keep words clear", values: &[("shift", 48.0), ("direction", 2.0), ("feedback", 0.0), ("mix", 1.0), ("width", 0.0)] },
            Preset { name: "Bell maker", desc: "High ring modulation: electric piano and guitar become bells", values: &[("shift", 640.0), ("direction", 2.0), ("feedback", 0.25), ("delay", 9.0), ("tone", -0.2), ("mix", 0.55), ("width", 0.4)] },
            Preset { name: "Nervous radio", desc: "Random steps of shift over a thin loop, like a detuned receiver", values: &[("shift", 330.0), ("motion", 0.9), ("lfo_rate", 7.0), ("lfo_shape", 4.0), ("feedback", 0.45), ("delay", 22.0), ("tone", 0.45), ("mix", 0.85)] },
            Preset { name: "Hit harder, go higher", desc: "Louder playing shifts further; percussion with an answer", values: &[("shift", 24.0), ("follow", 0.8), ("feedback", 0.4), ("delay", 45.0), ("mix", 0.6), ("low_bypass", 110.0)] },
            Preset { name: "Two ways at once", desc: "Left rises while right sinks: wide movement without chorus", values: &[("shift", 0.6), ("feedback", 0.25), ("delay", 12.0), ("width", 1.0), ("mix", 0.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "shift_left", unit: "Hz", desc: "Shift on the left right now, with LFO and level follower. Negative is down." },
            MeterSpec { slot: 1, id: "shift_right", unit: "Hz", desc: "Shift on the right right now." },
            MeterSpec { slot: 2, id: "loop_limit", unit: "dB", desc: "How much the loop limiter turns feedback down. Below -6 dB the loop is feeding itself." },
        ],
        sidechain: false,
        new: || Box::new(dsp::Skew::new()),
    },
    hero: picture::hero,
    hero_params: &[],
};
