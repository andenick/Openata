//! Accuracy of simulation, where a number outside this project exists: an equation, a published
//! table, or a measurement of a real instrument. Report 22, section 6. A plugin without a test here
//! gets an open "skip", never a silent pass.
//!
//! Knobs are found by id. If one has gone, the test says so and leaves the rest alone.

use crate::limits::{Limit, short};
use crate::measure::{median, power_db, wobble};
use crate::report::{Row, against, skip};
use crate::stage::{SR, Setting, Stage};
use ct_core::{Note, Timed};
use ct_dsp::measure::{cents, partial_hz, rt60_band, spectrum, tone, white_noise};
use ct_test::{on, sine};
use std::f64::consts::TAU;

type Knobs<'a> = &'a [(&'a str, f32)];

pub fn run(st: &Stage) -> Vec<Row> {
    let got = match st.def().slug {
        "tine" => tine(st),
        "drawbar" => drawbar(st),
        "whirl" => whirl(st),
        "anvil" => anvil(st),
        "zither" => zither(st),
        "bowl" => bowl(st),
        "vowel" => vowel(st),
        "thud" => thud(st),
        "rudiment" => rudiment(st),
        "reel" => reel(st),
        "clearing" => clearing(st),
        "places" => places(st),
        "squeeze" => squeeze(st),
        _ => return vec![skip("S", "No reference is measured here for this plugin; see NOTES.md for its own claims")],
    };
    if got.is_empty() { vec![skip("S", "A knob this test needs has another id now, or the sound had nothing to read")] } else { got }
}

/// A played key, left channel, or nothing if a knob is missing or it is silent.
fn key(st: &Stage, knobs: Knobs, key: u8, vel: f32, secs: f32) -> Option<Vec<f32>> {
    let s = Setting::plain(st.def(), knobs)?;
    let n = (secs * SR) as usize;
    let x = st.with(&s, |rig| {
        let z = vec![0.0; n];
        st.count(n);
        rig.run(&z, &z, None, &[on(0, key, vel)])
    });
    (ct_test::rms(&x.0) > 1e-5).then_some(x.0)
}
fn through(st: &Stage, knobs: Knobs, x: &[f32]) -> Option<Vec<f32>> {
    let s = Setting::plain(st.def(), knobs)?;
    st.count(x.len());
    let y = st.with(&s, |rig| rig.run(x, x, None, &[]));
    (ct_test::rms(&y.0) > 1e-7).then_some(y.0)
}
fn hz(k: u8) -> f32 {
    440.0 * ((k as f32 - 69.0) / 12.0).exp2()
}
fn part(x: &[f32], from: f32, to: f32) -> &[f32] {
    let i = |t: f32| ((t * SR) as usize).min(x.len());
    let (a, b) = (i(from), i(to));
    &x[a..a + ((b - a) & !1)]
}

/// Strongest line between two frequencies that is no whole multiple of `f0`, and its level in dB
/// against the strongest line of all. A pickup bends every note into whole multiples, which are
/// not partials of the body. It also mixes a partial at `other` times the note with those
/// multiples; such lines count only if nothing else lies within 20 dB.
pub fn odd_partial(x: &[f32], f0: f32, lo: f32, hi: f32, other: Option<f32>, sr: f32) -> Option<(f32, f32)> {
    let s = spectrum(x);
    let w = sr / x.len() as f32;
    let clear = (0.02 * f0).max(9.0 * w);
    let at = |i: usize| i as f32 * w;
    let mixed = |i: usize| {
        other.is_some_and(|o| {
            let (a, b) = (at(i) / f0 - o, at(i) / f0 + o);
            (a - a.round()).abs().min((b - b.round()).abs()) * f0 < clear
        })
    };
    let lines: Vec<usize> = ((lo / w) as usize..=((hi / w) as usize).min(s.len() - 2))
        .filter(|&i| (at(i) - (at(i) / f0).round() * f0).abs() > clear && s[i] >= s[i - 1] && s[i] > s[i + 1])
        .collect();
    let loudest = |list: &mut dyn Iterator<Item = usize>| list.max_by(|a, b| s[*a].total_cmp(&s[*b]));
    let any = loudest(&mut lines.iter().copied())?;
    let best = loudest(&mut lines.iter().copied().filter(|i| !mixed(*i))).filter(|i| s[*i] > 0.1 * s[any]).unwrap_or(any);
    let top = s.iter().copied().fold(0.0, f64::max);
    let level = power_db((s[best] / top).powi(2));
    // Noise between lines is no partial: it must stand out by 12 dB, and real overtones were found
    // down to 56 dB under the note.
    if level < -75.0 {
        return None;
    }
    let foot = median(&s[best.saturating_sub(60)..(best + 60).min(s.len())].iter().map(|v| *v as f32).collect::<Vec<_>>());
    if (s[best] as f32) < 4.0 * foot {
        return None;
    }
    // No further than four bins, or a stronger neighbour would be read instead.
    Some((partial_hz(x, at(best), 12.0 * (1.0 + 4.0 * w / at(best)).log2(), sr), level))
}

/// Pitch and stiffness that fit partials at `n f0 √(1 + B n²)` best, with the largest error left in
/// cents. Partials that cannot be found are left out.
pub fn stiffness(x: &[f32], f0: f32, count: usize, sr: f32) -> Option<(f32, f32, f32, usize)> {
    let s = spectrum(x);
    let top = s.iter().copied().fold(0.0, f64::max);
    let w = sr / x.len() as f32;
    let mut seen: Vec<(f64, f64)> = vec![];
    let mut b = 0.0f64;
    let mut base = f0 as f64;
    for n in 1..=count {
        let k = n as f64;
        let guess = (k * base * (1.0 + b * k * k).sqrt()) as f32;
        if guess > 0.45 * sr {
            break;
        }
        let i = (guess / w) as usize;
        let near = ((i as f32 * 0.99) as usize).max(1)..((i as f32 * 1.012) as usize + 2).min(s.len());
        if s[near].iter().copied().fold(0.0, f64::max) < top * 1e-3 {
            continue;
        }
        let f = partial_hz(x, guess, 0.35, sr) as f64;
        if !f.is_finite() || (f / guess as f64).log2().abs() > 0.03 {
            continue;
        }
        seen.push((k, f));
        if seen.len() >= 2 {
            // (f / n)² = f0² + f0² B n²: a straight line in n².
            let m = seen.len() as f64;
            let (mx, my) = seen.iter().fold((0.0, 0.0), |a, (n, f)| (a.0 + n * n / m, a.1 + (f / n).powi(2) / m));
            let (sxy, sxx) = seen.iter().fold((0.0, 0.0), |a, (n, f)| (a.0 + (n * n - mx) * ((f / n).powi(2) - my), a.1 + (n * n - mx).powi(2)));
            let slope = sxy / sxx;
            let f2 = my - slope * mx;
            if f2 > 0.0 {
                (base, b) = (f2.sqrt(), slope / f2);
            }
        }
    }
    if seen.len() < 4 {
        return None;
    }
    let left = seen.iter().map(|(n, f)| (1200.0 * (f / (n * base * (1.0 + b * n * n).max(0.0).sqrt())).log2()).abs()).fold(0.0, f64::max);
    Some((base as f32, b as f32, left as f32, seen.len()))
}

/// Times of the peaks of a level curve that pulses, one per turn, for speeds up to 12 Hz.
pub fn turns(x: &[f32], sr: f32) -> Vec<f32> {
    // Level every millisecond, smoothed over 25 ms.
    let q = (sr / 1000.0) as usize;
    let p: Vec<f32> = x.chunks_exact(q).map(|c| c.iter().map(|v| v * v).sum::<f32>() / q as f32).collect();
    let half = 12usize;
    let y: Vec<f32> = (0..p.len())
        .map(|i| {
            let w = &p[i.saturating_sub(half)..(i + half + 1).min(p.len())];
            w.iter().sum::<f32>() / w.len() as f32
        })
        .collect();
    // A peak is the highest within half of the shortest turn to either side.
    let reach = 60usize;
    (reach..y.len().saturating_sub(reach))
        .filter(|&i| {
            let w = &y[i - reach..=i + reach];
            y[i] > 0.0 && w.iter().enumerate().all(|(k, v)| if k < reach { *v < y[i] } else { *v <= y[i] })
        })
        .map(|i| i as f32 * 0.001)
        .collect()
}

/// Gain of a throat against frequency in dB, from a slide whose pitch at time `t` is `f0(t)`.
///
/// Every harmonic draws its own piece of the curve while the slide carries it along. What they do
/// not share is one strength per harmonic (the source) and one level per moment (a singer who holds
/// back where a harmonic meets a resonance). All three are found together by least squares.
/// `throat` says by how much the whole curve lies lower at a given pitch.
pub fn throat_curve(x: &[f32], sr: f32, f0: &dyn Fn(f32) -> f32, throat: &dyn Fn(f32) -> f32) -> Vec<(f32, f32)> {
    const N: usize = 4096;
    const STEP: f32 = 0.007;
    const LOW: f32 = 100.0;
    let bins = ((3200.0f32 / LOW).ln() / STEP) as usize;
    // Moment, harmonic, bin, level.
    let mut seen: Vec<(usize, usize, usize, f64)> = vec![];
    let mut moments = 0;
    for a in (0..(x.len() + 1).saturating_sub(N)).step_by((sr * 0.01) as usize) {
        let note = f0((a + N / 2) as f32 / sr);
        for h in 1..=60usize {
            let k = ((h as f32 * note * throat(note) / LOW).ln() / STEP).round();
            if k >= 0.0 && (k as usize) < bins {
                seen.push((moments, h, k as usize, power_db(tone(&x[a..a + N], h as f32 * note, sr).norm_sqr()) as f64));
            }
        }
        moments += 1;
    }
    let mut curve = vec![0.0f64; bins];
    let mut held = vec![0.0f64; moments];
    let mut source: Vec<f64> = (0..=60).map(|h| -20.0 * (h.max(1) as f64).log10()).collect();
    let fit = |what: &mut [f64], rest: &dyn Fn(usize) -> f64, at: &dyn Fn(usize) -> usize| {
        let mut sum = vec![(0.0f64, 0u32); what.len()];
        for i in 0..seen.len() {
            let s = &mut sum[at(i)];
            *s = (s.0 + seen[i].3 - rest(i), s.1 + 1);
        }
        for (w, s) in what.iter_mut().zip(sum) {
            if s.1 > 0 {
                *w = s.0 / s.1 as f64;
            }
        }
    };
    for _ in 0..150 {
        fit(&mut curve, &|i| held[seen[i].0] + source[seen[i].1], &|i| seen[i].2);
        fit(&mut held, &|i| curve[seen[i].2] + source[seen[i].1], &|i| seen[i].0);
        fit(&mut source, &|i| curve[seen[i].2] + held[seen[i].0], &|i| seen[i].1);
    }
    let known: Vec<bool> = (0..bins).map(|k| seen.iter().any(|s| s.2 == k)).collect();
    (0..bins).filter(|k| known[*k]).map(|k| (LOW * (k as f32 * STEP).exp(), curve[k] as f32)).collect()
}
/// The peak of a curve nearest to `guess`, in Hz.
pub fn resonance(curve: &[(f32, f32)], guess: f32) -> Option<f32> {
    let near = |f: f32| (f / guess).ln().abs();
    // A peak: nothing higher within 5 %, and at least 1 dB lower somewhere within 15 % on both sides.
    let top = (0..curve.len())
        .filter(|&i| {
            let (f, l) = curve[i];
            let low = |up: bool| curve.iter().filter(|c| (c.0 > f) == up && (c.0 / f).ln().abs() < 0.15).any(|c| c.1 < l - 1.0);
            near(f) < 0.25 && curve.iter().all(|c| (c.0 / f).ln().abs() > 0.05 || c.1 <= l) && low(true) && low(false)
        })
        .min_by(|a, b| near(curve[*a].0).total_cmp(&near(curve[*b].0)))?;
    // Middle of everything within 1.5 dB of the top, weighted by how far it stands out.
    let (f, l) = curve[top];
    let (mut num, mut den) = (0.0f32, 0.0f32);
    for c in curve.iter().filter(|c| (c.0 / f).ln().abs() < 0.08 && c.1 > l - 1.5) {
        num += (c.1 - l + 1.5) * c.0;
        den += c.1 - l + 1.5;
    }
    Some(num / den)
}

/// Pitch curve in cents of a steady tone at `f`, read every `hop` samples.
pub fn demodulate(y: &[f32], f: f32, hop: usize, sr: f32) -> Vec<f32> {
    // Mixed down to zero and smoothed twice over 2.5 ms; the phase then moves with the speed.
    let w = TAU * f as f64 / sr as f64;
    let mut z: Vec<(f64, f64)> = y.iter().enumerate().map(|(i, v)| { let a = w * i as f64; (*v as f64 * a.cos(), -*v as f64 * a.sin()) }).collect();
    let m = (0.0025 * sr) as usize;
    for _ in 0..2 {
        let (mut a, mut b) = (0.0, 0.0);
        let old = z.clone();
        for i in 0..z.len() {
            (a, b) = (a + old[i].0, b + old[i].1);
            if i >= m {
                (a, b) = (a - old[i - m].0, b - old[i - m].1);
            }
            z[i] = (a, b);
        }
    }
    let ph: Vec<f64> = z.iter().skip(2 * m).step_by(hop).map(|(a, b)| b.atan2(*a)).collect();
    ph.windows(2)
        .map(|p| {
            let mut d = p[1] - p[0];
            d -= (d / TAU).round() * TAU;
            (1200.0 * (1.0 + d / (hop as f64 * w)).max(1e-3).log2()) as f32
        })
        .collect()
}

fn near(v: f32, off: f32) -> Limit {
    Limit::Between(v - off, v + off)
}
fn within(v: f32, share: f32) -> Limit {
    Limit::Between(v * (1.0 - share), v * (1.0 + share))
}

// ---------------------------------------------------------------------------------------------

fn tine(st: &Stage) -> Vec<Row> {
    let dry = |kind: f32| vec![("type", kind), ("bell", 1.5), ("drive", 0.0), ("tremolo", 0.0), ("wear", 0.0), ("speaker", 0.0), ("chorus", 0.0), ("room", 0.0), ("action", 0.0)];
    let mut rows = vec![];
    let ratio = |kind: f32, keys: &[u8], lo: f32, hi: f32, third: bool| -> Vec<(u8, f32)> {
        keys.iter()
            .filter_map(|k| {
                // Softly, with the pickup far away and to one side, so that it bends little. Close up,
                // the third mode is weaker than its mix with the note, which lies one whole lower.
                let far = [dry(kind), vec![("distance", 6.0), ("offset", 3.0), ("hardness", 1.0)]].concat();
                let x = key(st, &far, *k, 0.3, 1.2)?;
                let f0 = partial_hz(part(&x, 0.05, 1.05), hz(*k), 0.5, SR);
                let early = part(&x, 0.02, 0.7);
                let second = if third { odd_partial(early, f0, 5.6 * f0, 8.6 * f0, None, SR).map(|l| l.0 / f0) } else { None };
                let (f, _) = odd_partial(early, f0, lo * f0, hi * f0, second, SR)?;
                Some((*k, f / f0))
            })
            .collect()
    };
    let list = |v: &[(u8, f32)]| v.iter().map(|(k, r)| format!("key {k} {r:.2}")).collect::<Vec<_>>().join(", ");
    let mid = |v: &[(u8, f32)]| median(&v.iter().map(|x| x.1).collect::<Vec<_>>());
    let src = "real instruments measured in report 11";
    for (id, what, kind, keys, lo, hi, want, off) in [
        ("S9a", "Tine: second mode against the note", 0.0, &[50u8, 59, 65, 71][..], 5.6, 8.6, 7.3, 0.15),
        ("S9b", "Tine: third mode against the note", 0.0, &[38, 47, 50][..], 15.5, 22.5, 20.3, 0.45),
        ("S9c", "Reed: second mode against the note", 1.0, &[56, 61, 66, 68][..], 4.05, 5.95, 4.5, 0.2),
    ] {
        let v = ratio(kind, keys, lo, hi, id == "S9b");
        if !v.is_empty() {
            rows.push(against(id, what, mid(&v), "times", near(want, off), format!("{}; {src}", list(&v))));
        }
    }
    // Ring times in the middle, soft. Real ones: 25 s D3 to G3, 14 s B4. The slope is read, not
    // waited for.
    for (id, k, want) in [("S9d", 50u8, 25.0), ("S9e", 71, 14.0)] {
        if let Some(x) = key(st, &dry(0.0), k, 0.3, 4.2) {
            let f0 = partial_hz(part(&x, 0.5, 1.5), hz(k), 0.5, SR);
            let l = |t: f32| power_db(tone(part(&x, t, t + 1.0), f0, SR).norm_sqr());
            let t60 = 60.0 * 2.5 / (l(0.6) - l(3.1)).max(0.01);
            rows.push(against(id, "Tine: ring time of the note, soft", t60, "s", within(want, 0.3), format!("Key {k}, at the default Decay; {src}, single values uncertain by 30 %")));
        }
    }
    rows
}

fn drawbar(st: &Stage) -> Vec<Row> {
    let mut knobs = vec![("rotor", 0.0), ("percussion", 0.0), ("click", 0.0), ("vibrato", 0.0), ("drive", 0.0), ("leakage", 0.0), ("cabinet", 0.0)];
    for b in ["bar_16", "bar_5_1_3", "bar_4", "bar_2_2_3", "bar_2", "bar_1_3_5", "bar_1_1_3", "bar_1"] {
        knobs.push((b, 0.0));
    }
    knobs.push(("bar_8", 8.0));
    // Cents from equal tuning, C to B, for all but the top seven wheels.
    let gears = [-0.58, -0.68, 0.20, -0.09, -0.14, -0.68, 0.03, 0.02, -0.71, 0.0, -0.29, -0.59];
    let got: Vec<(usize, f32)> = (0..12)
        .filter_map(|i| {
            let x = key(st, &knobs, 60 + i as u8, 0.8, 2.4)?;
            Some((i, cents(partial_hz(part(&x, 0.3, 2.3), hz(60 + i as u8), 0.3, SR), hz(60 + i as u8)) - gears[i]))
        })
        .collect();
    let Some(w) = got.iter().max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) else { return vec![] };
    vec![against("S7", "Tonewheels: worst key against the published gears", w.1.abs(), "cents", Limit::AtMost(0.05), format!("Keys 60 to 71 with one bar; worst {}. Tooth counts of the classic generator, partly from memory (report 22, S7); for E the list says 103 to 100", 60 + w.0))]
}

fn whirl(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    let base = |speed: f32| vec![("speed", speed), ("drive", 0.0), ("mix", 1.0), ("box", 0.0), ("tremolo", 1.0)];
    // The horn is heard at 3 kHz and the drum at 200 Hz.
    for (part_, f, slow, fast) in [("horn", 3000.0f32, 48.0f32, 400.0f32), ("drum", 200.0, 40.0, 342.0)] {
        for (speed, want, id) in [(1.0, slow, if part_ == "horn" { "S8a" } else { "S8c" }), (2.0, fast, if part_ == "horn" { "S8b" } else { "S8d" })] {
            // Eight seconds for the drum to arrive, then listen.
            let (wait, listen) = (9.0f32, if speed == 1.0 { 9.0 } else { 3.0 });
            let Some(y) = through(st, &base(speed), &sine(f, 0.1, SR, wait + listen)) else { continue };
            let q = 480;
            let curve: Vec<f32> = part(&y, wait, wait + listen).chunks_exact(q).map(|c| power_db(c.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / q as f64)).collect();
            let per_s = want / 60.0;
            if let Some((r, _)) = wobble(&curve, 0.01, 0.6 * per_s, 1.6 * per_s) {
                rows.push(against(id, &format!("Speaker: {part_} speed, {}", if speed == 1.0 { "slow" } else { "fast" }), r * 60.0, "rpm", within(want, 0.05), "Owners' measurements and the current maker's figures (report 11; report 22, S8)"));
            }
        }
        // From slow to fast.
        let Some(i) = st.def().params.iter().position(|p| p.id == "speed") else { continue };
        let Some(s) = Setting::plain(st.def(), &base(1.0)) else { continue };
        let x = sine(f, 0.1, SR, 18.0);
        let y = st.with(&s, |rig| {
            st.count(x.len());
            let n = (3.0 * SR) as usize;
            let mut y = rig.run(&x[..n], &x[..n], None, &[]).0;
            rig.shared.store_norm(i, st.def().params[i].to_norm(2.0));
            y.extend(rig.run(&x[n..], &x[n..], None, &[]).0);
            y
        });
        let t = turns(&y, SR);
        let end = t.windows(2).rev().take(20).map(|w| 1.0 / (w[1] - w[0])).collect::<Vec<_>>();
        let goal = median(&end);
        // The first turn as quick as 95 % of the last ones.
        if let Some(w) = t.windows(2).find(|w| w[0] > 3.0 && 1.0 / (w[1] - w[0]) >= 0.95 * goal) {
            let limit = if part_ == "horn" { Limit::Between(0.75, 2.5) } else { Limit::Between(3.75, 8.75) };
            rows.push(against(if part_ == "horn" { "S8e" } else { "S8f" }, &format!("Speaker: {part_} from slow to 95 % of fast"), w[1] - 3.0, "s", limit, "Reference 1 to 2 s for the horn, 5 to 7 s for the drum, with 25 % allowed (report 22, S8)"));
        }
    }
    rows
}

fn anvil(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    let base = |shape: f32| vec![("shape", shape), ("bright", 1.0), ("hardness", 0.9), ("decay", 12_000.0), ("position", 0.1), ("scrape", 0.0), ("bow", 0.0), ("string", 0.0), ("grit", 0.0), ("stretch", 0.0), ("box", 0.0), ("room", 0.0), ("width", 0.0)];
    let mut series = |id: &str, what: &str, shape: f32, want: &[f32], limit: Limit, src: &str| {
        let Some(x) = key(st, &base(shape), 48, 0.9, 1.6) else { return };
        let x = part(&x, 0.05, 1.55);
        let f0 = partial_hz(x, hz(48), 0.5, SR);
        let s = spectrum(x);
        let top = s.iter().copied().fold(0.0, f64::max);
        let w = SR / x.len() as f32;
        let (mut errors, mut silent) = (vec![], 0);
        for r in want {
            // Two half tones to either side, so that a wrong ratio is found and shown.
            let f = partial_hz(x, r * f0, 1.2, SR);
            let i = (f / w) as usize;
            if s.get(i.saturating_sub(2)..i + 3).is_some_and(|v| v.iter().copied().fold(0.0, f64::max) > top * 1e-4) {
                // A neighbour that is another entry of the list means that this one is silent.
                if want.iter().any(|o| o != r && cents(f, o * f0).abs() < cents(f, r * f0).abs()) {
                    silent += 1;
                } else {
                    errors.push((cents(f, r * f0), f / f0));
                }
            }
        }
        if errors.is_empty() {
            return;
        }
        let worst = errors.iter().map(|e| e.0.abs()).fold(0.0, f32::max);
        let list = errors.iter().map(|e| format!("{:.3}", e.1)).collect::<Vec<_>>().join(" ");
        rows.push(against(id, what, worst, "cents", limit, format!("Measured 1 {list}{}. {src}", if silent > 0 { format!("; {silent} not heard with this stroke") } else { String::new() })));
    };
    series("S1a", "Skin: worst overtone against the ideal membrane", 0.5, &[1.593, 2.136, 2.295, 2.653, 2.917], Limit::AtMost(5.0), "Zeros of the Bessel functions (report 22, S1)");
    series("S1b", "Bar: overtones against an undercut bar, 1 : 4 : 10", 0.25, &[4.0, 10.0], Limit::AtMost(17.0), "Report 12 for tuned bars, 1 % allowed. Real wooden marimbas lie elsewhere, 2.4 to 3.0 and 4.6 to 5.5");
    series("S1c", "Bell: overtones against hum 0.5, tierce 1.2, quint 1.5, nominal 2", 1.0, &[0.5, 1.2, 1.5, 2.0], Limit::AtMost(17.0), "Church bells (report 22, S1), 1 % allowed. One real bell: 0.500 1.183 1.506 2.000");
    if let Some(r) = key(st, &base(0.0), 41, 0.9, 1.6).and_then(|x| stiffness(part(&x, 0.05, 1.55), hz(41), 20, SR)) {
        rows.push(against("S2a", "String: partials against the law of a stiff string", r.2, "cents", Limit::AtMost(3.0), format!("n f0 sqrt(1 + B n2), {} partials found, B = {:.6}", r.3, r.1)));
    }
    rows
}

fn zither(st: &Stage) -> Vec<Row> {
    let dry = |place: f32| vec![("place", place), ("sympathy", 0.0), ("buzz", 0.0), ("box", 0.0), ("room", 0.0), ("course", 0.0), ("twang", 0.0), ("tone", 1.0), ("pick", 1.0), ("width", 0.0)];
    let mut rows = vec![];
    if let Some(r) = key(st, &dry(0.14), 45, 0.8, 1.6).and_then(|x| stiffness(part(&x, 0.05, 1.55), hz(45), 20, SR)) {
        rows.push(against("S2a", "String: partials against the law of a stiff string", r.2, "cents", Limit::AtMost(3.0), format!("n f0 sqrt(1 + B n2), {} partials found, B = {:.6}. A real wound string has some stiffness, a thin plucked one very little", r.3, r.1)));
    }
    // Plucked at a fifth of its length, the string has no fifth partial.
    if let Some(x) = key(st, &dry(0.2), 45, 0.8, 1.6) {
        let x = part(&x, 0.05, 1.55);
        let l = |n: usize| power_db(tone(x, n as f32 * partial_hz(x, hz(45), 0.3, SR), SR).norm_sqr());
        let v = 0.5 * (l(4) + l(6)) - l(5);
        rows.push(against("S2b", "String plucked at one fifth: fifth partial below its neighbours", v, "dB", Limit::AtLeast(20.0), "Textbook law (report 22, S2, from memory there)"));
    }
    rows
}

fn bowl(st: &Stage) -> Vec<Row> {
    let knobs = [("rub", 0.0), ("strike", 1.0), ("mallet", 0.9), ("ring", 20.0), ("beat", 0.0), ("overtones", 1.0), ("space", 0.0), ("scrape", 0.0), ("swirl", 0.0), ("water", 0.0), ("width", 0.0)];
    let Some(x) = key(st, &knobs, 48, 0.9, 2.2) else { return vec![] };
    let x = part(&x, 0.1, 2.1);
    let f0 = partial_hz(x, hz(48), 0.6, SR);
    let s = spectrum(x);
    let w = SR / x.len() as f32;
    let top = s.iter().copied().fold(0.0, f64::max);
    // The strongest lines above the note, at least a third apart.
    let mut lines: Vec<(f32, f64)> = vec![];
    for i in ((1.4 * f0 / w) as usize)..((12.0 * f0 / w) as usize).min(s.len() - 1) {
        if s[i] > top * 1e-4 && s[i] >= s[i - 1] && s[i] > s[i + 1] {
            match lines.last_mut() {
                Some(l) if i as f32 * w / l.0 < 1.2 => {
                    if s[i] > l.1 {
                        *l = (i as f32 * w, s[i]);
                    }
                }
                _ => lines.push((i as f32 * w, s[i])),
            }
        }
    }
    if lines.len() < 2 {
        return vec![];
    }
    // Rim bending modes go with n², n = 2 for the note: the exponent of the measured series.
    let pts: Vec<(f32, f32)> = std::iter::once((2.0f32.ln(), 0.0)).chain(lines.iter().take(4).enumerate().map(|(k, l)| ((k as f32 + 3.0).ln(), (l.0 / f0).ln()))).collect();
    let n = pts.len() as f32;
    let (mx, my) = (pts.iter().map(|p| p.0).sum::<f32>() / n, pts.iter().map(|p| p.1).sum::<f32>() / n);
    let e = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum::<f32>() / pts.iter().map(|p| (p.0 - mx).powi(2)).sum::<f32>();
    let list = lines.iter().take(4).map(|l| format!("{:.2}", l.0 / f0)).collect::<Vec<_>>().join(" : ");
    vec![against("S1d", "Bowl: frequencies grow with the number of waves round the rim to the power", e, "", Limit::Between(1.6, 2.2), format!("Default bowl, measured 1 : {list}. About 2 for thin bowls (arXiv 1106.6348, report 12); our own range around it"))]
}

fn vowel(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    let i = |id: &str| st.def().params.iter().position(|p| p.id == id);
    let (Some(_), Some(_)) = (i("tongue"), i("mouth")) else { return rows };
    let knobs = |tongue: f32, mouth: f32| vec![("tongue", tongue), ("mouth", mouth), ("tension", 0.6), ("breath", 0.0), ("size", 17.5), ("vibrato", 0.0), ("dynamics", 0.0), ("singers", 1.0), ("room", 0.0), ("ring", 0.4), ("nose", 0.0), ("consonant", 0.0), ("looseness", 0.0), ("spread", 0.0)];
    // Table the plugin chose, from the averages of 1952 as it knew them; next to it the averages
    // worked out again from the data itself.
    for (id, name, tongue, mouth, own, data) in [
        ("S3a", "ee", 1.0, 0.0, [270.0, 2280.0], [267.0, 2294.0]),
        ("S3b", "ah", 0.0, 1.0, [720.0, 1080.0], [718.0, 1091.0]),
        ("S3c", "oo", 0.0, 0.0, [310.0, 780.0], [307.0, 876.0]),
    ] {
        let Some(s) = Setting::plain(st.def(), &knobs(tongue, mouth)) else { continue };
        let y = st.with(&s, |rig| {
            let n = (6.4 * SR) as usize;
            st.count(n);
            let mut ev = vec![on(0, 36, 0.7)];
            ev.extend((0..600u32).map(|k| Timed { at: 19_200 + k * 480, note: Note::Bend { semis: k as f32 * 0.02, ch: 0, key: Some(36) } }));
            let z = vec![0.0; n];
            rig.run(&z, &z, None, &ev).0
        });
        // The slide starts after 0.4 s and climbs two half tones a second.
        let f0 = |t: f32| hz(36) * ((2.0 * t).clamp(0.0, 12.0) / 12.0).exp2();
        let y = part(&y, 0.4, 6.4);
        // The table is for a throat of 17.5 cm and a Ring of 40 %. The plugin gives low keys a longer one, by 15 % of
        // an octave for each octave under middle C, and says so; that is taken off here.
        let throat = |f: f32| (0.15 * (hz(60) / f).log2()).exp2();
        let curve = throat_curve(y, SR, &f0, &throat);
        let (Some(a), Some(b)) = (resonance(&curve, own[0]), resonance(&curve, own[1])) else { continue };
        // In units of the limits: 3 % for the first resonance, 2 % for the second.
        let miss = (100.0 * (a / own[0] - 1.0).abs() / 3.0).max(100.0 * (b / own[1] - 1.0).abs() / 2.0);
        rows.push(against(id, &format!("Voice, \"{name}\": worse of two resonances against the plugin's own table"), miss, "limits", Limit::AtMost(1.0), format!("Measured {a:.0} and {b:.0} Hz for a throat of 17.5 cm, table {:.0} and {:.0}. 1 = 3 % off in the first or 2 % in the second. Means of 33 men in 1952: {:.0} and {:.0}; speakers differ by 7 to 16 %", own[0], own[1], data[0], data[1])));
    }
    rows
}

/// Resting pitch and ring of a kick.
fn kick(st: &Stage, knobs: Knobs, limit: Limit, note: &str) -> Vec<Row> {
    let Some(x) = key(st, knobs, 36, 0.8, 1.0) else { return vec![] };
    let f = partial_hz(part(&x, 0.3, 0.8), 49.0, 7.0, SR);
    vec![against("S10", "Kick: resting pitch", f, "Hz", limit, note)]
}
fn thud(st: &Stage) -> Vec<Row> {
    kick(st, &[("decay", 3000.0), ("click", 0.0), ("drive", 0.0)], near(49.4, 0.5), "49.4 Hz is the classic long kick (report 10). Default Tune, Decay long")
}
fn rudiment(st: &Stage) -> Vec<Row> {
    kick(st, &[("length", 3.0), ("material", 0.0), ("drive", 0.0), ("room", 0.0), ("human", 0.0)], within(49.4, 0.1), "49.4 Hz with the 10 % by which real units differ (report 10). The plugin draws its own kick and does not claim to be that one")
}

fn reel(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    let mut share = None;
    for (id, speed, want) in [("S12a", 1.0, 0.05), ("S12b", 2.0, 0.08)] {
        let Some(y) = through(st, &[("speed", speed), ("drive", -12.0), ("hiss", -90.0), ("mix", 1.0), ("age", 0.0)], &sine(3150.0, 0.1, SR, 12.0)) else { continue };
        let c = demodulate(&y[24_000..], 3150.0, 48, SR);
        let m = c.iter().sum::<f32>() / c.len() as f32;
        let flat: Vec<f32> = c.iter().map(|v| v - m).collect();
        let rms = (flat.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / flat.len() as f64).sqrt() as f32;
        // Cents to per cent.
        let pc = 100.0 * ((rms / 1200.0).exp2() - 1.0);
        rows.push(against(id, &format!("Tape: speed error at {} ips as it opens", if speed == 1.0 { "15" } else { "7.5" }), pc, "% rms", Limit::AtLeast(want), "Studio machines stay below this, unweighted (report 22, S12). The default should lie at or above it, since the wobble is what is wanted"));
        if speed == 1.0 {
            let s = spectrum(&flat[..flat.len() & !1]);
            let w = 1000.0 / flat.len() as f32;
            let p: Vec<f64> = s.iter().take((60.0 / w) as usize).skip(3).map(|v| v * v).collect();
            let k = p.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| x.0);
            let line: f64 = p[k.saturating_sub(7)..(k + 8).min(p.len())].iter().sum();
            share = Some((100.0 * line / p.iter().sum::<f64>(), (k + 3) as f32 * w));
        }
    }
    if let Some((v, f)) = share {
        rows.push(against("S12c", "Tape: share of the wobble in its strongest line", v as f32, "%", Limit::AtMost(80.0), format!("At {} Hz. Real transports show several lines and noise from 1 to 50 Hz (report 22, S12); 80 % is our own limit", short(f))));
    }
    rows
}

