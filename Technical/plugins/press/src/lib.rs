//! Press: three bands squeezed between a ceiling that pushes down and a floor that pushes up.

mod dsp;

use ct_core::viz::HIST;
use ct_core::*;
use ct_ui::theme::regular;
use ct_ui::{Align2, Hero, Plugin, Pos2, Rect, pos2, vec2};
use dsp::Press;

params! {
    DEPTH = P::pct("depth", "Depth", 0.5).desc("How much of everything. 20 % is polish, 50 % is dense and forward, 100 % is the flat, hissing wall of sound.");
    UP = P::pct("up", "Push up", 0.75).desc("Lifts whatever is quieter than the floor of each band: room, tails, breath and detail come forward.");
    DOWN = P::pct("down", "Push down", 0.75).desc("Holds whatever is louder than the ceiling of each band. At 100 % nothing gets past it for long.");
    TIME = P::log("time", "Time", 0.1, 10.0, 1.0).unit(Unit::Percent).desc("Scales every attack and release. Low is gritty and grabs hits, high is slow and smooth. 100 % suits most music.");
    TAME = P::pct("high_tame", "High tame", 0.35).desc("Keeps the highs from passing the mids, which is where this kind of processing turns harsh. Raise it if cymbals or breaths hurt.");
    GUARD = P::db("noise_guard", "Noise guard", -90.0, -30.0, -70.0).desc("Sound below this level is not lifted, so hiss and hum stay down. Raise it if noise swells in the gaps.");
    OUTPUT = P::db("output", "Output", -24.0, 24.0, 0.0).desc("Final level, on top of the automatic level match.");
    MIX = P::pct("mix", "Mix", 1.0).desc("Blend with the unpressed sound, phase aligned so that nothing hollows out. 30 % of a heavy setting adds detail without flattening.");
    LOW_SPLIT = P::hz("low_split", "Low split", 40.0, 500.0, 120.0).group("Bands").desc("Where the low band ends. Put it above the kick and below the body of the bass or voice.");
    HIGH_SPLIT = P::hz("high_split", "High split", 1000.0, 10000.0, 2800.0).group("Bands").desc("Where the high band begins. Higher leaves voices whole and works on air only.");
    LEVEL = P::db("low_level", "Low level", -12.0, 12.0, 0.0).group("Bands").desc("Volume of the low band after pressing.");
    LEVEL_M = P::db("mid_level", "Mid level", -12.0, 12.0, 0.0).group("Bands").desc("Volume of the middle band after pressing.");
    LEVEL_H = P::db("high_level", "High level", -12.0, 12.0, 0.0).group("Bands").desc("Volume of the high band after pressing.");
    CEILING = P::db("low_ceiling", "Low ceiling", -60.0, 0.0, -28.0).group("Windows").desc("Peaks of the low band above this are pushed down. Drag the upper plate of the left column.");
    CEILING_M = P::db("mid_ceiling", "Mid ceiling", -60.0, 0.0, -30.0).group("Windows").desc("Peaks of the middle band above this are pushed down. Drag the upper plate of the middle column.");
    CEILING_H = P::db("high_ceiling", "High ceiling", -60.0, 0.0, -38.0).group("Windows").desc("Peaks of the high band above this are pushed down. Drag the upper plate of the right column.");
    FLOOR = P::db("low_floor", "Low floor", -70.0, 0.0, -38.0).group("Windows").desc("Low band quieter than this is lifted towards it. Drag the lower plate of the left column.");
    FLOOR_M = P::db("mid_floor", "Mid floor", -70.0, 0.0, -40.0).group("Windows").desc("Middle band quieter than this is lifted towards it. Drag the lower plate of the middle column.");
    FLOOR_H = P::db("high_floor", "High floor", -70.0, 0.0, -50.0).group("Windows").desc("High band quieter than this is lifted towards it. Drag the lower plate of the right column.");
    MATCH = P::toggle("level_match", "Level match", true).group("Check").desc("Keeps the result as loud as the input, so you hear density and not volume. It listens for a few seconds after a change, then settles.");
    LISTEN = P::choice("listen", "Listen", &["All", "Low", "Mid", "High"], 0).group("Check").desc("Plays one band alone. Set back to All when done.");
}

