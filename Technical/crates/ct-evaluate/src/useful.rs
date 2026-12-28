//! Usefulness: what throws a sound out. None of this proves that a sound is good.

use crate::case::{Case, is_drum, is_effect, is_monitor, is_tool, low_key};
use crate::limits::short;
use crate::measure::{BANDS, Marks, Profile, Steps, Stereo, cut, power_db};
use crate::report::{Row, info, names, row, skip};
use crate::stage::{Phrase, SR, Setting};
use ct_core::{Kind, Note, Source, Timed, Unit};
use ct_test::{Rng, db, off, on, peak};
use std::sync::OnceLock;

pub fn run(c: &Case, thorough: bool) -> Vec<Row> {
    let mut rows = twins(c);
    rows.extend(scattered(c, thorough));
    if c.stage.def().kind == Kind::Instrument {
        rows.extend(keys(c));
        rows.extend(hand(c));
        rows.extend(life(c));
    }
    rows.extend(in_a_mix(c));
    rows
}

/// Presets that a listener would take for each other. Loudness is left out: it is matched first.
fn twins(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let n = c.presets.len();
    // What only a hand or a camera moves is not played here.
    let hands: Vec<Vec<(Source, u16, i32)>> = c
        .presets
        .iter()
        .map(|h| {
            let still = |s: Source| matches!(s, Source::Camera(_) | Source::Wheel) || st.def().kind == Kind::Effect && s.is_played();
            let mut v: Vec<_> = h.setting.movement.routes().filter(|r| still(r.source)).map(|r| (r.source, r.param, (r.depth * 100.0) as i32)).collect();
            v.sort_by_key(|r| (r.0.id(), r.1));
            v
        })
        .collect();
    if n < 2 {
        return vec![skip("U1", "Fewer than two presets")];
    }
    let own = st.each(&c.presets, |h| st.own_spread(&h.setting, &h.phrase, &h.profile));
    // How far apart two presets are: beyond what each varies by itself, and in all.
    let apart = |a: &Profile, b: &Profile, i: usize, j: usize| {
        let s = a.steps_to(b);
        (s.beyond(&own[i].max(&own[j])).colour(), s.colour())
    };
    let mut pairs: Vec<((f32, f32), usize, usize)> = vec![];
    for i in 0..n {
        for j in i + 1..n {
            // Only sounds heard with the same phrase can be compared.
            let same = c.presets[i].phrase.notes.len() == c.presets[j].phrase.notes.len();
            if same {
                pairs.push((apart(&c.presets[i].profile, &c.presets[j].profile, i, j), i, j));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.0.total_cmp(&b.0.0));
    let mut close: Vec<_> = pairs.iter().copied().filter(|p| p.0.0 < 3.0).collect();
    let all = close.len();
    close.retain(|(_, i, j)| hands[*i] == hands[*j]);
    let left = all - close.len();
    if !close.is_empty() {
        // Some presets differ only under the hand, some effects only in how they bend a steady
        // tone. Those that seem alike are played again with pressure and slide, or with a buzz.
        let mut again: Vec<usize> = close.iter().flat_map(|c| [c.1, c.2]).collect();
        again.sort_unstable();
        again.dedup();
        let touched = st.each(&again, |i| {
            let h = &c.presets[*i];
            st.profile(&h.setting, &if is_effect(st) { Phrase::buzz() } else { h.phrase.clone().touched(0.8, 0.6) })
        });
        let get = |i: usize| again.iter().position(|k| *k == i).map(|k| &touched[k]);
        for (d, i, j) in &mut close {
            if let (Some(a), Some(b)) = (get(*i), get(*j)) {
                let more = apart(a, b, *i, *j);
                *d = (d.0.max(more.0), d.1.max(more.1));
            }
        }
        close.retain(|p| p.0.0 < 3.0);
    }
    // Twins for certain are those with less than three steps in all. If there is more, but each
    // sound differs as much from itself, nobody can tell from this.
    let open = close.iter().filter(|p| p.0.1 >= 3.0).count();
    close.retain(|p| p.0.1 < 3.0);
    close.sort_by(|a, b| a.0.1.total_cmp(&b.0.1));
    let mut hit = vec![false; n];
    for (_, i, j) in &close {
        (hit[*i], hit[*j]) = (true, true);
    }
    let list: Vec<String> = close.iter().map(|(d, i, j)| format!("{} = {} ({:.1})", c.presets[*i].setting.name, c.presets[*j].setting.name, d.1)).collect();
    let share = 100.0 * hit.iter().filter(|h| **h).count() as f32 / n as f32;
    let note = if close.is_empty() {
        pairs.first().map_or(String::new(), |(d, i, j)| format!("Closest: {} and {}, {:.1} steps", c.presets[*i].setting.name, c.presets[*j].setting.name, d.0))
    } else {
        names(&list, 3)
    };
    let note = if left > 0 { format!("{note}. {left} pairs left out, because only a hand or a camera tells them apart") } else { note };
    let note = if open > 0 { format!("{note}. {open} pairs undecided: they move as much by themselves as they differ") } else { note };
    vec![if is_tool(st) { info("U1", share, note + ". For information: presets of a tool are meant for different material") } else { row("U1", share, note) }]
}

/// Settings spread evenly over all knobs. The output knobs stay where they are.
fn scattered(c: &Case, thorough: bool) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let n = if thorough { 256 } else { 64 };
    let fixed = |p: &ct_core::ParamSpec| p.unit == Unit::Db && ["level", "output", "gain"].iter().any(|w| p.name.to_lowercase().contains(w)) || is_monitor(p);
    // Every knob steps by its own irrational number, so the points fill the space without clumps.
    let primes: Vec<f64> = (2u32..).filter(|k| (2..*k).take_while(|j| j * j <= *k).all(|j| k % j != 0)).take(d.params.len()).map(f64::from).collect();
    let points: Vec<Setting> = (1..=n)
        .map(|k| {
            let mut s = c.start.clone();
            for (i, p) in d.params.iter().enumerate() {
                if !fixed(p) {
                    s.knobs[i] = (primes[i].sqrt() * k as f64).fract() as f32;
                }
            }
            s
        })
        .collect();
    let phrase = if is_effect(st) { Phrase::short(d) } else { Phrase { notes: { let mut v = Phrase::short(d).notes; if !is_drum(st) { v.push(on(26_400, 60, 0.8)); v.push(off(48_000, 60)); v.sort_by_key(|t| t.at); } v }, ..Phrase::short(d) } };
    let got = st.each(&points, |s| {
        let x = st.render(s, &phrase);
        (Profile::of(&x, SR, phrase.marks), db(peak(&x.0).max(peak(&x.1))))
    });
    let silent = got.iter().filter(|g| g.0.lufs < -60.0).count();
    let loud = got.iter().filter(|g| g.1 > 6.0).count();
    let hottest = got.iter().map(|g| g.1).fold(f32::MIN, f32::max);
    let heard: Vec<&Profile> = got.iter().map(|g| &g.0).filter(|p| p.lufs >= -60.0).collect();
    let like = |own: &Steps| (0..heard.len()).filter(|&i| (0..heard.len()).any(|j| j != i && heard[i].steps_to(heard[j]).beyond(own).colour() < 1.0)).count();
    let copies = like(&Steps::default());
    let open = like(&c.own_short) - copies;
    let pc = |k: usize, of: usize| 100.0 * k as f32 / of.max(1) as f32;
    let about = format!("{n} settings; level and output knobs left alone");
    vec![
        row("U2s", pc(silent, n), about.clone()),
        row("U2l", pc(loud, n), format!("{about}; the loudest peaks at {hottest:+.1} dBFS")),
        {
            let about = if open > 0 { format!("{about}; {open} more undecided: the sound moves as much by itself") } else { about };
            if is_tool(st) { info("U2c", pc(copies, heard.len()), about) } else { row("U2c", pc(copies, heard.len()), about) }
        },
    ]
}

fn keys(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let mut rows = vec![];
    if !is_drum(st) {
        let all: Vec<u8> = (24..=96).step_by(6).collect();
        let got = st.each(&all, |k| {
            let p = Phrase::note(*k, 0.8, 1.0, 1.1);
            let x = st.profile(&c.still, &p);
            // Distance from the nearest C, C sharp... of any octave: a sound an octave lower is in tune.
            let cents = x.pitch.map(|f| {
                let e = 1200.0 * (f / 440.0).log2() - 100.0 * (*k as f32 - 69.0);
                e - 1200.0 * (e / 1200.0).round()
            });
            (x.lufs, cents)
        });
        let top = got.iter().map(|g| g.0).fold(f32::MIN, f32::max);
        // A key whose pitch cannot be read, because voices beat against each other, neither counts
        // nor breaks the run.
        let (mut best, mut run) = (0, 0);
        for g in &got {
            run = match g.1 {
                _ if g.0 <= top - 12.0 => 0,
                None => run,
                Some(e) => if e.abs() <= 5.0 { run + 1 } else { 0 },
            };
            best = best.max(run);
        }
        // Wind has a pitch too, but another one each time.
        let own = {
            let p = Phrase::note(60, 0.8, 1.0, 1.1);
            let f = st.each(&[0.0, 0.0731, 0.1919], |lead| Profile::of(&st.with(&c.still, |rig| st.play(rig, &p, *lead)), SR, p.marks).pitch);
            f[1..].iter().filter_map(|g| Some(1200.0 * ((*g)? / f[0]?).log2().abs())).fold(0.0, f32::max)
        };
        let quiet: Vec<String> = all.iter().zip(&got).filter(|(_, g)| g.0 <= top - 12.0).map(|(k, _)| k.to_string()).collect();
        let odd: Vec<String> = all.iter().zip(&got).filter(|(_, g)| g.0 > top - 12.0 && g.1.is_none_or(|e| e.abs() > 5.0)).map(|(k, g)| g.1.map_or(format!("{k} no clear pitch"), |e| format!("{k} {e:+.0} ct"))).collect();
        let mut note = String::from("Keys 24 to 96 in sixes, longest unbroken run; vibrato and drift turned off");
        if !quiet.is_empty() {
            note += &format!("; over 12 LU quieter: {}", names(&quiet, 6));
        }
        if !odd.is_empty() {
            note += &format!("; off pitch: {}", names(&odd, 5));
        }
        if got.iter().filter(|g| g.1.is_some()).count() < 4 {
            rows.push(skip("U3k", "Without a clear pitch"));
        } else if own > 5.0 {
            rows.push(skip("U3k", format!("The pitch of the same key differs by {own:.0} cents from one time to the next")));
        } else {
            rows.push(row("U3k", best as f32 * 0.5, note));
        }
    }
    let key = if is_drum(st) { 36 } else { 60 };
    let touch = st.each(&[0.1f32, 1.0], |v| st.profile(&c.start, &Phrase::note(key, *v, 1.0, 1.2)));
    let s = touch[0].steps_to(&touch[1]);
    let times = (s.level.abs() / 6.0).max(s.bright.abs() * crate::limits::STEP_BRIGHT_OCT / 0.15);
    rows.push(row("U3v", times, format!("Velocity 0.1 to 1.0: {:+.1} LU, {:+.2} octaves of brightness", s.level, s.bright * crate::limits::STEP_BRIGHT_OCT)));
    rows
}

/// A held note, touched after 0.3 s and listened to from 0.7 s on.
///
/// A drum is over by then, so there the finger moves from the start and all of it counts.
/// `before`: the finger lies at `slide` already when the note is struck, and all of it counts too.
fn touched(c: &Case, press: f32, slide: f32, before: bool) -> Profile {
    let st = c.stage;
    let (first, step, from) = if is_drum(st) || before { (0.0, 96, 0.0) } else { (0.3, 480, 0.7) };
    let key = if is_drum(st) { low_key(st) } else { 48 };
    let mut notes = vec![on(0, key, 0.7), off((1.9 * SR) as u32, key)];
    if before {
        // The way a controller sends it: for the whole channel, before the note.
        notes.insert(0, Timed { at: 0, note: Note::Timbre { v: slide, ch: 0, key: None } });
    }
    for i in 1..=10u32 {
        let (t, x) = ((first * SR) as u32 + i * step, i as f32 / 10.0);
        if press > 0.0 {
            notes.push(Timed { at: t, note: Note::Pressure { v: press * x, ch: 0, key: Some(key) } });
        }
        if slide > 0.0 && !before {
            notes.push(Timed { at: t, note: Note::Timbre { v: slide * x, ch: 0, key: Some(key) } });
        }
    }
    notes.sort_by_key(|t| t.at);
    let p = Phrase { secs: 2.2, sounding: 1.9, notes, marks: Marks { held: (0.0, 1.9), tail: (1.9, 2.2) } };
    let x = st.render(&c.start, &p);
    Profile::of(&cut(&x, SR, from, 1.9), SR, Marks { held: (0.0, 1.9 - from), tail: (1.8 - from, 1.9 - from) })
}

fn hand(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let places = [(0.0, 0.0), (0.2, 0.0), (0.4, 0.0), (0.6, 0.0), (0.8, 0.0), (1.0, 0.0), (0.0, 0.5), (0.0, 1.0)];
    let got = st.each(&places, |(p, s)| touched(c, *p, *s, false));
    let struck = st.each(&[0.0, 1.0], |s| touched(c, 0.0, *s, true));
    let word = |s: &Steps| format!("Mostly {}: {:+.1} LU, {:+.2} octaves of brightness", s.largest(), s.level, s.bright * crate::limits::STEP_BRIGHT_OCT);
    let press = got[0].steps_to(&got[5]);
    let slide = got[0].steps_to(&got[7]);
    // Some let the place of the finger count when the note is struck, like a real string.
    let place = struck[0].steps_to(&struck[1]);
    let (slide, how) = if place.size() > slide.size() { (place, ", as the note is struck") } else { (slide, "") };
    let which = |id: &str| st.def().params.iter().find(|p| p.id == id).map_or(String::new(), |p| format!(" ({})", p.format(p.default)));
    let mut rows = vec![
        row("U4p", press.size(), word(&press) + &which("press_to")),
        row("U4s", slide.size(), word(&slide) + how + &which("slide_to")),
    ];
    // Level and brightness on the way down to the bottom of the pad.
    let turn = |y: Vec<f32>| {
        let (mut up, mut down) = (0.0f32, 0.0f32);
        for i in 0..y.len() {
            for j in i + 1..y.len() {
                (up, down) = (up.max(y[j] - y[i]), down.max(y[i] - y[j]));
            }
        }
        up.min(down)
    };
    let l = turn(got[..6].iter().map(|p| p.lufs.max(-70.0)).collect());
    let b = turn(got[..6].iter().filter_map(|p| p.bright).map(|b| b / crate::limits::STEP_BRIGHT_OCT).collect());
    rows.push(row("U4b", l.max(b), format!("Six pressures: level {} and brightness {} steps back", short(l), short(b))));
    rows
}

fn life(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let mut rows = vec![];
    let slow: Vec<&Setting> =
        c.presets.iter().filter(|h| ["pad", "drone", "evol", "moving", "drift", "alive", "breath"].iter().any(|w| h.words.contains(w))).map(|h| &h.setting).take(if st.load > 0.08 { 1 } else { 3 }).collect();
    if is_drum(st) {
        rows.push(skip("U6", "Drums do not hold"));
    } else if slow.is_empty() {
        rows.push(skip("U6", "No preset calls itself a pad, a drone or moving"));
    } else {
        let got = st.each(&slow, |s| {
            // Sixteen seconds are eight bars at 120 bpm. The first two are left to the attack.
            let mut x = st.with(s, |rig| {
                let z = vec![0.0; (16.0 * SR) as usize];
                st.count(z.len());
                rig.run(&z, &z, None, &[on(0, 48, 0.7), on(0, 55, 0.7), on(0, 60, 0.7)])
            });
            x = cut(&x, SR, 2.0, 16.0);
            movement(&x)
        });
        let still: Vec<String> = got.iter().zip(&slow).filter(|(g, _)| g.0 < 2.0).map(|(g, s)| format!("{} ({:.1})", s.name, g.0)).collect();
        let list: Vec<String> = got.iter().zip(&slow).map(|(g, s)| format!("{} {:.1} steps of {}", s.name, g.0, g.1)).collect();
        rows.push(row("U6", still.len() as f32, names(&list, 3)));
    }
    let key = if is_drum(st) { 36 } else { 60 };
    let x = st.with(&c.start, |rig| {
        let z = vec![0.0; (6.0 * SR) as usize];
        st.count(z.len());
        let ev: Vec<Timed> = (0..8u32).flat_map(|k| [on(k * 36_000, key, 0.7), off(k * 36_000 + 18_000, key)]).collect();
        rig.run(&z, &z, None, &ev)
    });
    let m = Marks { held: (0.0, 0.37), tail: (0.38, 0.75) };
    let each: Vec<Profile> = (0..8).map(|k| Profile::of(&cut(&x, SR, k as f32 * 0.75, (k + 1) as f32 * 0.75), SR, m)).collect();
    // The first note has silence before it, the others the end of the last.
    let far = (1..8).flat_map(|i| (i + 1..8).map(move |j| (i, j))).map(|(i, j)| each[i].steps_to(&each[j]).size()).fold(0.0, f32::max);
    rows.push(row("U6r", far, if far < 0.05 { "Every stroke is the same, as from a machine" } else { "Largest difference among notes 2 to 8" }));
    rows
}

/// Slow change in audible steps, and in what: the spread of level, brightness and width read every
/// quarter of a second, with a straight line taken off so that a decay does not count.
pub fn movement(x: &Stereo) -> (f32, &'static str) {
    let n = (0.25 * SR) as usize;
    let m = Marks { held: (0.0, 0.2), tail: (0.2, 0.25) };
    let parts: Vec<Profile> = x.0.chunks_exact(n).zip(x.1.chunks_exact(n)).map(|(l, r)| Profile::of(&(l.to_vec(), r.to_vec()), SR, m)).collect();
    let swing = |y: Vec<f32>, step: f32| {
        let n = y.len() as f32;
        if n < 4.0 {
            return 0.0;
        }
        let (mx, my) = ((n - 1.0) / 2.0, y.iter().sum::<f32>() / n);
        let sxy: f32 = y.iter().enumerate().map(|(i, v)| (i as f32 - mx) * (v - my)).sum();
        let sxx: f32 = (0..y.len()).map(|i| (i as f32 - mx).powi(2)).sum();
        let flat: Vec<f32> = y.iter().enumerate().map(|(i, v)| v - my - sxy / sxx * (i as f32 - mx)).collect();
        (flat.iter().copied().fold(f32::MIN, f32::max) - flat.iter().copied().fold(f32::MAX, f32::min)) / step
    };
    let live: Vec<&Profile> = parts.iter().filter(|p| !p.is_silent()).collect();
    [
        (swing(live.iter().map(|p| p.lufs).collect(), crate::limits::STEP_LEVEL_LU), "level"),
        (swing(live.iter().filter_map(|p| p.bright).collect(), crate::limits::STEP_BRIGHT_OCT), "brightness"),
        (swing(live.iter().map(|p| p.width).collect(), crate::limits::STEP_WIDTH), "width"),
    ]
    .into_iter()
    .max_by(|a, b| a.0.total_cmp(&b.0))
    .unwrap()
}

/// Two bars of drums, bass and chords at 120 bpm, made here from plain waves, so that it stays the
/// same whatever happens to the plugins.
pub fn backing() -> &'static Stereo {
    static B: OnceLock<Stereo> = OnceLock::new();
    B.get_or_init(|| {
        let n = (2.5 * SR) as usize;
        let mut rng = Rng(4242);
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        let (mut dark, mut pads) = (0.0f32, [0.0f32; 2]);
        for i in 0..n {
            let t = i as f32 / SR;
            let beat = t % 0.5;
            let tau = std::f32::consts::TAU;
            let kick = (tau * (48.0 * beat + 7.0 * (1.0 - (-beat * 35.0).exp()))).sin() * (-beat * 8.0).exp();
            let back = (t + 0.5) % 1.0;
            let snare = (rng.bipolar() * 0.6 + (tau * 190.0 * back).sin() * 0.5) * (-back * 16.0).exp();
            let hat = rng.bipolar() * (-(t % 0.25) * 55.0).exp();
            // A saw bass through a gentle filter, on the off-beats.
            let b = (t + 0.25) % 0.5;
            let saw = 2.0 * (t * 55.0).fract() - 1.0;
            dark += (saw - dark) * 0.05;
            let bass = dark * (-b * 4.0).exp();
            for (ch, p) in pads.iter_mut().enumerate() {
                let w: f32 = [220.0f32, 261.63, 329.63, 392.0].iter().map(|f| 2.0 * (t * f * (1.0 + 0.002 * ch as f32)).fract() - 1.0).sum();
                *p += (w * 0.25 - *p) * 0.2;
            }
            let mid = 0.5 * kick + 0.22 * snare + 0.1 * hat + 0.45 * bass;
            l[i] = mid + 0.16 * pads[0];
            r[i] = mid + 0.16 * pads[1];
        }
        (l, r)
    })
}