/// Time to fall by 60 dB after a burst, over the octaves at 500, 1000 and 2000 Hz.
fn ring(st: &Stage, knobs: Knobs, expect: f32) -> Option<f32> {
    let mut x = white_noise(((expect * 1.3 + 1.0).min(12.0) * SR) as usize, 0.5, 9);
    x[480..].fill(0.0);
    let y = through(st, knobs, &x)?;
    let t: Vec<f32> = [500.0, 1000.0, 2000.0].iter().map(|f| rt60_band(&y[480..], SR, *f)).collect();
    Some(median(&t)).filter(|v| v.is_finite())
}
fn clearing(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    for (id, t) in [("S11a", 1.0f32), ("S11b", 3.0)] {
        let k = [("decay", t), ("mix", 1.0), ("motion", 0.0), ("damping", 0.0), ("duck", 0.0), ("early", 0.0), ("pre_delay", 0.0), ("bass_decay", 1.0)];
        if let Some(v) = ring(st, &k, t) {
            rows.push(against(id, &format!("Room: ring time at Decay {} s", short(t)), v, "s", within(t, 0.05), "Middle of the octaves at 500, 1000 and 2000 Hz, T30 (ISO 3382-1); 5 % from report 22, S11"));
        }
    }
    rows
}
fn places(st: &Stage) -> Vec<Row> {
    let k = |f: f32| [("decay", f), ("mix", 1.0), ("morph", 0.0), ("duck", 0.0), ("cut_off", 8000.0), ("build", 0.0)];
    let (Some(a), Some(b)) = (ring(st, &k(1.0), 4.0), ring(st, &k(2.0), 8.0)) else { return vec![] };
    vec![against("S11c", "Room: Decay 200 % against 100 %", b / a, "times", within(2.0, 0.05), format!("Place A as it opens, {} and {} s; the time by itself has no reference outside", short(a), short(b)))]
}

