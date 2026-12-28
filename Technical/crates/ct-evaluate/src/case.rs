//! What several tests of one plugin share: its default sound, its presets as sound and as numbers,
//! and a steady dark sound for finding clicks.

use crate::measure::{Profile, Splash, Stereo, Steps, offset};
use crate::stage::{Phrase, SR, Setting, Stage, words_of};
use ct_core::{Family, Kind, Movement, Timed};
use ct_test::{Rig, off, on, sine};

pub struct Heard {
    pub setting: Setting,
    pub words: String,
    pub phrase: Phrase,
    pub sound: Stereo,
    pub profile: Profile,
    pub offset_db: f32,
}
/// The sound for click tests.
pub struct Calm {
    pub setting: Setting,
    /// It keeps sounding while a key is held. If not, it is struck again before every jump.
    pub holds: bool,
}
pub struct Case<'a> {
    pub stage: &'a Stage,
    pub start: Setting,
    /// The same without vibrato, drift, beating and the like, for reading pitches.
    pub still: Setting,
    /// Default sound with the short phrase, and how much it varies by itself.
    pub short: Profile,
    pub own_short: Steps,
    pub presets: Vec<Heard>,
    pub calm: Calm,
}

pub fn is_drum(s: &Stage) -> bool {
    s.def().family == Family::Drum
}
/// Tools that correct or measure. They may open neutral, and their presets are starting points for
/// different material, so on one piece of music many of them sound alike.
pub fn is_tool(s: &Stage) -> bool {
    matches!(s.def().family, Family::Utility | Family::Tone | Family::Dynamics)
}
/// A switch for checking what the plugin does, not for making sound.
pub fn is_monitor(p: &ct_core::ParamSpec) -> bool {
    matches!(p.name, "Listen" | "Delta")
}
pub fn is_effect(s: &Stage) -> bool {
    s.def().kind == Kind::Effect
}

impl<'a> Case<'a> {
    pub fn new(stage: &'a Stage) -> Self {
        let d = stage.def();
        let start = Setting::start(d);
        let phrase = Phrase::short(d);
        let short = stage.profile(&start, &phrase);
        let own_short = stage.own_spread(&start, &phrase, &short);
        let entries: Vec<_> = d.library().iter().collect();
        let presets = stage.each(&entries, |e| {
            let words = words_of(e);
            let phrase = Phrase::for_use(d, &words);
            let setting = Setting::of(e);
            let sound = stage.render(&setting, &phrase);
            let profile = Profile::of(&sound, SR, phrase.marks);
            let offset_db = offset(&sound);
            Heard { setting, words, phrase, sound, profile, offset_db }
        });
        let calm = calm(stage, &start, &presets);
        let mut still = start.clone();
        for (i, p) in d.params.iter().enumerate() {
            let n = p.name.to_lowercase();
            if p.steps().is_none() && ["vibrato", "drift", "looseness", "human", "wow", "flutter", "wobble", "warble", "unsteady", "chorus", "motion", "wear", "age", "beat", "beating", "detune"].contains(&n.as_str()) {
                still.knobs[i] = if p.is_bipolar() { p.to_norm(0.0) } else { 0.0 };
            }
        }
        Self { stage, start, still, short, own_short, presets, calm }
    }
}

pub fn low_key(s: &Stage) -> u8 {
    if is_drum(s) { 36 } else { 45 }
}

/// The darkest sound that keeps sounding, from the default and up to a dozen presets.
fn calm(stage: &Stage, start: &Setting, presets: &[Heard]) -> Calm {
    if is_effect(stage) {
        return Calm { setting: start.clone(), holds: true };
    }
    let every = presets.len().div_ceil(12).max(1);
    let mut try_: Vec<Setting> = vec![start.clone()];
    try_.extend(presets.iter().step_by(every).map(|h| Setting { movement: Movement::default(), ..h.setting.clone() }));
    let seen = stage.each(&try_, |s| {
        let x = stage.with(s, |rig| {
            let n = (1.3 * SR) as usize;
            stage.count(n);
            let z = vec![0.0; n];
            rig.run(&z, &z, None, &[on(0, low_key(stage), 0.6)])
        });
        let splash = Splash::of(&x, SR);
        let r = |a: f32, b: f32| ct_test::rms(&x.0[(a * SR) as usize..(b * SR) as usize]).max(ct_test::rms(&x.1[(a * SR) as usize..(b * SR) as usize]));
        let holds = r(1.1, 1.3) > 0.1 * r(0.1, 0.5).max(1e-4);
        (holds, splash.against(0.0, splash.top((0.6 * SR) as usize, (1.25 * SR) as usize)).db)
    });
    let best = try_.iter().zip(&seen).filter(|(_, s)| s.0).min_by(|a, b| a.1.1.total_cmp(&b.1.1));
    match best {
        Some((s, _)) => Calm { setting: s.clone(), holds: true },
        None => Calm { setting: start.clone(), holds: false },
    }
}

/// Runs the calm sound while `change` is called at given moments. `gap` samples lie between two
/// calls, and the first comes after `lead`. Returns the sound and the moments.
pub fn disturb(stage: &Stage, calm: &Calm, setting: &Setting, times: usize, mut change: impl FnMut(&mut Rig, usize)) -> (Stereo, Vec<usize>, usize) {
    // Not a multiple of anything, so that every jump meets another phase of the sound.
    let gap = if calm.holds { 12_491 } else { 24_011 };
    let lead = if calm.holds { 28_813 } else { 9_601 };
    let key = low_key(stage);
    stage.with(setting, |rig| {
        let (mut out, mut at) = ((vec![], vec![]), vec![]);
        let mut done = 0usize;
        let tone = if is_effect(stage) { sine(220.0, 0.25, SR, (lead + gap * times + 64) as f32 / SR) } else { vec![] };
        let mut step = |rig: &mut Rig, n: usize, notes: &[Timed]| {
            let (l, r) = if tone.is_empty() { (vec![0.0; n], vec![0.0; n]) } else { (tone[done..done + n].to_vec(), tone[done..done + n].to_vec()) };
            let side = stage.def().sidechain.then_some((&l[..], &r[..]));
            let o = rig.run(&l, &r, side, notes);
            stage.count(n);
            out.0.extend(o.0);
            out.1.extend(o.1);
            done += n;
        };
        if calm.holds {
            step(rig, lead, &[on(0, key, 0.6)]);
        }
        for k in 0..times {
            if calm.holds {
                at.push(lead + k * gap);
                change(rig, k);
                step(rig, gap, &[]);
            } else {
                step(rig, lead, &[off(0, key), on(0, key, 0.6)]);
                at.push(k * gap + lead);
                change(rig, k);
                step(rig, gap - lead, &[]);
            }
        }
        (out, at, gap)
    })
}
