//! Pump: turns the sound down on the beat, or on a kick, and lets it breathe back.

mod dsp;

use ct_core::viz::CURVE;
use ct_core::*;
use ct_ui::theme::regular;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2};
use dsp::{Pump, Shape};

const BEAT: usize = 0;
const SIDECHAIN: usize = 1;
const FREE: usize = 2;

params! {
    AMOUNT = P::pct("amount", "Amount", 0.75).desc("How far the sound dips. 30 % is a gentle breath, 75 % is the house pump, 100 % is silence at the bottom.");
    LENGTH = P::lin("length", "Length", 0.05, 1.0, 0.8).unit(Unit::Percent).desc("When the sound is fully back, as a share of one Rate step. Short just clears room for the kick, long keeps the track swaying.");
    SHAPE = P::bipolar("shape", "Shape", 0.0).desc("How it comes back. Below zero it returns at once and settles. Above zero it stays down and then rushes in, which feels more urgent.");
    HOLD = P::lin("hold", "Hold", 0.0, 0.9, 0.06).unit(Unit::Percent).desc("Time spent at the bottom before it starts back, as a share of Length. Raise it for long kicks and 808s.");
    RATE = P::sync("rate", "Rate", sync::D_1_4).desc("Length of one cycle in the tempo of the song. 1/4 follows a four-to-the-floor kick. In Sidechain it only sets how long a duck can last; Free uses Free time instead.");
    OFFSET = P::lin("offset", "Offset", -100.0, 100.0, 0.0).unit(Unit::Ms).desc("Shifts the dip against the beat. Negative ducks early to clear the kick's front, positive lets the first moment through. A sidechain can only be late, so there negative counts as zero.");
    HIGHS = P::pct("highs", "Highs", 1.0).desc("How much the sound above Split dips along. At 0 % only the bass makes room, and hats and vocals stay still.");
    TRIGGER = P::choice("trigger", "Trigger", &["Beat", "Sidechain", "Free"], BEAT).desc("Beat follows the song and needs no routing. Sidechain ducks on every hit of another track, and follows the beat while nothing is connected. Free runs at its own speed.");
    DROP = P::ms("drop", "Drop", 0.5, 80.0, 6.0).group("Curve").desc("How long the way down takes. On the beat it ends exactly on time. Short is tight, 30 ms and up is soft and never clicks on bass.");
    FREE_MS = P::ms("free_time", "Free time", 40.0, 4000.0, 500.0).group("Curve").desc("Length of one cycle when Trigger is Free.");
    SPLIT = P::hz("split", "Split", 40.0, 2000.0, 180.0).group("Curve").desc("Border between lows and highs for the Highs knob. No effect while Highs is 100 %.");
    KEY_LEVEL = P::db("key_level", "Key level", -70.0, 0.0, -40.0).group("Sidechain").desc("Hits quieter than this do not trigger. Raise it if ghost notes or bleed set off the duck.");
    KEY_CUT = P::hz("key_high_cut", "Key high cut", 60.0, 18000.0, 180.0).group("Sidechain").desc("The detector hears only what is under this. 180 Hz picks the kick out of a full drum loop; open it up to trigger from snares or claps.");
}

fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + ct_ui::vec2(0.0, 38.0), h.rect.max - ct_ui::vec2(0.0, 18.0));
    let (amount, length, hold) = (h.p(AMOUNT), h.p(LENGTH), h.p(HOLD));
    let trigger = if h.slot(3) > 1.5 { BEAT } else { h.p(TRIGGER) as usize };
    let bpm = h.sh.viz.bpm.get().max(1.0) as f64;
    let rate = h.p(RATE) as usize;
    let ms = if trigger == FREE { h.p(FREE_MS) } else { (sync::in_meter(rate, h.sh.clock.beats_per_bar.get() as f64) * 60. / bpm.max(1.) * 1000.0) as f32 };
    let shape = Shape::new(length, hold, h.p(SHAPE), h.p(DROP), ms);
    // Position of the beat-relative curve on the cycle.
    let shift = match trigger {
        BEAT => h.p(OFFSET) / ms,
        SIDECHAIN => h.p(OFFSET).max(0.0) / ms + shape.drop,
        _ => 0.0,
    };
    let x = |u: f32| r.left() + u * r.width();
    let y = |g: f32| r.bottom() - g * r.height();

    let lo = h.th.field_lo;
    h.block(r, 0.0, lo);
    // Quarters of the cycle.
    for k in 0..=4 {
        let u = k as f32 / 4.0;
        h.segment(pos2(x(u), r.top()), pos2(x(u), r.bottom()), 1.0, 0.13);
        let (a, t) = match k {
            0 => (Align2::LEFT_BOTTOM, if trigger == SIDECHAIN { "hit".into() } else if trigger == BEAT { "beat".into() } else { "0".into() }),
            4 => (Align2::RIGHT_BOTTOM, format!("{ms:.0} ms")),
            _ => (Align2::CENTER_BOTTOM, format!("{:.0}", ms * u)),
        };
        let c = h.th.ink_a(0.85);
        h.ui.painter().text(pos2(x(u), h.rect.bottom()), a, t, regular(11.0), c);
    }

    // The sound folded onto the cycle: light before, dark after. Scaled so the input fills the field.
    let grab = |k: usize| -> Vec<f32> { (0..CURVE).map(|i| h.sh.viz.curve(k, i)).collect() };
    let (before, after, side) = (grab(0), grab(1), grab(2));
    let top = |v: &[f32]| v.iter().fold(0.0f32, |a, b| a.max(*b));
    let held = &mut h.mem.store[0];
    *held = top(&before).max(*held * 0.98).max(0.004);
    let scale = 0.94 / *held;
    for (v, alpha) in [(&before, 0.16), (&after, 0.5)] {
        let pts: Vec<Pos2> = v.iter().enumerate().map(|(i, a)| pos2(x(i as f32 / (CURVE - 1) as f32), y((a * scale).min(1.0)))).collect();
        let c = h.th.ink_a(alpha);
        h.fill(&pts, r.bottom(), c);
    }
    if trigger == SIDECHAIN && top(&side) > 1e-3 {
        let s = 0.9 / top(&side);
        let pts = side.iter().enumerate().map(|(i, a)| pos2(x(i as f32 / (CURVE - 1) as f32), y(a * s))).collect();
        h.line_a(pts, 1.0, 0.9);
    }

    // The curve that does it.
    let n = 400;
    let gain = |u: f32| {
        let d = if trigger == SIDECHAIN {
            let v = u - shift;
            if v >= 0.0 { shape.recovery(v) } else { ct_dsp::util::smoothstep(v / shape.drop + 1.0) }
        } else {
            shape.clocked((u - shift).rem_euclid(1.0))
        };
        1.0 - amount * d
    };
    let curve: Vec<Pos2> = (0..=n).map(|k| k as f32 / n as f32).map(|u| pos2(x(u), y(gain(u.min(0.99999))))).collect();
    h.line(curve, 3.5);
    if h.p(HIGHS) < 0.995 {
        let follow = h.p(HIGHS);
        let pts: Vec<Pos2> = (0..=n).map(|k| k as f32 / n as f32).map(|u| pos2(x(u), y(1.0 - (1.0 - gain(u.min(0.99999))) * follow))).collect();
        for pair in pts.chunks(4) {
            h.segment(pair[0], pair[pair.len() - 1], 2.0, 0.8);
        }
    }
    let now = h.slot(5);
    if now > 0.0 && now < 1.0 {
        h.segment(pos2(x(now), r.top()), pos2(x(now), r.bottom()), 1.5, 0.8);
    }

    // Handles: bottom of the dip, bend of the way back, end.
    let wrap = move |u: f32| if trigger == SIDECHAIN || (0.0..=1.0).contains(&u) { u.min(1.0) } else { u.rem_euclid(1.0) };
    let place = |u: f32| x(wrap(u + shift).clamp(0.012, 0.988));
    let un = move |px: f32| {
        let u = (px - r.left()) / r.width() - shift;
        if u < -0.25 { u + 1.0 } else { u.clamp(0.0, 1.0) }
    };
    let to_hold = move |px: f32| un(px) / length;
    let to_amount = move |py: f32| 1.0 - (r.bottom() - py) / r.height();
    let to_length = move |px: f32| un(px);
    let mid = 0.5 * (shape.hold + shape.length);
    let to_shape = move |py: f32| {
        let g = (((r.bottom() - py) / r.height() - (1.0 - amount)) / amount.max(0.01)).clamp(0.003, 0.997);
        (g.ln() / 0.5f32.ln()).max(0.01).ln() / 4f32.ln()
    };
    h.handle(pos2(place(mid), y(1.0 - amount * shape.recovery(mid))), 6.5, None, Some((SHAPE, &to_shape)));
    h.handle(pos2(place(length), y(1.0)), 8.0, Some((LENGTH, &to_length)), None);
    h.handle(pos2(place(shape.hold), y(1.0 - amount)), 8.0, Some((HOLD, &to_hold)), Some((AMOUNT, &to_amount)));

    let floor = 20.0 * (1.0 - amount).max(1e-4).log10();
    let text = if floor < -60.0 { "Silent".to_string() } else { format!("{floor:.1} dB") };
    let b = h.number(pos2(h.rect.left(), h.rect.top() - 6.0), Align2::LEFT_TOP, 28.0, text);
    h.note(pos2(b.right() + 10.0, b.center().y + 2.0), Align2::LEFT_CENTER, "at the bottom of the dip");
    let what = match (h.slot(3), trigger) {
        (s, _) if s > 1.5 => format!("No sidechain, so following the beat: {}", sync::NAMES[rate]),
        (_, SIDECHAIN) => "Ducks on every hit of the sidechain".into(),
        (_, FREE) => "Running free".into(),
        _ => format!("Following the beat: {}", sync::NAMES[rate]),
    };
    h.note(pos2(h.rect.right(), b.center().y + 2.0), Align2::RIGHT_CENTER, what);
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "pump",
        name: "Pump",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Ducks on the beat, on a sidechain, or on its own",
        guide: "Use Pump on pads, bass, reverbs or a whole bus so that the kick has room, or for the audible house pump. Leave Trigger at Beat with Rate 1/4 for four-to-the-floor music; no routing is needed. Set Amount first: 30 to 50 % only clears space, 75 % is heard as rhythm. Then set Length so the sound is back just before the next kick, and Shape for the feel. For broken beats use Sidechain, feed it the kick, and check that hits rises once per kick. To keep vocals or hats steady, lower Highs. If the start of the kick is still masked, set Offset to -10 ms.",
        params: PARAMS,
        presets: &[
            Preset { name: "House pump", desc: "The full quarter-note pump for pads and synths over a four-to-the-floor kick", values: &[("amount", 0.85), ("length", 0.9), ("shape", 0.15)] },
            Preset { name: "Room for the kick", desc: "Short dip that only clears the kick; hardly heard as an effect", values: &[("amount", 0.55), ("length", 0.4), ("shape", -0.2), ("hold", 0.15)] },
            Preset { name: "Bass under kick", desc: "Only the lows give way, for bass lines that share the floor with a kick", values: &[("amount", 0.95), ("length", 0.5), ("hold", 0.25), ("highs", 0.15), ("split", 160.0), ("drop", 10.0)] },
            Preset { name: "Duck on sidechain kick", desc: "Follows any kick pattern from the sidechain input", values: &[("trigger", 1.0), ("amount", 0.8), ("length", 0.65), ("drop", 3.0)] },
            Preset { name: "Slow breath", desc: "A gentle one-bar swell for drones and reverb returns", values: &[("rate", 17.0), ("amount", 0.45), ("length", 1.0), ("shape", 0.3), ("drop", 80.0)] },
            Preset { name: "Offbeat rush", desc: "Stays down and rushes in between the beats; pushes a track forward", values: &[("amount", 1.0), ("length", 0.7), ("shape", 0.75), ("hold", 0.1)] },
            Preset { name: "Sixteenth chop", desc: "Turns held chords into a tight rhythmic gate", values: &[("rate", 5.0), ("amount", 1.0), ("length", 0.6), ("hold", 0.6), ("shape", -0.5), ("drop", 4.0)] },
            Preset { name: "Dotted sway", desc: "Dotted eighths against a straight beat, for a rolling cross-rhythm", values: &[("rate", 10.0), ("amount", 0.7), ("length", 0.85), ("shape", 0.2)] },
            Preset { name: "Loose wobble", desc: "Runs at its own speed, unrelated to the song, for texture", values: &[("trigger", 2.0), ("free_time", 730.0), ("amount", 0.6), ("length", 1.0), ("drop", 80.0), ("shape", -0.1)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "gain", unit: "dB", desc: "Gain right now. 0 is untouched." },
            MeterSpec { slot: 1, id: "deepest", unit: "dB", desc: "Gain at the bottom of the dip." },
            MeterSpec { slot: 2, id: "cycle", unit: "ms", desc: "Length of one cycle." },
            MeterSpec { slot: 3, id: "sidechain", unit: "", desc: "0 not used, 1 connected, 2 wanted but not connected, so the beat is followed." },
            MeterSpec { slot: 4, id: "hits", unit: "", desc: "Hits found in the sidechain since the start. Should rise once per kick." },
        ],
        sidechain: true,
        new: || Box::new(Pump::new()),
    },
    hero,
    hero_params: &[],
};