const LO: f32 = -72.0;
const HI: f32 = 0.0;

fn hero(h: &mut Hero) {
    let r = Rect::from_min_max(h.rect.min + vec2(30.0, 0.0), h.rect.max - vec2(0.0, 26.0));
    let y = |db: f32| r.bottom() - (db.clamp(LO, HI) - LO) / (HI - LO) * r.height();
    let db_at = move |py: f32| LO + (r.bottom() - py) / r.height() * (HI - LO);
    let x = |hz: f32| r.left() + (hz / 20.0).ln() / 1000f32.ln() * r.width();
    let hz_at = move |px: f32| 20.0 * 1000f32.powf(((px - r.left()) / r.width()).clamp(0.0, 1.0));
    let (low, high) = (h.p(LOW_SPLIT), h.p(HIGH_SPLIT));
    let edges = [r.left() - 5.0, x(low), x(high), r.right() + 5.0];
    let (open, faint) = (h.th.field_hi, h.th.ink_a(0.8));
    let solo = h.p(LISTEN) as usize;
    let line = h.rect.bottom();
    for d in [-12.0, -24.0, -36.0, -48.0, -60.0] {
        h.ui.painter().text(pos2(r.left() - 6.0, y(d)), Align2::RIGHT_CENTER, format!("{d:.0}"), regular(11.0), faint);
    }

    for b in 0..3 {
        let col = Rect::from_min_max(pos2(edges[b] + 5.0, r.top()), pos2(edges[b + 1] - 5.0, r.bottom()));
        let (ceiling, floor) = (h.p(CEILING + b), h.p(FLOOR + b));
        let dim = if solo == 0 || solo == b + 1 { 1.0 } else { 0.35 };
        // Two plates and the opening between them.
        let plate = h.th.ink_a(0.16);
        h.block(col, 0.0, plate);
        h.block(Rect::from_x_y_ranges(col.x_range(), y(ceiling.max(floor))..=y(floor.min(ceiling))), 0.0, open);
        let ink = h.th.ink_a(dim);
        h.block(Rect::from_x_y_ranges(col.x_range(), y(ceiling) - 3.0..=y(ceiling)), 0.0, ink);
        h.block(Rect::from_x_y_ranges(col.x_range(), y(floor)..=y(floor) + 3.0), 0.0, ink);
        // Level over the last second and a half: thin before, thick after.
        let mut v = vec![0.0; HIST];
        h.sh.viz.history(b).latest(&mut v);
        let n = HIST / 2;
        let from = col.left() + 28.0;
        for (which, width, alpha) in [(0, 1.0, 0.8), (1, 2.5, 1.0)] {
            let mut run: Vec<Pos2> = vec![];
            for k in 0..n {
                let heard = v[2 * k] > LO;
                if heard {
                    run.push(pos2(from + k as f32 / (n - 1) as f32 * (col.right() - from), y(v[2 * k + which])));
                }
                if (!heard || k == n - 1) && !run.is_empty() {
                    h.line_a(std::mem::take(&mut run), width, alpha * dim);
                }
            }
        }
        let hx = col.left() + 14.0;
        h.handle(pos2(hx, y(ceiling) - 1.5), 7.0, None, Some((CEILING + b, &db_at)));
        h.handle(pos2(hx, y(floor) + 1.5), 7.0, None, Some((FLOOR + b, &db_at)));
        // Name and the gain right now, under the column.
        let g = h.slot(b);
        let g = if g.abs() < 0.05 { 0.0 } else { g };
        let c = col.center().x;
        h.title(pos2(c - 6.0, line), Align2::RIGHT_BOTTOM, ["Low", "Mid", "High"][b]);
        h.number(pos2(c, line + 1.0), Align2::LEFT_BOTTOM, 15.0, format!("{g:+.1}"));
    }
    for (hz, i) in [(low, LOW_SPLIT), (high, HIGH_SPLIT)] {
        h.handle(pos2(x(hz), r.bottom() - 9.0), 7.0, Some((i, &hz_at)), None);
        let t = if hz < 1000.0 { format!("{hz:.0} Hz") } else { format!("{:.1} kHz", hz / 1000.0) };
        h.note(pos2(x(hz), line - 1.0), Align2::CENTER_BOTTOM, t);
    }
}

