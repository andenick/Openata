//! Latch: a gate and expander that shows its decision between cause and effect.

mod dsp;

use ct_core::viz::HIST;
use ct_core::*;
use ct_ui::theme::regular;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2};
use dsp::{Latch, OFF, closed_gain};

params! {
    THRESHOLD = P::db("threshold", "Threshold", -80.0, 0.0, -80.0).desc("The gate opens when the key passes this level. Set it between the bleed and the hits. All the way down is off: the gate stays open.");
    RANGE = P::skew("range", "Range", 0.0, 80.0, 24.0, 40.0).unit(Unit::Db).desc("How far the sound drops when closed. 6 to 15 dB cleans up and sounds natural, 40 dB and more is silence.");
    ATTACK = P::ms("attack", "Attack", 0.05, 100.0, 0.5).desc("Time to open fully. Short keeps the crack of a drum; 5 ms and up softens it and avoids clicks on bass.");
    HOLD = P::skew("hold", "Hold", 0.0, 1000.0, 80.0, 25.0).unit(Unit::Ms).desc("Keeps the gate open for at least this long after the key drops. Raise it if the gate flutters or cuts notes short.");
    RELEASE = P::ms("release", "Release", 5.0, 3000.0, 150.0).desc("Time to close fully, as an even fade. Match it to the natural ring of the sound. Very short is a chopped effect.");
    RATIO = P::skew("ratio", "Ratio", 1.1, 100.0, 5.0, 100.0).unit(Unit::Ratio).desc("100:1 is a gate, open or shut. Lower turns it into an expander that goes down gradually: 2:1 is gentle and suits voices.");
    KEY_LOW = P::hz("key_low_cut", "Key low cut", 20.0, 8000.0, 20.0).desc("The detector ignores everything under this. Raise it so a kick cannot open the snare gate. The sound itself is not filtered. 20 Hz is off.");
    KEY_HIGH = P::hz("key_high_cut", "Key high cut", 60.0, 20000.0, 20000.0).desc("The detector ignores everything above this. Lower it to 150 Hz so only the kick opens the gate. 20 kHz is off.");
    HYSTERESIS = P::db("hysteresis", "Hysteresis", 0.0, 24.0, 4.0).group("Decision").desc("How far the key must fall below Threshold before the gate may close. More stops flutter on ringing notes.");
    LOOK = P::lin("lookahead", "Look ahead", 0.0, 10.0, 1.0).unit(Unit::Ms).smooth(0.0).group("Decision").desc("Opens the gate just before the hit so its first edge is kept. Delays the track by the same time, which the host makes up for.");
    KEY = P::choice("key", "Listens to", &["Input", "Sidechain"], 0).group("Decision").desc("What opens the gate. Sidechain lets another track play the gate; with nothing connected the input is used.");
    LISTEN = P::choice("listen", "Listen", &["Result", "Removed", "Key"], 0).group("Check").desc("Removed plays only what the gate takes away: turn Threshold until no wanted sound is in it. Key plays the filtered detector. Set back to Result when done.");
}

const LO: f32 = -80.0;
const HI: f32 = 0.0;

/// Loudness on the wave lane: square root, so bleed is visible beside a hit.
fn tall(x: f32) -> f32 {
    x.min(1.0).sqrt()
}