/// Share of a sound's own cells (43 ms by one ear band) in which it is louder than the backing when
/// it lies `under` LU below it.
pub fn heard_share(sound: &Profile, bed: &Profile, under: f32) -> f32 {
    if sound.is_silent() {
        return 0.0;
    }
    let shift = bed.lufs - under - sound.lufs;
    let cell = |v: f32| power_db(v as f64);
    let top = sound.mel.iter().flatten().map(|v| cell(*v)).fold(f32::MIN, f32::max);
    let (mut mine, mut over) = (0, 0);
    for (a, b) in sound.mel.iter().zip(&bed.mel) {
        for k in 0..BANDS {
            let v = cell(a[k]);
            if v > top - 30.0 {
                mine += 1;
                over += (v + shift > cell(b[k])) as u32;
            }
        }
    }
    over as f32 / mine.max(1) as f32
}

fn in_a_mix(c: &Case) -> Vec<Row> {
    let n = c.presets.len();
    if n == 0 {
        return vec![];
    }
    let mut rows = vec![];
    let pc = |k: usize| 100.0 * k as f32 / n as f32;
    if is_drum(c.stage) {
        rows.push(skip("U5", "The backing has drums of its own"));
    } else if !is_effect(c.stage) {
        let bed = Profile::of(backing(), SR, Marks { held: (0.0, 2.4), tail: (2.4, 2.5) });
        let share: Vec<f32> = c.presets.iter().map(|h| heard_share(&h.profile, &bed, 6.0)).collect();
        let mut low: Vec<(f32, &str)> = share.iter().zip(&c.presets).filter(|(s, _)| **s < 0.25).map(|(s, h)| (*s, h.setting.name.as_str())).collect();
        low.sort_by(|a, b| a.0.total_cmp(&b.0));
        let list: Vec<String> = low.iter().map(|x| format!("{} ({:.0} %)", x.1, x.0 * 100.0)).collect();
        rows.push(row("U5", pc(low.len()), format!("6 LU under drums, bass and chords; median heard in {:.0} % of its cells. {}", crate::measure::median(&share) * 100.0, names(&list, 3))));
    }
    // What a single speaker loses.
    let mut thin = vec![];
    let mut wide = vec![];
    for h in &c.presets {
        let (mut both, mut sum) = (0.0f64, 0.0f64);
        for (a, b) in h.sound.0.iter().zip(&h.sound.1) {
            both += 0.5 * ((*a as f64).powi(2) + (*b as f64).powi(2));
            sum += (0.5 * (a + b) as f64).powi(2);
        }
        let loss = power_db(both) - power_db(sum);
        if loss > 3.0 && !h.profile.is_silent() {
            thin.push(format!("{} (-{:.1} dB)", h.setting.name, loss));
        }
        let a = ct_analysis::analyse(&h.sound.0, &h.sound.1, SR);
        let low: f64 = a.bands[..2].iter().filter_map(|b| b.db).map(|v| 10f64.powf(v / 10.0)).sum();
        let all = a.rms_dbfs.map_or(0.0, |v| 10f64.powf(v / 10.0));
        // Only where the bass matters: a twentieth of the power or more.
        if low > 0.05 * all && a.correlation_below_120hz.is_some_and(|c| c < 0.9) {
            wide.push(format!("{} ({:.2})", h.setting.name, a.correlation_below_120hz.unwrap_or(0.0)));
        }
    }
    rows.push(row("U5m", pc(thin.len()), names(&thin, 4)));
    rows.push(row("U5c", pc(wide.len()), names(&wide, 4)));
    rows
}