pub static PLUGIN: Plugin = Plugin {
    def: PluginDef {
        slug: "press",
        name: "Press",
        kind: Kind::Effect,
        family: Family::Dynamics,
        tagline: "Three-band compressor that pushes down and up",
        guide: "Use Press to make a sound dense, detailed and forward: synths, drums, vocals, whole mixes. Start at Depth 30 to 50 % and compare; Level match keeps loudness equal, so what you hear is density. Push up brings out quiet detail, Push down controls peaks; balance the two. If it turns harsh raise High tame, if hiss swells between notes raise Noise guard. Time under 50 % is gritty, over 200 % is smooth. For a mix keep Depth under 30 % or lower Mix. The gain meters show each band: beyond 10 dB either way is an effect.",
        params: PARAMS,
        presets: &[
            Preset { name: "Synth up front", desc: "Dense, bright and wide-awake; the classic up and down sound with the harshness held back", values: &[("depth", 0.75), ("up", 0.75), ("down", 0.8), ("high_tame", 0.4)] },
            Preset { name: "Mix polish", desc: "A little density over a whole song; slow and hardly noticeable", values: &[("depth", 0.25), ("up", 0.6), ("down", 0.7), ("time", 2.0), ("high_tame", 0.5)] },
            Preset { name: "Vocal detail", desc: "Lifts breath, consonants and word endings without adding noise", values: &[("depth", 0.45), ("up", 0.8), ("down", 0.5), ("time", 0.8), ("high_tame", 0.65), ("noise_guard", -54.0), ("low_split", 160.0), ("high_split", 4200.0), ("low_level", -2.0)] },
            Preset { name: "Drum grit", desc: "Fast and rough, pulls the room out of a drum loop", values: &[("depth", 0.8), ("up", 0.7), ("down", 0.9), ("time", 0.22), ("high_tame", 0.45), ("low_level", 1.5)] },
            Preset { name: "Flat wall", desc: "Everything at once at the same level, for risers and sound design", values: &[("depth", 1.0), ("up", 1.0), ("down", 1.0), ("time", 0.6), ("high_tame", 0.1), ("noise_guard", -80.0)] },
            Preset { name: "Plain multiband", desc: "Downward only: three ordinary compressors for a boomy or spiky bus", values: &[("depth", 0.7), ("up", 0.0), ("down", 0.75), ("time", 1.3), ("high_tame", 0.0)] },
            Preset { name: "Only upwards", desc: "Quiet parts rise and peaks stay untouched, good for pads, ambience and piano", values: &[("depth", 0.7), ("up", 0.8), ("down", 0.0), ("time", 2.5), ("high_tame", 0.4)] },
            Preset { name: "Parallel sheen", desc: "A crushed copy tucked under the original for detail and air", values: &[("depth", 0.9), ("up", 0.9), ("down", 0.9), ("high_tame", 0.25), ("high_level", 2.0), ("mix", 0.3)] },
        ],
        bank: include_str!("../presets.json"),
        meters: &[
            MeterSpec { slot: 0, id: "low_gain", unit: "dB", desc: "Gain of the low band now. Positive is lifted, negative is held down." },
            MeterSpec { slot: 1, id: "mid_gain", unit: "dB", desc: "Gain of the middle band now." },
            MeterSpec { slot: 2, id: "high_gain", unit: "dB", desc: "Gain of the high band now, including High tame." },
            MeterSpec { slot: 3, id: "tamed", unit: "dB", desc: "How much High tame is holding back." },
            MeterSpec { slot: 4, id: "match_gain", unit: "dB", desc: "Gain that Level match is adding." },
            MeterSpec { slot: 5, id: "low_input", unit: "dB", desc: "Peak level of the low band before pressing. Compare it with its ceiling and floor." },
            MeterSpec { slot: 6, id: "mid_input", unit: "dB", desc: "Peak level of the middle band before pressing." },
            MeterSpec { slot: 7, id: "high_input", unit: "dB", desc: "Peak level of the high band before pressing." },
        ],
        sidechain: false,
        new: || Box::new(Press::new()),
    },
    hero,
    #[allow(clippy::single_range_in_vec_init)]
    hero_params: &[CEILING..FLOOR_H + 1],
};
