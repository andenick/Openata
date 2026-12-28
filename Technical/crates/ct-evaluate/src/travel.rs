//! Does each knob do something, all the way, without a jump or a way back?

use crate::case::{Case, is_drum, is_effect, is_monitor, is_tool};
use crate::limits::{STEP_LEVEL_LU, short};
use crate::measure::{Profile, Steps};
use crate::quality::{is_slow, worth_testing};
use crate::report::{Row, info, names, row, skip};
use crate::stage::{Phrase, Setting, Stage};
use crate::words;
use ct_core::{Note, Range};
use std::fmt::Write;

/// One knob moved from end to end at one starting sound.
pub struct Scan {
    pub at: Vec<f32>,
    pub profiles: Vec<Profile>,
    pub own: Steps,
}
/// What the scan says. Shares are of the whole travel, 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    /// Audible steps between the two places that differ most.
    pub reach: f32,
    /// Longest stretch in which less than one step happens.
    pub dead: f32,
    /// Where that stretch begins.
    pub dead_from: f32,
    /// Largest share of all change that happens in a twentieth of the travel.
    pub leap: f32,
    pub leap_at: f32,
    /// Steps by which level or brightness turn back, the smaller of rise and fall.
    pub back: f32,
    pub back_in: &'static str,
    /// From the low end to the high end.
    pub ends: Steps,
    /// How much more is left after letting go, in dB.
    pub left: f32,
    /// How much more there is in the first tenth of a second, in dB.
    pub early: f32,
    /// What changes most.
    pub mostly: &'static str,
}

impl Scan {
    fn gap(&self, i: usize, j: usize) -> Steps {
        self.profiles[i].steps_to(&self.profiles[j]).beyond(&self.own)
    }
    pub fn path(&self) -> Path {
        let n = self.at.len();
        let mut p = Path { ends: self.gap(0, n - 1), left: self.profiles[n - 1].left_db - self.profiles[0].left_db, early: self.profiles[n - 1].early_db - self.profiles[0].early_db, ..Default::default() };
        let all: Vec<Vec<f32>> = (0..n).map(|i| (0..n).map(|j| if j > i { self.gap(i, j).size() } else { 0.0 }).collect()).collect();
        for (i, r) in all.iter().enumerate() {
            for (j, v) in r.iter().enumerate() {
                if *v > p.reach {
                    p.reach = *v;
                    p.mostly = self.gap(i, j).largest();
                }
            }
            // How far one can turn from here before anything is heard.
            let still = (i + 1..n).take_while(|&j| (i..j).all(|k| all[k][j] < 1.0)).last().unwrap_or(i);
            if self.at[still] - self.at[i] > p.dead + 1e-6 {
                (p.dead, p.dead_from) = (self.at[still] - self.at[i], self.at[i]);
            }
        }
        // With its own variation left in: taken off each small move it would leave only the largest.
        let move_: Vec<f32> = (0..n).map(|j| if j == 0 { 0.0 } else { self.profiles[j - 1].steps_to(&self.profiles[j]).size() }).collect();
        let whole: f32 = move_.iter().sum();
        for j in 1..n {
            // A wider gap between two readings counts as evenly spread, the kindest guess.
            let share = move_[j] / whole.max(1.0) / ((self.at[j] - self.at[j - 1]) / 0.05).max(1.0);
            if share > p.leap {
                (p.leap, p.leap_at) = (share, self.at[j]);
            }
        }
        for (name, read) in [
            ("level", &(|p: &Profile| Some(p.lufs.max(-70.0) / STEP_LEVEL_LU)) as &dyn Fn(&Profile) -> Option<f32>),
            ("brightness", &|p| if p.is_silent() { None } else { p.bright.map(|b| b / crate::limits::STEP_BRIGHT_OCT) }),
        ] {
            let y: Vec<f32> = self.profiles.iter().filter_map(read).collect();
            let (mut up, mut down) = (0.0f32, 0.0f32);
            for i in 0..y.len() {
                for j in i + 1..y.len() {
                    up = up.max(y[j] - y[i]);
                    down = down.max(y[i] - y[j]);
                }
            }
            let own = if name == "level" { self.own.level.abs() } else { self.own.bright.abs() };
            let back = (up.min(down) - own).max(0.0);
            if back > p.back {
                (p.back, p.back_in) = (back, name);
            }
        }
        p
    }
}

