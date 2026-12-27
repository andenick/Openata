//! Squeeze: a compressor that shows its working. Clean, optical and FET behaviour on one knob.

mod dsp;

use ct_core::viz::HIST;
use ct_core::*;
use ct_ui::theme::regular;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2};
use dsp::{Squeeze, curves, static_gain, weights};

params! {
    THRESHOLD = P::db("threshold", "Threshold", -60.0, 0.0, -20.0).desc("Level where compression begins. Lower it until the reduction reads 3 to 6 dB on the loud parts; more than 10 dB is an effect.");
    RATIO = P::skew("ratio", "Ratio", 1.0, 20.0, 4.0, 3.0).unit(Unit::Ratio).desc("How firmly peaks are held once they pass the threshold. 2:1 is gentle glue, 4:1 is control, 10:1 and up is limiting.");
    ATTACK = P::ms("attack", "Attack", 0.05, 150.0, 10.0).desc("How long the gain takes to come down. Slow, 20 ms and up, lets the front of a drum through. Fast, under 2 ms, pushes it back.");
    RELEASE = P::ms("release", "Release", 10.0, 2000.0, 120.0).desc("How long the gain takes to come back. Set it so the ball returns before the next beat. Too short makes bass rough.");
    CHARACTER = P::pct("character", "Character", 0.0).desc("0 % is clean and exact. 50 % acts like an optical cell: round knee, a release that slows down the longer it works, a little warmth. 100 % acts like a FET: grabs faster as Ratio rises and adds bite.");
    LOW_CUT = P::hz("low_cut", "Key low cut", 20.0, 500.0, 60.0).desc("The detector ignores lows under this, so a kick or bass does not pump everything else. The sound itself is not filtered. 20 Hz is off.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level, on top of the automatic level match.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the untouched sound. Heavy settings at 30 to 50 % add body while the original peaks survive.");
    KNEE = P::db("knee", "Knee", 0.0, 24.0, 6.0).group("Curve").desc("Width of the bend around the threshold. Wide starts early and is harder to hear. Character makes it rounder at 50 %.");
    RANGE = P::db("range", "Range", 1.0, 40.0, 40.0).group("Curve").desc("The most the gain may ever fall. Set 3 to 6 dB to keep a low threshold polite.");
    AUTO = P::toggle("auto_release", "Auto release", false).group("Timing").desc("Lets go quickly after a single peak and slowly after a loud passage. Good on a whole mix.");
    LOOK = P::lin("lookahead", "Look ahead", 0.0, 10.0, 0.0).unit(Unit::Ms).smooth(0.0).group("Timing").desc("Lets the detector hear peaks early, so fast attacks catch them cleanly. Delays the track by the same time, which the host makes up for.");
    KEY = P::choice("key", "Listens to", &["Input", "Sidechain"], 0).group("Detector").desc("What sets the gain. Sidechain follows another track; with nothing connected the input is used.");
    DETECT = P::choice("detector", "Measures", &["Peaks", "Average"], 0).group("Detector").desc("Peaks catches every hit. Average follows loudness over about 10 ms, which is smoother on voices and mixes.");
    LINK = P::pct("link", "Stereo link", 1.0).group("Detector").desc("At 100 % both sides move together and the image stays put. Lower lets each side react alone, which can widen it.");
    COLOUR = P::lin("colour", "Colour", 0.0, 2.0, 1.0).unit(Unit::Percent).group("Sound").desc("Amount of harmonics that come with Character. 0 % keeps the behaviour without the warmth. Has no effect when Character is 0 %.");
    MATCH = P::toggle("level_match", "Level match", true).group("Sound").desc("Keeps the result as loud as the input, so you judge the compression and not the volume. It listens for a few seconds after a change, then settles.");
    LISTEN = P::choice("listen", "Listen", &["Result", "Removed", "Detector"], 0).group("Sound").desc("Removed plays only what the compressor takes away. Detector plays what it reacts to. Set back to Result when done.");
}

const LO: f32 = -60.0;
const HI: f32 = 0.0;

