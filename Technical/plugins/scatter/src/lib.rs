//! Scatter: a sixteen-step pattern of buffer effects that repeats exactly with the bar.

mod dsp;
pub mod pattern;
mod picture;
mod tape;

use ct_core::*;
use ct_ui::Plugin;
use pattern::{FX, RATES, SIZES};

params! {
    CHANCE = P::pct("chance", "Chance", 1.0).smooth(0.0).desc("How likely each drawn effect is to happen. At 100 % the pattern plays as drawn. Skipped steps show faintly.");
    RATE = P::choice("repeat", "Repeat", RATES, 4).desc("Speed of repeats and gates, as a note length. Each step's Amount makes it up to four times slower or faster.");
    LENGTH = P::lin("length", "Length", 0.05, 1.0, 1.0).unit(Unit::Percent).desc("How much of each repeat is heard. Shorter leaves gaps, down to clicks and pops.");
    PITCH = P::int("pitch", "Pitch", -12, 12, 0).unit(Unit::Semi).desc("Pitch change added with every repeat, so rolls climb or fall like a staircase. Limited to two octaves.");
    FADE = P::bipolar("fade", "Fade", -0.25).smooth(0.0).desc("Level along a run of repeats. Left lets them die away, right builds them up, by as much as 30 dB.");
    MUTATE = P::pct("mutate", "Mutate", 0.0).smooth(0.0).desc("Lets the seed replace steps with effects of its own. A little varies your pattern, 100 % writes a new one.");
    SEED = P::int("seed", "Seed", 1, 99, 1).desc("Picks one of 99 fixed sets of random choices for Chance, Mutate and Jump. The same seed always gives the same result.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Balance between the original and the scattered sound. At 0 % the sound is untouched.");
    STEPS = P::int("steps", "Steps", 1, 16, 16).group("Pattern").desc("Pattern length. Odd numbers drift against the bar unless Restart is set.");
    SIZE = P::choice("step_size", "Step size", SIZES, 2).group("Pattern").desc("Length of one step. 16 steps of 1/16 make one bar.");
    VARIATION = P::choice("variation", "Variation", &["Same", "2 cycles", "4 cycles", "8 cycles"], 0).group("Pattern").desc("Same makes identical random choices every time round. The others make new ones each cycle and start over after 2, 4 or 8.");
    RESTART = P::choice("restart", "Restart", &["Off", "1 bar", "2 bars", "4 bars"], 0).group("Pattern").desc("Sends the pattern back to step 1 on the bar line, so odd lengths stay in place.");
    SWING = P::pct("swing", "Swing", 0.0).smooth(0.0).group("Pattern").desc("Delays every other step, by up to half a step.");
    JOIN = P::toggle("join", "Join steps", true).group("Pattern").desc("On: neighbours with the same effect become one long gesture. Off: every step starts afresh.");
    SMOOTH = P::skew("smooth", "Smooth", 0.3, 40.0, 5.0, 3.0).unit(Unit::Ms).group("Sound").desc("Blend at every cut. It ends on the beat, so attacks stay sharp. Raise it for pads, lower it for grit.");
    LOW = P::hz("low_bypass", "Low bypass", 20.0, 500.0, 20.0).group("Sound").desc("Below this frequency the original plays on, which keeps a kick or bass steady. 20 Hz is off.");
    FX1 = P::choice("fx_1", "Step 1", FX, 0).desc("What step 1 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX2 = P::choice("fx_2", "Step 2", FX, 0).desc("What step 2 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX3 = P::choice("fx_3", "Step 3", FX, 0).desc("What step 3 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX4 = P::choice("fx_4", "Step 4", FX, 1).desc("What step 4 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX5 = P::choice("fx_5", "Step 5", FX, 0).desc("What step 5 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX6 = P::choice("fx_6", "Step 6", FX, 0).desc("What step 6 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX7 = P::choice("fx_7", "Step 7", FX, 2).desc("What step 7 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX8 = P::choice("fx_8", "Step 8", FX, 2).desc("What step 8 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX9 = P::choice("fx_9", "Step 9", FX, 0).desc("What step 9 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX10 = P::choice("fx_10", "Step 10", FX, 5).desc("What step 10 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX11 = P::choice("fx_11", "Step 11", FX, 0).desc("What step 11 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX12 = P::choice("fx_12", "Step 12", FX, 6).desc("What step 12 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX13 = P::choice("fx_13", "Step 13", FX, 1).desc("What step 13 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX14 = P::choice("fx_14", "Step 14", FX, 1).desc("What step 14 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX15 = P::choice("fx_15", "Step 15", FX, 1).desc("What step 15 does to the sound. Neighbours with the same effect join into one longer gesture.");
    FX16 = P::choice("fx_16", "Step 16", FX, 1).desc("What step 16 does to the sound. Neighbours with the same effect join into one longer gesture.");
    AMT1 = P::pct("amount_1", "Amount 1", 0.5).smooth(0.0).desc("Strength of step 1. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT2 = P::pct("amount_2", "Amount 2", 0.5).smooth(0.0).desc("Strength of step 2. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT3 = P::pct("amount_3", "Amount 3", 0.5).smooth(0.0).desc("Strength of step 3. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT4 = P::pct("amount_4", "Amount 4", 0.5).smooth(0.0).desc("Strength of step 4. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT5 = P::pct("amount_5", "Amount 5", 0.5).smooth(0.0).desc("Strength of step 5. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT6 = P::pct("amount_6", "Amount 6", 0.5).smooth(0.0).desc("Strength of step 6. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT7 = P::pct("amount_7", "Amount 7", 0.5).smooth(0.0).desc("Strength of step 7. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT8 = P::pct("amount_8", "Amount 8", 0.5).smooth(0.0).desc("Strength of step 8. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT9 = P::pct("amount_9", "Amount 9", 0.5).smooth(0.0).desc("Strength of step 9. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT10 = P::pct("amount_10", "Amount 10", 0.25).smooth(0.0).desc("Strength of step 10. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT11 = P::pct("amount_11", "Amount 11", 0.5).smooth(0.0).desc("Strength of step 11. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT12 = P::pct("amount_12", "Amount 12", 0.5).smooth(0.0).desc("Strength of step 12. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT13 = P::pct("amount_13", "Amount 13", 0.25).smooth(0.0).desc("Strength of step 13. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT14 = P::pct("amount_14", "Amount 14", 0.25).smooth(0.0).desc("Strength of step 14. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT15 = P::pct("amount_15", "Amount 15", 0.5).smooth(0.0).desc("Strength of step 15. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
    AMT16 = P::pct("amount_16", "Amount 16", 0.75).smooth(0.0).desc("Strength of step 16. Repeat, Gate: faster. Reverse: faster. Slow: slower. Stop: brakes sooner. Jump: reaches further back. Crush, Sweep: deeper.");
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "scatter",
        name: "Scatter",
        kind: Kind::Effect,
        family: Family::Motion,
        tagline: "Step pattern of repeats, reverses, stops and jumps",
        guide: "Use Scatter to break up a drum loop, vocal or pad in time with the song. Each of 16 steps (fx_1 to fx_16) holds an effect: Thru leaves the sound alone, Repeat loops the start of the step, Reverse plays back what was just heard, Slow and Stop brake the tape, Jump replays an earlier step, Gate chops, Crush lowers bits and rate, Sweep closes a filter, Mute is silent. amount_1 to amount_16 set each step's strength; 50 % is typical. Equal neighbours join into one gesture, so four Repeat steps make one roll, and rising amounts make it speed up. Keep most steps on Thru: two to six active steps in the second half of the bar usually work best. Repeat sets the base rate, Pitch and Fade shape rolls. For variety set Mutate to 20 to 40 % and Variation to 4 cycles, then step through Seed. The result depends only on settings and song position, so it repeats exactly and renders as heard. Raise low_bypass to about 150 Hz to keep a kick and bass steady.",
        params: PARAMS,
        presets: &[
            Preset { name: "End of bar fill", desc: "Beat plays untouched, then a roll that speeds up into the next bar", values: &[("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 0.0), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_12", 0.0), ("fade", 0.35)] },
            Preset { name: "Backspin", desc: "Reverse and a tape stop in the last half of the bar, for turnarounds", values: &[("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 0.0), ("fx_9", 2.0), ("fx_10", 2.0), ("amount_10", 0.5), ("fx_11", 2.0), ("fx_12", 2.0), ("fx_13", 4.0), ("amount_13", 0.2), ("fx_14", 4.0), ("amount_14", 0.2), ("fx_15", 4.0), ("amount_15", 0.2), ("fx_16", 4.0), ("amount_16", 0.2)] },
            Preset { name: "Climbing roll", desc: "Two beats of repeats that rise a tone at a time", values: &[("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 0.0), ("fx_9", 1.0), ("fx_10", 1.0), ("amount_10", 0.5), ("fx_11", 1.0), ("fx_12", 1.0), ("amount_13", 0.5), ("amount_14", 0.5), ("amount_16", 0.5), ("repeat", 2.0), ("pitch", 2.0), ("fade", 0.4), ("length", 0.8)] },
            Preset { name: "Chopped pad", desc: "Gates and sweeps that turn a held chord into a rhythm", values: &[("fx_1", 6.0), ("fx_2", 6.0), ("fx_3", 6.0), ("fx_4", 6.0), ("fx_7", 6.0), ("amount_7", 0.75), ("fx_8", 6.0), ("amount_8", 0.75), ("fx_9", 8.0), ("amount_9", 0.4), ("fx_10", 8.0), ("amount_10", 0.4), ("fx_11", 8.0), ("amount_11", 0.4), ("fx_12", 8.0), ("amount_12", 0.4), ("fx_13", 6.0), ("amount_13", 0.5), ("fx_14", 6.0), ("amount_14", 0.5), ("fx_15", 6.0), ("fx_16", 2.0), ("amount_16", 0.5), ("repeat", 2.0), ("smooth", 5.0)] },
            Preset { name: "Dice", desc: "A new pattern from the seed every bar, over four bars; turn Seed to roll again", values: &[("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 0.0), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_12", 0.0), ("fx_13", 0.0), ("amount_13", 0.5), ("fx_14", 0.0), ("amount_14", 0.5), ("fx_15", 0.0), ("fx_16", 0.0), ("amount_16", 0.5), ("mutate", 0.5), ("variation", 2.0), ("fade", -0.3)] },
            Preset { name: "Loose hats", desc: "Now and then a small repeat or jump; subtle enough to leave on", values: &[("fx_3", 1.0), ("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 5.0), ("amount_8", 0.1), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_11", 1.0), ("amount_11", 0.75), ("fx_12", 0.0), ("fx_13", 0.0), ("amount_13", 0.5), ("fx_14", 5.0), ("amount_14", 0.2), ("fx_15", 0.0), ("amount_16", 0.5), ("chance", 0.45), ("variation", 3.0), ("low_bypass", 180.0)] },
            Preset { name: "Seven against four", desc: "A seven-step loop that turns slowly against the beat", values: &[("fx_3", 1.0), ("fx_4", 0.0), ("fx_5", 5.0), ("amount_5", 0.2), ("fx_8", 0.0), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_12", 0.0), ("fx_13", 0.0), ("amount_13", 0.5), ("fx_14", 0.0), ("amount_14", 0.5), ("fx_15", 0.0), ("fx_16", 0.0), ("amount_16", 0.5), ("steps", 7.0)] },
            Preset { name: "Broken tape", desc: "Slow, stopped and crushed pieces; heavy and dark", values: &[("fx_1", 3.0), ("fx_2", 3.0), ("fx_3", 3.0), ("fx_4", 0.0), ("fx_5", 7.0), ("amount_5", 0.6), ("fx_6", 7.0), ("amount_6", 0.6), ("fx_7", 4.0), ("fx_8", 4.0), ("fx_9", 3.0), ("amount_9", 0.8), ("fx_10", 3.0), ("amount_10", 0.8), ("fx_11", 5.0), ("amount_11", 0.4), ("fx_12", 0.0), ("fx_13", 7.0), ("amount_13", 0.8), ("fx_14", 2.0), ("amount_14", 0.4), ("fx_15", 4.0), ("amount_15", 0.4), ("fx_16", 4.0), ("amount_16", 0.4), ("smooth", 8.0)] },
            Preset { name: "Pebbles", desc: "Very short repeats with gaps: turns any source into clicks and pitched drops", values: &[("fx_3", 1.0), ("amount_3", 0.75), ("amount_4", 0.75), ("fx_6", 1.0), ("amount_6", 0.6), ("fx_7", 1.0), ("amount_7", 0.6), ("fx_8", 1.0), ("amount_8", 0.6), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_11", 1.0), ("amount_11", 0.9), ("fx_12", 1.0), ("amount_12", 0.9), ("fx_13", 5.0), ("amount_13", 0.3), ("amount_14", 1.0), ("amount_15", 1.0), ("amount_16", 1.0), ("length", 0.3), ("pitch", -3.0), ("fade", -0.5)] },
            Preset { name: "Drop out", desc: "Silence before the downbeat: the oldest trick, and it works", values: &[("fx_4", 0.0), ("fx_7", 0.0), ("fx_8", 0.0), ("fx_10", 0.0), ("amount_10", 0.5), ("fx_12", 0.0), ("fx_13", 0.0), ("amount_13", 0.5), ("fx_14", 9.0), ("amount_14", 0.5), ("fx_15", 9.0), ("fx_16", 9.0), ("amount_16", 0.5)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "step", unit: "", desc: "Position in the pattern: 1 is the start of step 1, 5.5 the middle of step 5." },
            MeterSpec { slot: 1, id: "effect", unit: "", desc: "Effect sounding now: 0 Thru, 1 Repeat, 2 Reverse, 3 Slow, 4 Stop, 5 Jump, 6 Gate, 7 Crush, 8 Sweep, 9 Mute." },
            MeterSpec { slot: 2, id: "behind", unit: "steps", desc: "How far behind the present the read head is, in steps." },
        ],
        sidechain: false,
        new: || Box::new(dsp::Scatter::new()),
    },
    hero: picture::hero,
    hero_params: &[FX1..AMT16 + 1],
};