fn hero(h: &mut Hero) {
    let r = h.rect;
    let (threshold, hysteresis, range, ratio) = (h.p(THRESHOLD), h.p(HYSTERESIS), h.p(RANGE), h.p(RATIO));
    let (attack, hold, release) = (h.p(ATTACK), h.p(HOLD), h.p(RELEASE));
    let off = threshold <= OFF;

    // Right: cause (key level against two lines), decision (open or shut), effect (wave).
    let left = r.left() + 218.0;
    let key = Rect::from_min_max(pos2(left, r.top()), pos2(r.right(), r.top() + 92.0));
    let bar = Rect::from_min_max(pos2(left, key.bottom() + 6.0), pos2(r.right(), key.bottom() + 20.0));
    let wave = Rect::from_min_max(pos2(left, bar.bottom() + 6.0), r.max);
    let (lo, faint) = (h.th.field_lo, h.th.ink_a(0.8));
    h.block(key, 0.0, lo);
    let ky = |db: f32| key.bottom() - (db.clamp(LO, HI) - LO) / (HI - LO) * key.height();
    let k_db = move |y: f32| LO + (key.bottom() - y) / key.height() * (HI - LO);
    let px = |k: usize| left + k as f32 / (HIST - 1) as f32 * key.width();
    let mut hist = [const { Vec::new() }; 4];
    for (k, v) in hist.iter_mut().enumerate() {
        v.resize(HIST, 0.0);
        h.sh.viz.history(k).latest(v);
    }
    let [level, amp, gain, open] = &hist;
    let tops: Vec<Pos2> = (0..HIST).map(|k| pos2(px(k), ky(level[k]))).collect();
    let light = h.th.ink_a(0.3);
    h.fill(&tops, key.bottom(), light);
    if !off {
        let mut x = key.left();
        while x < key.right() - 24.0 {
            h.segment(pos2(x, ky(threshold - hysteresis)), pos2(x + 5.0, ky(threshold - hysteresis)), 1.5, 0.8);
            x += 10.0;
        }
        h.segment(pos2(key.left(), ky(threshold)), pos2(key.right(), ky(threshold)), 2.0, 1.0);
    }
    // The decision, as a strip of ink wherever the gate was open.
    let track = h.th.ink_a(0.13);
    h.block(bar, 0.0, track);
    let ink = h.th.ink;
    let mut k = 0;
    while k < HIST {
        let end = (k..HIST).find(|&i| open[i] < 0.5).unwrap_or(HIST);
        if end > k {
            h.block(Rect::from_x_y_ranges(px(k)..=px(end - 1).max(px(k) + 1.0), bar.y_range()), 0.0, ink);
        }
        k = end + 1;
    }
    // The wave: light before, dark after.
    let mid = wave.center().y;
    let half = wave.height() / 2.0;
    for (after, alpha) in [(false, 0.22), (true, 1.0)] {
        let mut m = ct_ui::egui::Mesh::default();
        let c = h.th.ink_a(alpha);
        for k in 0..HIST {
            let a = tall(amp[k] * if after { 10f32.powf(gain[k] / 20.0) } else { 1.0 }) * half;
            m.colored_vertex(pos2(px(k), mid - a), c);
            m.colored_vertex(pos2(px(k), mid + a), c);
            if k > 0 {
                let b = 2 * k as u32;
                m.add_triangle(b - 2, b - 1, b);
                m.add_triangle(b - 1, b, b + 1);
            }
        }
        h.ui.painter().add(ct_ui::egui::Shape::mesh(m));
    }
    h.segment(pos2(wave.left(), mid), pos2(wave.right(), mid), 1.0, 0.3);
    h.note(pos2(left + 6.0, key.bottom() - 3.0), Align2::LEFT_BOTTOM, if h.slot(6) > 1.5 { "Key: no sidechain, using the input" } else if h.p(KEY) > 0.5 { "Key: sidechain" } else { "Key" });
    if off {
        h.note(pos2(key.right() - 30.0, key.bottom() - 3.0), Align2::RIGHT_BOTTOM, "Drag up to start gating");
    }
    h.handle(pos2(key.right() - 13.0, ky(threshold).min(key.bottom() - 10.0)), 8.0, None, Some((THRESHOLD, &k_db)));

    // Left: one opening, from the settings alone.
    let env = Rect::from_min_max(pos2(r.left() + 4.0, r.top() + 58.0), pos2(left - 26.0, r.bottom() - 18.0));
    let word = if off { "Off" } else if h.slot(0) > 0.5 { "Open" } else { "Shut" };
    h.number(pos2(r.left(), r.top() - 4.0), Align2::LEFT_TOP, 30.0, word);
    h.note(pos2(env.right(), r.top() + 9.0), Align2::RIGHT_TOP, format!("{:.1} dB", h.slot(1)));
    // Each stage gets width by the logarithm of its length, so 1 ms and 1 s are both visible.
    let w = |ms: f32, most: f32| 10.0 + (1.0 + ms / 0.5).ln() / (1.0 + most / 0.5).ln() * (env.width() - 30.0) * 0.45;
    let from_w = move |px: f32, most: f32| 0.5 * (((px - 10.0) / ((env.width() - 30.0) * 0.45)).clamp(0.0, 1.0) * (1.0 + most / 0.5).ln()).exp() - 0.5;
    let (x0, x1) = (env.left() + 9.0, env.left() + 9.0 + w(attack, 100.0));
    let x2 = x1 + w(hold, 1000.0);
    let x3 = x2 + w(release, 3000.0);
    let ey = |db: f32| env.top() - db / 80.0 * env.height();
    let y_range = move |py: f32| ((py - env.top()) / env.height()).clamp(0.0, 1.0) * 80.0;
    let mut pts = vec![pos2(env.left(), ey(-range)), pos2(x0, ey(-range))];
    let floor = 10f32.powf(-range / 20.0);
    for k in 1..=24 {
        let t = k as f32 / 24.0;
        let g = floor + (1.0 - floor) * t * t * (3.0 - 2.0 * t);
        pts.push(pos2(x0 + (x1 - x0) * t, ey(20.0 * g.log10())));
    }
    // An expander does not fall all the way at first; show where it is 10 dB under the threshold.
    let rest = closed_gain(threshold - 10.0, threshold, ratio, range);
    pts.extend([pos2(x2, ey(0.0)), pos2(x2 + (x3 - x2) * (rest / -range.max(0.01)), ey(rest)), pos2(env.right(), ey(rest))]);
    h.segment(pos2(env.left(), ey(0.0)), pos2(env.right(), ey(0.0)), 1.0, 0.25);
    let shade = h.th.ink_a(0.14);
    h.fill(&pts, env.bottom(), shade);
    h.line(pts, 3.0);
    let to_attack = |px: f32| from_w(px - x0, 100.0);
    let to_hold = |px: f32| from_w(px - x1, 1000.0);
    let to_release = |px: f32| from_w(px - x2, 3000.0);
    h.handle(pos2(x1, ey(0.0)), 6.5, Some((ATTACK, &to_attack)), None);
    h.handle(pos2(x2, ey(0.0)), 6.5, Some((HOLD, &to_hold)), None);
    h.handle(pos2(x3, ey(rest)), 6.5, Some((RELEASE, &to_release)), Some((RANGE, &y_range)));
    for (a, b, t) in [(x0, x1, "A"), (x1, x2, "H"), (x2, x3, "R")] {
        h.ui.painter().text(pos2(0.5 * (a + b), r.bottom()), Align2::CENTER_BOTTOM, t, regular(11.0), faint);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "latch",
        name: "Latch",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Gate and expander that keeps attacks and never flutters",
        guide: "Use Latch to remove bleed, hum and room between notes, or to chop a sound with another track. It starts open (Threshold all the way down). Play the track, read quiet_level and loud_level, and set Threshold halfway between them. If the wrong drum opens it, narrow the key with Key low cut and Key high cut. Then set Range: 10 to 20 dB sounds natural, 40 dB and more is silent. Match Release to the ring of the sound. If it flutters, raise Hold or Hysteresis. Check with Listen at Removed: nothing you want should be in there. For voices use Ratio 2:1 and Range 12 dB.",
        params: PARAMS,
        presets: &[
            Preset { name: "Tight drums", desc: "Closes between the hits of a close-miked kit, keeps the first edge", values: &[("threshold", -18.0), ("range", 40.0), ("attack", 0.3), ("hold", 40.0), ("release", 110.0)] },
            Preset { name: "Snare without kick", desc: "Only the middle of the spectrum opens the gate, for a snare track full of kick and hat bleed", values: &[("threshold", -23.0), ("range", 30.0), ("attack", 0.2), ("hold", 60.0), ("release", 160.0), ("key_low_cut", 250.0), ("key_high_cut", 6000.0), ("hysteresis", 6.0)] },
            Preset { name: "Kick only", desc: "Opens on lows alone, silences cymbals and snare between kicks", values: &[("threshold", -22.0), ("range", 60.0), ("attack", 0.5), ("hold", 80.0), ("release", 90.0), ("key_high_cut", 110.0), ("lookahead", 4.0)] },
            Preset { name: "Voice, room down", desc: "Gentle expander that lowers room and headphone bleed between phrases", values: &[("threshold", -34.0), ("ratio", 2.0), ("range", 12.0), ("attack", 3.0), ("hold", 120.0), ("release", 350.0), ("key_low_cut", 120.0), ("key_high_cut", 9000.0)] },
            Preset { name: "Amp hum", desc: "Quiets hum and hiss when the guitar rests, lets notes die away", values: &[("threshold", -52.0), ("range", 30.0), ("attack", 1.0), ("hold", 200.0), ("release", 900.0), ("hysteresis", 8.0), ("key_low_cut", 150.0)] },
            Preset { name: "Cut-off room", desc: "Loud room or reverb that stops dead, the big eighties snare", values: &[("threshold", -18.0), ("range", 80.0), ("attack", 0.1), ("hold", 220.0), ("release", 25.0), ("hysteresis", 0.0)] },
            Preset { name: "Chopped by sidechain", desc: "A pad or noise plays the rhythm of whatever feeds the sidechain", values: &[("key", 1.0), ("threshold", -20.0), ("range", 50.0), ("attack", 2.0), ("hold", 30.0), ("release", 70.0)] },
            Preset { name: "Wider dynamics", desc: "Soft expander over a flat, over-compressed loop; brings the groove back", values: &[("threshold", -14.0), ("ratio", 1.5), ("range", 14.0), ("attack", 1.0), ("hold", 0.0), ("release", 80.0), ("hysteresis", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "open", unit: "", desc: "1 while the gate is open, 0 while it is shut." },
            MeterSpec { slot: 1, id: "gain", unit: "dB", desc: "Gain right now. 0 is fully open." },
            MeterSpec { slot: 2, id: "key_level", unit: "dB", desc: "Peak level the detector hears, after the key filters." },
            MeterSpec { slot: 3, id: "quiet_level", unit: "dB", desc: "Level the key falls to between hits (15th percentile). Threshold belongs above this." },
            MeterSpec { slot: 4, id: "loud_level", unit: "dB", desc: "Level of the hits (90th percentile). Threshold belongs below this." },
            MeterSpec { slot: 5, id: "open_share", unit: "%", desc: "Share of the last few seconds that the gate was open." },
            MeterSpec { slot: 6, id: "sidechain", unit: "", desc: "0 listens to the input, 1 uses the sidechain, 2 wants a sidechain but none is connected and uses the input." },
        ],
        sidechain: true,
        new: || Box::new(Latch::new()),
    },
    hero,
    hero_params: &[],
};