fn hero(h: &mut Hero) {
    let r = h.rect;
    // One dB scale runs through the whole picture: the history flows into the transfer curve.
    let size = r.height();
    let box_ = Rect::from_min_max(pos2(r.right() - size, r.top()), r.max);
    let past = Rect::from_min_max(pos2(r.left() + 150.0, r.top()), pos2(box_.left(), r.bottom()));
    let y = |db: f32| r.bottom() - (db.clamp(LO, HI) - LO) / (HI - LO) * r.height();
    let x = |db: f32| box_.left() + (db.clamp(LO, HI) - LO) / (HI - LO) * size;

    let (threshold, ratio, knee, range) = (h.p(THRESHOLD), h.p(RATIO), h.p(KNEE), h.p(RANGE));
    let (curve, w) = (curves(threshold, ratio, knee), weights(h.p(CHARACTER)));
    let out = |level: f32| level + static_gain(&curve, &w, range, level);

    let lo = h.th.field_lo;
    h.block(box_, 0.0, lo);
    for d in [-48.0, -36.0, -24.0, -12.0] {
        h.segment(pos2(past.left(), y(d)), pos2(r.right(), y(d)), 1.0, 0.1);
        h.segment(pos2(x(d), r.top()), pos2(x(d), r.bottom()), 1.0, 0.1);
    }

    // History: the heavy line is what comes out, the dark mass above it is what was taken away.
    let (mut level, mut gain) = (vec![0.0; HIST], vec![0.0; HIST]);
    h.sh.viz.history(0).latest(&mut level);
    h.sh.viz.history(1).latest(&mut gain);
    let px = |k: usize| past.left() + k as f32 / (HIST - 1) as f32 * past.width();
    let (light, dark) = (h.th.ink_a(0.13), h.th.ink_a(0.42));
    let mut k = 0;
    while k < HIST {
        // One run of audible sound at a time, so silence is not drawn as a cliff.
        let end = (k..HIST).find(|&i| level[i] <= LO).unwrap_or(HIST);
        if end > k + 1 {
            let result: Vec<Pos2> = (k..end).map(|i| pos2(px(i), y(level[i] + gain[i]))).collect();
            h.fill(&result, r.bottom(), light);
            let mut m = ct_ui::egui::Mesh::default();
            for (n, i) in (k..end).enumerate() {
                m.colored_vertex(pos2(px(i), y(level[i])), dark);
                m.colored_vertex(result[n], dark);
                if n > 0 {
                    let b = 2 * n as u32;
                    m.add_triangle(b - 2, b - 1, b);
                    m.add_triangle(b - 1, b, b + 1);
                }
            }
            h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
            h.line(result, 2.0);
        }
        k = end + 1;
    }
    let faint = h.th.ink_a(0.8);
    for d in [-48.0, -36.0, -24.0, -12.0] {
        h.ui.painter().text(pos2(past.left() - 5.0, y(d)), Align2::RIGHT_CENTER, format!("{d:.0}"), regular(11.0), faint);
    }

    // Transfer curve: thin is "nothing happens", thick is what the settings do.
    h.segment(pos2(x(LO), y(LO)), pos2(x(HI), y(HI)), 1.0, 0.45);
    let pts = (0..=120).map(|k| LO + (HI - LO) * k as f32 / 120.0).map(|d| pos2(x(d), y(out(d)))).collect();
    h.line(pts, 3.0);
    // Where the sound has been in the last half second, and where it is now.
    let n = 160;
    for k in HIST - n..HIST {
        if level[k] > LO + 1.0 {
            let age = (k + n - HIST) as f32 / n as f32;
            h.dot(pos2(x(level[k]), y(level[k] + gain[k])), 1.2 + 1.8 * age * age, 0.12 + 0.5 * age);
        }
    }
    let (now, gr) = (h.slot(2), h.slot(0));
    if now > LO {
        h.dot(pos2(x(now), y(now - gr)), 6.5, 1.0);
    }

    // The threshold is the same line in both halves.
    let ty = y(threshold);
    let mut dash = past.left();
    while dash < x(threshold) - 10.0 {
        h.segment(pos2(dash, ty), pos2((dash + 6.0).min(x(threshold) - 10.0), ty), 1.5, 0.7);
        dash += 11.0;
    }

    // Drag the bend for threshold, the end for ratio.
    let to_db = |px: f32| LO + (px - box_.left()) / size * (HI - LO);
    h.handle(pos2(x(threshold), y(out(threshold))), 8.0, Some((THRESHOLD, &to_db)), None);
    let end = |py: f32| {
        let o = LO + (r.bottom() - py) / r.height() * (HI - LO);
        // Output at 0 dB in is T - T / R.
        if threshold > -1.0 { ratio } else { (-threshold / (o - threshold).max(0.05)).clamp(1.0, 20.0) }
    };
    h.handle(pos2(r.right() - 10.0, y(out(-60.0 * 10.0 / size))), 8.0, None, Some((RATIO, &end)));

    h.note(pos2(past.left() + 6.0, r.bottom() - 4.0), Align2::LEFT_BOTTOM, "2.5 s ago");
    h.note(pos2(box_.left() - 8.0, r.bottom() - 4.0), Align2::RIGHT_BOTTOM, "now");
    h.note(pos2(box_.left() + 7.0, r.top() + 4.0), Align2::LEFT_TOP, "Out");
    h.note(pos2(r.right() - 7.0, r.bottom() - 4.0), Align2::RIGHT_BOTTOM, "In");
    h.title(r.left_top(), Align2::LEFT_TOP, "Reduction");
    h.number(pos2(r.left(), r.top() + 20.0), Align2::LEFT_TOP, 30.0, format!("{:.1}", gr));
    h.note(pos2(r.left(), r.top() + 54.0), Align2::LEFT_TOP, format!("dB, average {:.1}", h.slot(1)));
    if h.on(MATCH) {
        h.note(pos2(r.left(), r.bottom() - 16.0), Align2::LEFT_BOTTOM, "Level match");
        h.note(pos2(r.left(), r.bottom()), Align2::LEFT_BOTTOM, format!("{:+.1} dB", h.slot(3)));
    }
    if h.slot(4) > 1.5 {
        h.note(pos2(r.left(), r.top() + 84.0), Align2::LEFT_TOP, "No sidechain:");
        h.note(pos2(r.left(), r.top() + 99.0), Align2::LEFT_TOP, "using the input");
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "squeeze",
        name: "Squeeze",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Compressor that shows its working, from clean to coloured",
        guide: "Use Squeeze to even out one track or a bus. Start with Ratio at 3:1 and lower Threshold until average_reduction reads 2 to 4 dB for glue, 4 to 8 dB for control. Then set Attack: 10 to 30 ms keeps drums punchy, 1 to 3 ms tames spikes. Set Release so the reduction returns to near zero between hits. Level match keeps loudness constant, so judge tone and movement, not volume. Character at 0 % is transparent, 50 % suits vocals and bass, 100 % suits drums and aggressive vocals. Watch for constant reduction that never recovers: raise Threshold or shorten Release. If kick makes everything duck, raise Key low cut to 100 to 200 Hz.",
        params: PARAMS,
        presets: &[
            Preset { name: "Vocal in a dense mix", desc: "Steady, warm vocal that stays in front; optical behaviour with a soft knee", values: &[("threshold", -26.0), ("ratio", 3.5), ("attack", 6.0), ("release", 140.0), ("character", 0.5), ("low_cut", 110.0)] },
            Preset { name: "Mix glue", desc: "Gentle bus compression that ties a full mix together, 1 to 3 dB", values: &[("threshold", -16.0), ("ratio", 2.0), ("attack", 30.0), ("release", 100.0), ("auto_release", 1.0), ("low_cut", 90.0), ("knee", 10.0), ("detector", 1.0)] },
            Preset { name: "Drum punch", desc: "Slow attack lets the stick through, then pulls the ring down for harder drums", values: &[("threshold", -24.0), ("ratio", 5.0), ("attack", 28.0), ("release", 75.0), ("character", 0.75), ("knee", 3.0)] },
            Preset { name: "Room smash", desc: "Crushed, pumping drum room; blend it under the dry kit", values: &[("threshold", -42.0), ("ratio", 14.0), ("attack", 0.6), ("release", 90.0), ("character", 1.0), ("colour", 1.6), ("low_cut", 30.0), ("mix", 0.55)] },
            Preset { name: "Even bass", desc: "Holds a bass guitar or synth bass level without thinning it", values: &[("threshold", -28.0), ("ratio", 4.5), ("attack", 18.0), ("release", 220.0), ("character", 0.45), ("low_cut", 20.0), ("detector", 1.0), ("knee", 8.0)] },
            Preset { name: "Catch the spikes", desc: "Clean, fast peak control with look ahead, for picked guitar or percussion", values: &[("threshold", -14.0), ("ratio", 10.0), ("attack", 0.8), ("release", 60.0), ("lookahead", 2.0), ("knee", 2.0), ("low_cut", 20.0)] },
            Preset { name: "Parallel body", desc: "Heavy compression mixed low, adds weight while transients survive", values: &[("threshold", -40.0), ("ratio", 8.0), ("attack", 3.0), ("release", 160.0), ("character", 0.6), ("mix", 0.35)] },
            Preset { name: "Duck under vocal", desc: "Lowers a pad or guitars by up to 5 dB while the sidechain sings", values: &[("key", 1.0), ("threshold", -32.0), ("ratio", 4.0), ("attack", 15.0), ("release", 350.0), ("range", 5.0), ("level_match", 0.0), ("detector", 1.0), ("low_cut", 120.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "reduction", unit: "dB", desc: "Gain reduction right now, as a positive number." },
            MeterSpec { slot: 1, id: "average_reduction", unit: "dB", desc: "Gain reduction averaged over about a second of sound. 2 to 6 is normal." },
            MeterSpec { slot: 2, id: "detector_level", unit: "dB", desc: "Level the detector hears, after Key low cut. Compare it with Threshold." },
            MeterSpec { slot: 3, id: "match_gain", unit: "dB", desc: "Make-up gain that Level match is adding." },
            MeterSpec { slot: 4, id: "sidechain", unit: "", desc: "0 listens to the input, 1 uses the sidechain, 2 wants a sidechain but none is connected and uses the input." },
        ],
        sidechain: true,
        new: || Box::new(Squeeze::new()),
    },
    hero,
    hero_params: &[],
};
