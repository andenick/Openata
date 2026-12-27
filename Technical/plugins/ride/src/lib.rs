//! Ride: moves the fader for you, so that every phrase sits at the same level.

mod dsp;

use ct_core::viz::HIST;
use ct_core::*;
use ct_ui::theme::regular;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2};
use dsp::Ride;

params! {
    TARGET = P::db("target", "Target", -40.0, -8.0, -20.0).desc("Loudness every phrase should have, in LUFS. Play the track and set it to average_level, or drag the line to the middle of the bars.");
    RANGE = P::skew("range", "Range", 0.0, 24.0, 8.0, 8.0).unit(Unit::Db).desc("The furthest the fader may move, up or down. 3 to 6 dB polishes a good take, 12 dB rescues an uneven one.");
    SPEED = P::log("speed", "Speed", 1.0, 100.0, 14.0).desc("How fast the fader moves up, in dB per second; down is twice as fast. 5 follows sections, 15 follows phrases, 50 and more follows single words.");
    AMOUNT = P::pct("amount", "Amount", 0.8).desc("How much of the difference is corrected. 100 % makes all phrases equal, 60 % keeps some of the performance.");
    GATE = P::db("gate", "Gate", -80.0, -20.0, -50.0).desc("Below this loudness the fader rests, so noise between phrases is not lifted. Set it above the noise and below the quietest word.");
    BREATHS = P::pct("breaths", "Breaths", 0.35).desc("Holds breaths down while words are lifted. At 0 % they move with the fader, at 100 % they drop to -12 dB.");
    FOLLOW = P::pct("follow", "Follow mix", 0.0).desc("Lets the target rise and fall with the music in the sidechain, so a voice grows with the chorus. At 100 % it moves dB for dB around -20 LUFS. Needs a sidechain.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level, after the fader. It does not change what the fader does.");
    WINDOW = P::ms("window", "Listens over", 80.0, 2000.0, 350.0).group("Detail").desc("How long a loud word keeps the fader from coming back up. Short reacts to words, long judges whole phrases.");
    LOOK = P::lin("lookahead", "Look ahead", 0.0, 100.0, 0.0).unit(Unit::Ms).smooth(0.0).group("Detail").desc("Lets the fader move before the word arrives. 40 to 80 ms catches loud first syllables. Delays the track by the same time, which the host makes up for.");
    MOVES = P::choice("moves", "Moves", &["Both ways", "Only up", "Only down"], 0).group("Detail").desc("Only up lifts quiet words and leaves loud ones to a compressor. Only down does the reverse.");
}

const LO: f32 = -50.0;
const HI: f32 = -8.0;
const BARS: usize = 64;