fn phrase(stage: &Stage, i: usize) -> Phrase {
    let d = stage.def();
    let p = &d.params[i];
    let base = if is_slow(p) { Phrase::long(d) } else { Phrase::short(d) };
    let mut base = if p.group == "Touch" { base.touched(0.7, 0.7) } else { base };
    let n = p.name.to_lowercase();
    if n.contains("velocity") || n.contains("dynamics") {
        // How much a soft touch counts is heard only on soft notes.
        for t in &mut base.notes {
            if let Note::On { vel, .. } = &mut t.note {
                *vel = 0.25;
            }
        }
    }
    base
}

/// Moves knob `i` through `places` from the setting `s`, then looks once more in the middle of the
/// two stretches where most happens, so that a coarse row of places misses no jump.
pub fn scan(stage: &Stage, s: &Setting, i: usize, places: &[f32], ph: &Phrase, own: &Steps) -> Scan {
    let at = |v: f32| stage.profile(&s.with(i, v), ph);
    let mut out = Scan { at: places.to_vec(), profiles: places.iter().map(|v| at(*v)).collect(), own: *own };
    if stage.def().params[i].steps().is_none() {
        let mut gaps: Vec<(f32, f32)> = (1..places.len()).filter(|j| places[*j] - places[j - 1] > 0.06).map(|j| (out.gap(j - 1, j).size(), 0.5 * (places[j - 1] + places[j]))).collect();
        gaps.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, v) in gaps.iter().take(2).filter(|g| g.0 > 1.0) {
            let k = out.at.iter().position(|x| x > v).unwrap_or(out.at.len());
            out.at.insert(k, *v);
            out.profiles.insert(k, at(*v));
        }
    }
    out
}
/// How much the setting `s` varies by itself in a phrase.
///
/// Two places of a knob are played at the very same moment, so a turning speaker or a slow wave
/// stands alike in both and hides nothing. What counts is how much the sound scatters when the knob
/// moves by next to nothing. A list has no such small move; there it is half of what the sound
/// varies from one start to the next.
fn own(stage: &Stage, s: &Setting, i: usize, ph: &Phrase) -> Steps {
    let base = stage.profile(s, ph);
    if stage.def().params[i].steps().is_none() {
        let v = s.knobs[i];
        base.steps_to(&stage.profile(&s.with(i, if v < 0.5 { v + 0.002 } else { v - 0.002 }), ph))
    } else {
        stage.own_spread(s, ph, &base).times(0.5)
    }
}

pub struct Knob {
    pub index: usize,
    pub path: Path,
    /// Name of the starting sound the path was measured on.
    pub from: String,
    /// Loudness of each entry, for choices.
    pub loud: Vec<f32>,
}

fn places(p: &ct_core::ParamSpec, fine: usize) -> Vec<f32> {
    let n = p.steps().map_or(fine, |n| (n as usize).min(fine)).max(1);
    let mut v: Vec<f32> = (0..=n).map(|k| k as f32 / n as f32).collect();
    if let Some(s) = p.steps().filter(|s| *s > 0) {
        // Only places where a value of the list lies.
        v = v.iter().map(|x| (x * s as f32).round() / s as f32).collect();
        v.dedup();
    }
    v
}