fn squeeze(st: &Stage) -> Vec<Row> {
    let mut rows = vec![];
    let base = |knee: f32| vec![("threshold", -20.0), ("ratio", 4.0), ("knee", knee), ("character", 0.0), ("level_match", 0.0), ("colour", 0.0), ("mix", 1.0), ("output", 0.0), ("attack", 10.0), ("release", 100.0), ("range", 40.0)];
    let level = |y: &[f32], t: f32| power_db(tone(part(y, t, t + 0.05), 1000.0, SR).norm_sqr());
    let mut worst = (0.0f32, 0.0f32);
    let mut seen = 0;
    for db in [-30.0f32, -24.0, -15.0, -10.0, -5.0, 0.0] {
        let a = 10f32.powf(db / 20.0);
        let Some(y) = through(st, &base(0.0), &sine(1000.0, a, SR, 1.0)) else { continue };
        let want = if db > -20.0 { -20.0 + (db + 20.0) / 4.0 } else { db };
        let e = level(&y, 0.9) - want;
        seen += 1;
        if e.abs() >= worst.0.abs() {
            worst = (e, db);
        }
    }
    if seen == 0 {
        return rows;
    }
    rows.push(against("S13a", "Compressor: static curve against threshold and ratio", worst.0.abs(), "dB", Limit::AtMost(0.25), format!("Six levels, 4:1, no knee; worst at {} dBFS (report 22, S13)", short(worst.1))));
    // From below to 20 dB over the threshold and back: 63 % of the change in dB.
    let n = SR as usize;
    let x: Vec<f32> = sine(1000.0, 1.0, SR, 3.0).iter().enumerate().map(|(i, v)| if (n..2 * n).contains(&i) { *v } else { v * 0.0316 }).collect();
    if let Some(mut y) = through(st, &base(0.0), &x) {
        // Gain in dB, one period at a time, both in step.
        let late = Setting::plain(st.def(), &base(0.0)).map_or(0, |s| st.with(&s, |rig| rig.engine.latency()));
        y.drain(..late);
        let g: Vec<f32> = x.chunks_exact(48).zip(y.chunks_exact(48)).map(|(a, b)| 20.0 * (ct_test::rms(b) / ct_test::rms(a).max(1e-9)).max(1e-6).log10()).collect();
        let goes = |from: usize, low: f32, high: f32| {
            let goal = low + 0.632 * (high - low);
            g[from..].iter().position(|v| (*v - goal) * (high - low).signum() >= 0.0)
        };
        let (rest, full) = (median(&g[900..990]), median(&g[1900..1990]));
        if let Some(a) = goes(1000, rest, full) {
            rows.push(against("S13b", "Compressor: 63 % of the reduction after, Attack 10 ms", a as f32 + 0.5, "ms", Limit::Between(9.0, 11.0), "Report 22, S13 asks for 5 %; 10 % here, because it is read in steps of a millisecond"));
        }
        if let Some(a) = goes(2000, full, rest) {
            rows.push(against("S13c", "Compressor: 63 % of the return after, Release 100 ms", a as f32 + 0.5, "ms", within(100.0, 0.15), "Report 22, S13"));
        }
    }
    rows
}