fn hero(h: &mut Hero) {
    let r = h.rect;
    let left = r.left() + 128.0;
    let per = HIST / BARS;
    let mut hist = [const { Vec::new() }; 4];
    for (k, v) in hist.iter_mut().enumerate() {
        v.resize(HIST, 0.0);
        h.sh.viz.history(k).latest(v);
    }
    let [level, gain, target, active] = &hist;
    // Groups start at multiples of the bar length, so bars slide along instead of changing height.
    let skip = h.sh.viz.history(0).total() % per;
    let w = (r.right() - left) / BARS as f32;

    // Above: the fader's path inside the range it may use.
    let lane = Rect::from_min_max(pos2(left, r.top()), pos2(r.right(), r.top() + 76.0));
    let range = h.p(RANGE);
    let mid = lane.center().y;
    // Square root, so that 3 dB is easy to see while 24 dB still fits.
    let half = lane.height() / 2.0 - 4.0;
    let gy = |db: f32| mid - db.signum() * (db.abs() / 24.0).sqrt() * half;
    let (up, down) = match h.p(MOVES) as usize {
        1 => (range, 0.0),
        2 => (0.0, range),
        _ => (range, range),
    };
    let hi = h.th.field_hi;
    h.block(Rect::from_x_y_ranges(lane.x_range(), gy(up)..=gy(-down)), 0.0, hi);
    h.segment(pos2(lane.left(), mid), pos2(lane.right(), mid), 1.0, 0.5);
    let px = |k: usize| left + (k as f32 + 0.5) / HIST as f32 * (r.right() - left);
    let mut start = 0;
    for k in 1..=HIST {
        let resting = active[start] < 0.5;
        if k == HIST || (active[k] < 0.5) != resting {
            let run: Vec<Pos2> = (start.saturating_sub(1)..k).map(|k| pos2(px(k), gy(gain[k]))).collect();
            let (width, alpha) = if resting { (1.5, 0.6) } else { (3.5, 1.0) };
            h.line_a(run, width, alpha);
            start = k;
        }
    }
    let now = h.slot(0);
    h.dot(pos2(r.right() - 7.0, gy(now)), 7.0, 1.0);
    let grab = move |py: f32| ((py - mid).abs() / half).min(1.0).powi(2) * 24.0;
    let edge = if down > 0.0 { gy(-down) } else { gy(up) };
    h.handle(pos2(left + 12.0, edge), 7.0, None, Some((RANGE, &grab)));

    // Below: one bar for every moment of sound. After riding they should all end at the line.
    let floor = r.bottom();
    let roof = lane.bottom() + 10.0;
    let y = move |db: f32| floor - (db.clamp(LO, HI) - LO) / (HI - LO) * (floor - roof);
    let (full, rest, light, field) = (h.th.ink, h.th.ink_a(0.5), h.th.ink_a(0.24), h.th.field);
    for b in 0..=BARS {
        let from = (b * per).saturating_sub(skip);
        let to = ((b + 1) * per - skip).min(HIST);
        if to <= from {
            continue;
        }
        let mean = |v: &[f32]| v[from..to].iter().sum::<f32>() / (to - from) as f32;
        let (before, moved) = (mean(level), mean(gain));
        if before <= LO + 0.5 {
            continue;
        }
        let after = before + moved;
        let x0 = left + b as f32 * w - skip as f32 / per as f32 * w;
        let bar = |a: f32, b: f32| Rect::from_min_max(pos2(x0.max(left), y(a)), pos2((x0 + w - 3.0).min(r.right()), y(b)));
        if bar(before, LO).width() <= 0.5 {
            continue;
        }
        let ink = if mean(active) > 0.5 { full } else { rest };
        h.block(bar(after, LO), 1.0, ink);
        if before > after {
            // What was turned down.
            h.block(bar(before, after), 1.0, light);
        } else if y(before) - y(after) > 3.0 {
            // A notch marks where a lifted bar ended before.
            let n = bar(before, before);
            h.block(Rect::from_x_y_ranges(n.x_range(), n.top()..=n.top() + 1.5), 0.0, field);
        }
    }
    // The target, which Follow mix may bend.
    let line = (0..HIST).step_by(4).map(|k| pos2(px(k), y(target[k]))).collect();
    let goal = h.p(TARGET);
    h.line_a(line, 1.5, 0.9);
    h.segment(pos2(left - 14.0, y(goal)), pos2(left, y(goal)), 1.5, 0.9);
    let to_db = move |py: f32| LO + (floor - py) / (floor - roof) * (HI - LO);
    h.handle(pos2(left - 20.0, y(goal)), 8.0, None, Some((TARGET, &to_db)));
    let c = h.th.ink;
    h.ui.painter().text(pos2(left - 34.0, y(goal)), Align2::RIGHT_CENTER, format!("{goal:.0} LUFS"), regular(12.0), c);

    let show = if now.abs() < 0.05 { 0.0 } else { now };
    h.title(r.left_top(), Align2::LEFT_TOP, "Fader");
    h.number(pos2(r.left(), r.top() + 18.0), Align2::LEFT_TOP, 30.0, format!("{show:+.1}"));
    let state = if h.slot(6) > 1.5 { "No sidechain" } else if h.slot(4) > 0.5 { "dB, moving" } else { "dB, resting" };
    h.note(pos2(r.left(), r.top() + 52.0), Align2::LEFT_TOP, state);
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "ride",
        name: "Ride",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Rides the fader so every phrase sits at one level",
        guide: "Use Ride before the compressor on vocals, speech, bass or a solo, when some phrases are too loud and others get lost. It moves the level slowly like a hand on a fader and adds no colour. Play a typical part, read average_level and set Target to it, so the fader moves around zero. Set Range to 4 to 8 dB. Raise Speed if quiet words still disappear, lower it if you hear the level moving. Set Gate about 6 dB below the quietest word, or noise in the gaps will rise. If gain sits at the edge of the range, Target is wrong. Feed the instrumental to the sidechain and raise Follow mix to 30 to 50 % if the voice should grow with the chorus.",
        params: PARAMS,
        presets: &[
            Preset { name: "Lead vocal", desc: "Evens out phrases of a sung lead before compression, breaths kept low", values: &[("target", -20.0), ("range", 7.0), ("speed", 18.0), ("amount", 0.85), ("breaths", 0.45)] },
            Preset { name: "Podcast voice", desc: "Strong, steady speech level even when the speaker leaves the microphone", values: &[("target", -18.0), ("range", 14.0), ("speed", 25.0), ("amount", 0.95), ("breaths", 0.7), ("gate", -46.0), ("lookahead", 40.0)] },
            Preset { name: "Word by word", desc: "Fast rider for rap and dense mixes; every syllable is held in place", values: &[("target", -19.0), ("range", 9.0), ("speed", 70.0), ("window", 120.0), ("lookahead", 60.0), ("amount", 0.9)] },
            Preset { name: "Slow hand", desc: "Barely moves, evens out verse and chorus on a bus or a whole song", values: &[("target", -18.0), ("range", 4.0), ("speed", 2.5), ("window", 1500.0), ("amount", 0.6), ("breaths", 0.0)] },
            Preset { name: "Lift the quiet words", desc: "Only turns up; loud words stay as sung", values: &[("moves", 1.0), ("target", -17.0), ("range", 9.0), ("speed", 25.0), ("breaths", 0.6)] },
            Preset { name: "Tame the shouts", desc: "Only turns down when a singer gets loud, without the sound of a compressor", values: &[("moves", 2.0), ("target", -24.0), ("range", 10.0), ("speed", 30.0), ("lookahead", 50.0), ("amount", 0.9)] },
            Preset { name: "Grow with the mix", desc: "Voice follows the level of the music in the sidechain, louder in choruses", values: &[("follow", 0.5), ("range", 8.0), ("speed", 12.0)] },
            Preset { name: "Bass line", desc: "Evens out notes that jump out or vanish, slowly enough to keep the low end clean", values: &[("target", -22.0), ("range", 6.0), ("speed", 20.0), ("window", 500.0), ("breaths", 0.0)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "gain", unit: "dB", desc: "Where the fader is now. If it stays at the edge of Range, Target is wrong." },
            MeterSpec { slot: 1, id: "level", unit: "LUFS", desc: "Loudness of the input right now, over about 40 ms." },
            MeterSpec { slot: 2, id: "average_level", unit: "LUFS", desc: "Average loudness of the words or notes so far, without pauses. A good value for Target." },
            MeterSpec { slot: 3, id: "target_now", unit: "LUFS", desc: "The target after Follow mix has moved it." },
            MeterSpec { slot: 4, id: "moving", unit: "", desc: "1 while the fader follows the sound, 0 while it rests in a pause or below Gate." },
            MeterSpec { slot: 5, id: "breath", unit: "", desc: "0 to 1: how much the sound right now is like a breath." },
            MeterSpec { slot: 6, id: "sidechain", unit: "", desc: "0 not used, 1 connected, 2 wanted by Follow mix but not connected, so the target stays put." },
        ],
        sidechain: true,
        new: || Box::new(Ride::new()),
    },
    hero,
    hero_params: &[],
};