pub fn run(c: &Case, thorough: bool) -> (Vec<Row>, String) {
    let st = c.stage;
    let d = st.def();
    let which = worth_testing(st.plugin);
    // Every tenth of the way, and finer where most happens. Plugins that cost next to nothing get
    // all 21 places.
    let fine = if thorough || st.load < 0.006 { 20 } else { 10 };
    let mut knobs: Vec<Knob> = st.each(&which, |&i| {
        let ph = phrase(st, i);
        let s = scan(st, &c.start, i, &places(&d.params[i], fine), &ph, &own(st, &c.start, i, &ph));
        let loud = if d.params[i].steps().is_some() { s.profiles.iter().map(|p| p.lufs).collect() } else { vec![] };
        Knob { index: i, path: s.path(), from: "default".into(), loud }
    });
    // A knob may only act together with others. The presets that turn it furthest from its start
    // are the ones whose maker heard something in it.
    let mut again: Vec<(usize, Setting, Phrase)> = vec![];
    for (k, kn) in knobs.iter().enumerate() {
        let i = kn.index;
        if is_effect(st) && (kn.path.reach < 3.0 || kn.path.dead > 0.4) {
            again.push((k, Setting { name: "held tone".into(), ..c.start.clone() }, Phrase::buzz()));
        }
        if kn.path.reach >= 3.0 {
            continue;
        }
        if is_drum(st) {
            again.push((k, Setting { name: "whole kit".into(), ..c.start.clone() }, Phrase::whole_kit()));
        }
        let mut by: Vec<_> = c.presets.iter().map(|h| ((h.setting.knobs[i] - c.start.knobs[i]).abs(), h)).collect();
        by.sort_by(|a, b| b.0.total_cmp(&a.0));
        again.extend(by.iter().take(2).map(|(_, h)| (k, h.setting.clone(), phrase(st, i))));
    }
    let more = st.each(&again, |(k, s, ph)| {
        let i = knobs[*k].index;
        scan(st, s, i, &places(&d.params[i], 10), ph, &own(st, s, i, ph)).path()
    });
    for ((k, s, _), p) in again.iter().zip(more) {
        // More to hear, or more of the way alive.
        let old = &knobs[*k].path;
        if if old.reach < 3.0 { p.reach > old.reach } else { p.reach >= 3.0 && p.dead < old.dead } {
            knobs[*k].path = p;
            knobs[*k].from = s.name.clone();
        }
    }
    (judge(c, &knobs, fine), table(c, &knobs, fine))
}

fn judge(c: &Case, knobs: &[Knob], fine: usize) -> Vec<Row> {
    let d = c.stage.def();
    let p = |k: &Knob| &d.params[k.index];
    let turn = |k: &&Knob| p(k).steps().is_none();
    let mut rows = vec![];
    let count = |id: &str, v: Vec<String>, clean: &str| row(id, v.len() as f32, if v.is_empty() { clean.to_string() } else { names(&v, 6) });
    let still: Vec<&Knob> = knobs.iter().filter(|k| k.path.reach < 3.0).collect();
    rows.push(count("C4d", still.iter().map(|k| format!("{} ({:.1})", p(k).name, k.path.reach)).collect(), &format!("All {} are heard at the default sound or in a preset that uses them", knobs.len())));
    rows.push(count("C5m", still.iter().filter(|k| k.index < 8).map(|k| p(k).name.to_string()).collect(), ""));
    let live: Vec<&Knob> = knobs.iter().filter(|k| k.path.reach >= 3.0).filter(turn).collect();
    let step = format!("In steps of {} % of the way{}", 100 / fine, if fine < 20 { ", 5 % where most happens" } else { "" });
    rows.push(count("C4p", live.iter().filter(|k| k.path.dead > 0.4).map(|k| format!("{} ({:.0} % from {})", p(k).name, k.path.dead * 100.0, p(k).format(p(k).to_plain(k.path.dead_from)))).collect(), &step));
    rows.push(count("C4l", live.iter().filter(|k| k.path.leap > 0.35).map(|k| format!("{} ({:.0} % at {})", p(k).name, k.path.leap * 100.0, p(k).format(p(k).to_plain(k.path.leap_at)))).collect(), &step));
    // Around a neutral middle both ends may well be alike.
    let one_way = |k: &&&Knob| !matches!(p(k).range, Range::Lin { min, max } if min < 0.0 && max > 0.0);
    rows.push(count("C4b", live.iter().filter(one_way).filter(|k| k.path.back > 3.0).map(|k| format!("{} ({:.0} steps of {})", p(k).name, k.path.back, k.path.back_in)).collect(), "Knobs with a neutral middle are left out"));
    // Choices: equal loudness among the entries. Lengths, speeds and touch are not engines.
    // Nor is a high-pass meant to be as loud as a low-pass.
    let filter = |k: &&Knob| matches!(p(k).range, Range::Choice(l) if l.iter().filter(|e| ["Low", "High", "Band", "Notch"].iter().any(|w| e.starts_with(w))).count() > 1);
    let filters: Vec<&str> = knobs.iter().filter(filter).map(|k| p(k).name).collect();
    let mut worst: Option<(f32, String)> = None;
    for k in knobs.iter().filter(|k| !filter(k)).filter(|k| matches!(p(k).range, Range::Choice(_)) && p(k).group != "Touch" && words::kind(p(k)) != "time" && !is_monitor(p(k))) {
        let heard: Vec<f32> = k.loud.iter().copied().filter(|v| *v > -70.0).collect();
        let (lo, hi) = heard.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
        if hi > lo && worst.as_ref().is_none_or(|w| hi - lo > w.0) {
            let at = |v: f32| k.loud.iter().position(|x| *x == v).unwrap_or(0) as f32 / (k.loud.len() - 1).max(1) as f32;
            let word = |v: f32| p(k).format(p(k).to_plain(at(v)));
            worst = Some((hi - lo, format!("{}: {} is loudest, {} quietest", p(k).name, word(hi), word(lo))));
        }
    }
    if let Some(w) = worst.as_mut().filter(|_| !filters.is_empty()) {
        w.1 += &format!("; left out because it is a filter: {}", filters.join(", "));
    }
    rows.push(match worst {
        // A low cut and a high cut of an equaliser are not meant to be equally loud.
        Some((v, n)) if is_tool(c.stage) => info("C3", v, n),
        Some((v, n)) => row("C3", v, n),
        None => skip("C3", "No choice that changes the sound"),
    });
    // The name says which way it goes.
    let mut told = 0;
    let mut wrong = vec![];
    for k in live.iter() {
        let Some(way) = words::way(p(k)) else { continue };
        let e = &k.path.ends;
        let v = match way {
            "louder" => e.level,
            "brighter" => e.bright,
            "darker" => -e.bright,
            "longer" => if e.release.abs() > e.decay.abs() { e.release } else { e.decay },
            "slower" => e.attack,
            "wider" => e.width,
            "higher" => e.pitch,
            _ => continue,
        };
        // A knob that acts on something this phrase does not show proves nothing.
        if v.abs() < 1.0 {
            continue;
        }
        told += 1;
        // A long decay over a held level, or a long release over a room, reads as a steeper slope.
        // Longer it is all the same if there is more sound. And gusts of wind have a rise of their
        // own, but slower means less at the start.
        let more = way == "longer" && (e.level > 0.0 || k.path.left > 0.0) || way == "slower" && k.path.early < 0.0;
        if v < 0.0 && !more {
            wrong.push(format!("{} should make it {way} ({} steps)", p(k).name, short(v)));
        }
    }
    rows.push(if told == 0 { skip("C6", "No knob with a direction in the dictionary could be judged") } else { count("C6", wrong, &format!("{told} names judged")) });
    if is_effect(c.stage) && c.short.is_silent() {
        rows.push(skip("C5s", "Silent as it opens"));
    }
    rows
}

fn table(c: &Case, knobs: &[Knob], fine: usize) -> String {
    let d = c.stage.def();
    let mut s = String::new();
    let _ = writeln!(s, "Knobs, moved from end to end in {fine} moves. reach: audible steps between the two places that differ most. dead: longest stretch without one step.");
    let _ = writeln!(s, "leap: largest share of the change in one twentieth of the way. back: steps by which level or brightness turn round. Own variation of the sound is taken off.\n");
    let _ = writeln!(s, "  {:<18}{:>6}{:>7}{:>7}{:>6}  {:<11}{:<12}", "knob", "reach", "dead", "leap", "back", "mostly", "measured on");
    for k in knobs {
        let p = &d.params[k.index];
        let pc = |v: f32| format!("{:.0} %", v * 100.0);
        let (dead, leap) = if p.steps().is_some() { (String::new(), String::new()) } else { (pc(k.path.dead), pc(k.path.leap)) };
        let _ = writeln!(s, "  {:<18}{:>6.1}{:>7}{:>7}{:>6.1}  {:<11}{:<12}", p.name, k.path.reach, dead, leap, k.path.back, k.path.mostly, k.from);
    }
    s
}
