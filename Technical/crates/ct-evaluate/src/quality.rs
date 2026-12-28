//! Quality: false tones, noise, clicks, level, offset, delay, and the same sound everywhere.

use crate::case::{Case, disturb, is_drum, is_effect, low_key};
use crate::limits::short;
use crate::measure::{Marks, Profile, Splash, Stereo, Steps, delay, lasting_false_tones, noise_dba};
use crate::report::{Row, names, row, skip};
use crate::stage::{Phrase, SR, Setting, Stage, rate_free_music};
use ct_core::{Kind, PluginDef, Range, Unit};
use ct_dsp::measure::partial_hz;
use ct_test::{db, off, on, peak, pressed, rms, sine, worst_block};

fn secs(t: f32, sr: f32) -> usize {
    (t * sr) as usize
}
fn top(s: &Stereo) -> f32 {
    peak(&s.0).max(peak(&s.1))
}

pub fn run(c: &Case) -> Vec<Row> {
    let mut out = false_tone_rows(c);
    out.extend(noise(c));
    out.extend(clicks(c));
    if !is_effect(c.stage) {
        out.extend(edges(c));
    }
    out.extend(levels(c));
    if is_effect(c.stage) {
        out.extend(latency(c));
    }
    out.extend(rates(c));
    out.extend(blocks(c));
    out.extend(safety(c));
    out
}

// ---------------------------------------------------------------------------------------------

/// Every knob that drives something into distortion at its top.
fn driven(d: &'static PluginDef, s: &Setting) -> Option<Setting> {
    let mut s = s.clone();
    let mut any = false;
    for (i, p) in d.params.iter().enumerate() {
        let n = p.name.to_lowercase();
        if ["drive", "fold", "crush", "grit", "growl"].iter().any(|w| n.contains(w)) && p.steps().is_none() {
            s.knobs[i] = 1.0;
            any = true;
        }
    }
    any.then_some(s)
}

fn false_tone_rows(c: &Case) -> Vec<Row> {
    let st = c.stage;
    if is_drum(st) {
        return vec![skip("Q1", "Drums have no steady part to look at")];
    }
    // The clean copy runs at 192 kHz, where whatever folds back lands far above hearing.
    const CLEAN: f32 = 192_000.0;
    // False tones, and whether they can be believed.
    let one = |s: &Setting, note: Option<u8>, hz: f32, limit: f32| -> (f32, bool, f32) {
        let make = |sr: f32, lead: f32| {
            st.at(s, sr, |rig| {
                let k = secs(lead, sr);
                let n = secs(0.95, sr);
                st.count(n + k);
                let mut x = match note {
                    Some(key) => {
                        let z = vec![0.0; n + k];
                        rig.run(&z, &z, None, &[on(k as u32, key, 1.0)])
                    }
                    None => {
                        let mut x = vec![0.0; k];
                        x.extend(sine(hz, 1.0, sr, 0.95));
                        rig.run(&x, &x, None, &[])
                    }
                };
                x.0.drain(..k);
                x.1.drain(..k);
                x
            })
        };
        let (a, b) = (make(SR, 0.0), make(CLEAN, 0.0));
        let from = |sr: f32| secs(0.95, sr) - (32_768.0 * sr / SR) as usize - (0.004 * sr) as usize;
        let part = |x: &Stereo, sr: f32| x.0[from(sr)..from(sr) + (32_768.0 * sr / SR) as usize].to_vec();
        let (x, y) = (part(&a, SR), part(&b, CLEAN));
        // What is left of a note that died away long ago is not worth judging.
        if rms(&x) < 1e-4 || rms(&x) < 0.003 * top(&a) {
            return (f32::NAN, true, 0.0);
        }
        // If the two disagree in loudness, the plugin makes another sound at 192 kHz, and lines
        // that differ prove nothing about false tones.
        let alike = (db(rms(&x)) - db(rms(&y))).abs() < 1.0;
        let (mut wrong, mut at) = lasting_false_tones(&[&x], SR, &[&y], CLEAN);
        if alike && wrong > limit {
            // Before it is held against the plugin: is it there at every start?
            let more = part(&make(SR, 0.0731), SR);
            let (b1, b2) = (part(&make(CLEAN, 0.0731), CLEAN), part(&make(CLEAN, 0.1919), CLEAN));
            // At 96 kHz whatever folds back lands elsewhere, but the partials of a body whose
            // motion is worked out coarsely are still there. Twice each sample gives 192.
            let half = make(CLEAN / 2.0, 0.0);
            let b3: Vec<f32> = part(&half, CLEAN / 2.0).iter().flat_map(|v| [*v, *v]).collect();
            (wrong, at) = lasting_false_tones(&[&x, &more], SR, &[&y, &b1, &b2, &b3], CLEAN);
        }
        (wrong, alike, at)
    };
    let places: Vec<(Option<u8>, f32)> = if is_effect(st) {
        [997.0, 4999.0, 9001.0].map(|f| (None, f)).to_vec()
    } else {
        [36u8, 47, 58, 69, 79, 89, 98, 108].map(|k| (Some(k), 440.0 * ((k as f32 - 69.0) / 12.0).exp2())).to_vec()
    };
    let mut rows = vec![];
    for (id, s) in [("Q1", Some(c.start.clone())), ("Q1x", driven(st.def(), &c.start))] {
        let Some(s) = s else { continue };
        let limit = if id == "Q1" { -60.0 } else { -48.0 };
        let got = st.each(&places, |(k, f)| one(&s, *k, *f, limit));
        let other = got.iter().filter(|g| !g.1).count();
        let worst = got.iter().zip(&places).filter(|(g, _)| g.0.is_finite() && g.1).max_by(|a, b| a.0.0.total_cmp(&b.0.0));
        rows.push(match worst {
            None if other > 0 => skip(id, "The plugin is louder or softer at 192 kHz, so lines that differ prove nothing"),
            None => skip(id, "Silent for a steady tone"),
            Some((g, (k, f))) => {
                let place = k.map_or(format!("a sine of {f:.0} Hz"), |k| format!("key {k} ({f:.0} Hz)"));
                let mut r = row(id, g.0, if g.2 > 0.0 { format!("Worst at {place}: a line at {:.0} Hz", g.2) } else { format!("Worst at {place}") });
                if other > 0 {
                    r.note += &format!("; {other} of {} tones left out, because they are over 1 dB louder or softer at 192 kHz and so another sound", places.len());
                }
                r
            }
        });
    }
    rows
}

// ---------------------------------------------------------------------------------------------

fn noise(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let silent = |s: &Setting| {
        st.with(s, |rig| {
            let z = vec![0.0; secs(3.0, SR)];
            st.count(z.len());
            let x = rig.run(&z, &z, None, &[]);
            noise_dba(&(x.0[secs(2.0, SR)..].to_vec(), x.1[secs(2.0, SR)..].to_vec()), SR)
        })
    };
    // What is meant to hiss, hum or rain when nobody plays can be turned off by a knob.
    let quiet = {
        let mut s = c.start.clone();
        let mut turned = vec![];
        for (i, p) in d.params.iter().enumerate() {
            let n = p.name.to_lowercase();
            if p.steps().is_none() && ["hiss", "noise", "hum", "crackle", "dust", "vinyl", "leak"].iter().any(|w| n.contains(w)) {
                s.knobs[i] = p.to_norm(p.min());
                turned.push(p.name);
            }
        }
        (s, turned)
    };
    let as_is = silent(&c.start);
    let mut rows = vec![];
    if as_is > -100.0 && !quiet.1.is_empty() {
        let v = silent(&quiet.0);
        rows.push(row("Q2", v, format!("With {} turned down; as the plugin opens it is {} dBFS A", names(&quiet.1, 4), short(as_is))));
    } else {
        rows.push(row("Q2", as_is, ""));
    }
    let (tail, rest) = st.with(&c.start, |rig| {
        let tail = rig.engine.tail().clamp(0.0, 20.0);
        let rest = if d.kind == Kind::Instrument { 10.0 } else { tail + 1.0 };
        let p = Phrase { secs: 1.0 + rest, sounding: 1.0, notes: vec![on(0, low_key(st), 0.8), off(secs(1.0, SR) as u32, low_key(st))], marks: Marks { held: (0.0, 1.0), tail: (1.0, 1.0 + rest) } };
        let x = st.play(rig, &p, 0.0);
        let n = x.0.len();
        (tail, noise_dba(&(x.0[n - 24_000..].to_vec(), x.1[n - 24_000..].to_vec()), SR))
    });
    let when = if d.kind == Kind::Instrument { "10 s after letting go".to_string() } else { format!("One second after the {} s the plugin says it rings", short(tail)) };
    let floor = if rest > -90.0 && as_is > -90.0 { "; the same as with nothing playing, see Q2" } else { "" };
    rows.push(row("Q2r", rest, when + floor));
    rows
}

// ---------------------------------------------------------------------------------------------

/// Knobs of a drawn row count once: the first two stand for the rest.
pub fn worth_testing(p: &ct_ui::Plugin) -> Vec<usize> {
    let d = &p.def;
    let stem = |s: &str| s.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
    (0..d.params.len())
        .filter(|&i| {
            let id = d.params[i].id;
            let twin = |k: usize| stem(d.params[k].id) == stem(id) && stem(id) != id;
            !(p.hero_params.iter().any(|r| r.contains(&i)) && (0..i).filter(|&k| twin(k)).count() >= 2)
        })
        .collect()
}

fn clicks(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let which = worth_testing(st.plugin);
    let settle = |at: usize, gap: usize| {
        // The knob's glide is over after 55 ms, a filter behind it a little later.
        let ms = |t: f32| secs(t * 0.001, SR);
        ((at, at + ms(60.0)), (at.saturating_sub(ms(80.0)), at.saturating_sub(ms(8.0))), (at + ms(130.0), at + gap.min(12_000) - ms(8.0)))
    };
    let got = st.each(&which, |&i| {
        let p = &d.params[i];
        let to: Vec<f32> = match p.steps() {
            Some(n) => (0..=n.min(7)).map(|k| k as f32 / n.max(1) as f32).chain([c.calm.setting.knobs[i]]).collect(),
            None => vec![0.0, 0.5, 1.0, 0.25, 0.75, c.calm.setting.knobs[i]],
        };
        let (x, at, gap) = disturb(st, &c.calm, &c.calm.setting, to.len(), |rig, k| rig.shared.store_norm(i, to[k]));
        let s = Splash::of(&x, SR);
        let mut before = c.calm.setting.knobs[i];
        let mut worst: Option<(f32, String)> = None;
        let mut hidden = -120.0f32;
        for (k, a) in at.iter().enumerate() {
            let (hit, b, e) = settle(*a, gap);
            let r = s.click(hit.0, hit.1, &[b, e]);
            if r.masked {
                hidden = hidden.max(r.db);
            } else if before != to[k] && worst.as_ref().is_none_or(|w| r.db > w.0) {
                worst = Some((r.db, format!("{} from {} to {}", p.name, p.format(p.to_plain(before)), p.format(p.to_plain(to[k])))));
            }
            before = to[k];
        }
        (worst, hidden)
    });
    let mut rows = vec![];
    for (id, steps, limit) in [("Q3", false, -60.0), ("Q3c", true, -45.0)] {
        let mut mine: Vec<_> = which.iter().zip(&got).filter(|(i, _)| d.params[**i].steps().is_some() == steps).collect();
        if mine.is_empty() {
            continue;
        }
        let hidden = mine.iter().filter(|(_, g)| g.1 > limit && g.0.as_ref().is_none_or(|w| w.0 < limit)).count();
        mine.retain(|(_, g)| g.0.is_some());
        mine.sort_by(|a, b| b.1.0.as_ref().unwrap().0.total_cmp(&a.1.0.as_ref().unwrap().0));
        let over: Vec<String> = mine.iter().filter_map(|(_, g)| g.0.as_ref()).filter(|w| w.0 > limit).map(|w| format!("{} ({:.0})", w.1, w.0)).collect();
        let mut note = if over.is_empty() { mine.first().and_then(|m| m.1.0.as_ref()).map_or(String::new(), |w| format!("Loudest: {}", w.1)) } else { format!("{} over the limit: {}", over.len(), names(&over, 4)) };
        if hidden > 0 {
            note += &format!("; {hidden} could not be judged because the sound is bright itself");
        }
        rows.push(match mine.first().and_then(|m| m.1.0.as_ref()) {
            Some(w) => row(id, w.0, note),
            None if hidden > 0 => skip(id, "The sound is too bright itself to tell a click"),
            None => row(id, -120.0, "Nothing stands out"),
        });
    }
    // The built-in steps jump without the knob's glide, so they are tested apart.
    let moving: Vec<usize> = which.iter().copied().filter(|i| d.params[*i].steps().is_none()).collect();
    let got = st.each(&moving, |&i| {
        let mut s = c.calm.setting.clone();
        s.knobs[i] = 0.5;
        s.movement = ct_core::Movement::default();
        for (k, v) in s.movement.steps.iter_mut().enumerate() {
            *v = if k % 2 == 0 { 1.0 } else { -1.0 };
        }
        s.movement.step_glide = 0.0;
        // Halves at 120 bpm: a step every 0.25 s.
        s.movement.step_length = 11;
        s.movement.connect(ct_core::Source::Steps, i, 0.35);
        let calm = crate::case::Calm { setting: s.clone(), holds: true };
        let (x, ..) = disturb(st, &calm, &s, 6, |_, _| {});
        let sp = Splash::of(&x, SR);
        let mut worst = -120.0f32;
        for k in 1..8 {
            let a = k * 12_000;
            if a + 11_000 > x.0.len() {
                break;
            }
            let r = sp.click(a.saturating_sub(48), a + 1_200, &[(a - 5_000, a - 200), (a + 5_000, a + 11_000)]);
            if !r.masked {
                worst = worst.max(r.db);
            }
        }
        worst
    });
    let mut mine: Vec<(f32, &str)> = got.iter().zip(&moving).map(|(g, i)| (*g, d.params[*i].name)).collect();
    mine.sort_by(|a, b| b.0.total_cmp(&a.0));
    if let Some(w) = mine.first() {
        let over: Vec<String> = mine.iter().filter(|m| m.0 > -45.0).map(|m| format!("{} ({:.0})", m.1, m.0)).collect();
        let note = if over.is_empty() { format!("Loudest: {}", w.1) } else { format!("{} over the limit: {}", over.len(), names(&over, 5)) };
        rows.push(row("M3", w.0, note));
    }
    rows
}

// ---------------------------------------------------------------------------------------------

fn edges(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let key = low_key(st);
    let mut rows = vec![];
    // Let go at four different moments of the wave, with the release as it is and at its shortest.
    let mut quick = c.calm.setting.clone();
    for (i, p) in d.params.iter().enumerate() {
        if p.name == "Release" {
            quick.knobs[i] = 0.0;
        }
    }
    let ms = |t: f32| secs(t * 0.001, SR);
    let release = |s: &Setting| {
        let holds = [0.4f32, 0.4017, 0.4031, 0.4049];
        let x = st.with(s, |rig| {
            let mut ev = vec![];
            for (k, h) in holds.iter().enumerate() {
                let t = secs(k as f32 * 0.9, SR) as u32;
                ev.extend([on(t, key, 0.8), off(t + secs(*h, SR) as u32, key)]);
            }
            let z = vec![0.0; secs(3.6, SR)];
            st.count(z.len());
            rig.run(&z, &z, None, &ev)
        });
        let sp = Splash::of(&x, SR);
        holds
            .iter()
            .enumerate()
            .map(|(k, h)| {
                let a = secs(k as f32 * 0.9, SR) + secs(*h, SR);
                sp.click(a, a + ms(60.0), &[(a - ms(80.0), a - ms(4.0))])
            })
            .fold((-120.0f32, -120.0f32), |m, r| if r.masked { (m.0, m.1.max(r.db)) } else { (m.0.max(r.db), m.1) })
    };
    let got = [release(&c.calm.setting), release(&quick)];
    let worst = got[0].0.max(got[1].0);
    let hidden = got[0].1.max(got[1].1);
    rows.push(if worst <= -120.0 && hidden > -60.0 {
        skip("Q4", "The sound is too bright itself to tell a click")
    } else {
        row("Q4", worst, if got[1].0 > got[0].0 { "Worst with Release at its shortest" } else { "Worst with Release as in the sound" })
    });
    // The same key again after 5, 20 and 100 ms, and a very soft note on top of more notes than
    // there are voices. Measured against the splash the first strike makes by itself.
    let again = [0.005f32, 0.02, 0.1].map(|gap| {
        let x = st.with(&c.calm.setting, |rig| {
            let a = secs(0.5, SR) as u32;
            let z = vec![0.0; secs(1.0, SR)];
            st.count(z.len());
            rig.run(&z, &z, None, &[on(0, key, 0.8), off(a, key), on(a + secs(gap, SR) as u32, key, 0.8)])
        });
        let sp = Splash::of(&x, SR);
        let a = secs(0.5 + gap, SR);
        let first = sp.top(0, ms(60.0)).max(sp.top(a - ms(4.0) - secs(gap, SR), a - ms(2.0)));
        // No two strokes of a drum are alike, and the stroke itself is a splash.
        (sp.against(sp.top(a, a + ms(60.0)), if is_drum(st) { 2.0 * first } else { first }), format!("struck again after {:.0} ms", gap * 1000.0))
    });
    let steal = {
        let soft = |crowd: bool| {
            let x = st.with(&c.calm.setting, |rig| {
                let z = vec![0.0; secs(1.6, SR)];
                st.count(z.len());
                let mut ev = vec![];
                if crowd {
                    ev.extend((0..36u32).map(|k| on(k * 960, 40 + k as u8, 0.6)));
                }
                ev.push(on(secs(1.2, SR) as u32, 38, 0.02));
                rig.run(&z, &z, None, &ev)
            });
            let sp = Splash::of(&x, SR);
            let a = secs(1.2, SR);
            (sp.top(a, a + ms(60.0)), sp.top(a - ms(100.0), a - ms(4.0)).max(sp.top(a + ms(130.0), a + ms(300.0))), sp)
        };
        let (alone, ..) = soft(false);
        let (hit, calm, sp) = soft(true);
        (sp.against(hit, calm.max(alone)), "a soft note after 36 held ones".to_string())
    };
    let all: Vec<_> = again.into_iter().chain([steal]).collect();
    let worst = all.iter().filter(|r| !r.0.masked).max_by(|a, b| a.0.db.total_cmp(&b.0.db));
    rows.push(match worst {
        Some((r, w)) => row("Q4s", r.db, format!("Worst: {w}")),
        None => {
            let floor = all.iter().map(|r| r.0.db).fold(-120.0, f32::max);
            if floor > -60.0 { skip("Q4s", format!("No click above the splash of the strike itself ({} dB)", short(floor))) } else { row("Q4s", floor, "Nothing stands out") }
        }
    });
    let p = Phrase::note(if is_drum(st) { 36 } else { 60 }, 0.8, 1.0, 1.2);
    let x = st.profile(&c.start, &p);
    rows.push(match x.attack_ms {
        Some(a) => row("Q4a", a, "From 20 to 3 dB under the loudest moment; readings under 10 ms are only an upper limit"),
        None => skip("Q4a", "Silent"),
    });
    rows
}

// ---------------------------------------------------------------------------------------------

fn levels(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let mut rows = vec![];
    if !is_effect(st) {
        let x = st.render(&c.start, &Phrase::note(if is_drum(st) { 36 } else { 60 }, 0.8, 1.0, 1.5));
        rows.push(row("Q5", db(top(&x)), "Middle C, or the kick, at velocity 0.8"));
    }
    if let Some(h) = c.presets.iter().max_by(|a, b| a.profile.peak_db.total_cmp(&b.profile.peak_db)) {
        rows.push(row("Q5p", h.profile.peak_db, format!("{}; read four times per sample", h.setting.name)));
    }
    if st.def().kind == Kind::Instrument {
        let all: Vec<&Setting> = std::iter::once(&c.start).chain(c.presets.iter().map(|h| &h.setting)).collect();
        let got = st.each(&all, |s| {
            [false, true].map(|slide| {
                st.count(secs(1.8, SR));
                st.with(s, |rig| pressed(rig, slide).peak)
            })
        });
        let worst = got.iter().zip(&all).map(|(g, s)| (g[0].max(g[1]), s)).max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((p, s)) = worst {
            let over = got.iter().filter(|g| g[0].max(g[1]) > 2.0).count();
            rows.push(row("Q5h", db(p), if over > 1 { format!("{}, and {} more over the limit", s.name, over - 1) } else { s.name.clone() }));
        }
    }
    if let Some(h) = c.presets.iter().max_by(|a, b| a.offset_db.total_cmp(&b.offset_db)) {
        let over = c.presets.iter().filter(|h| h.offset_db > -60.0).count();
        rows.push(row("Q6", h.offset_db, if over > 1 { format!("{}, and {} more over the limit", h.setting.name, over - 1) } else { h.setting.name.clone() }));
    }
    rows
}

// ---------------------------------------------------------------------------------------------

fn latency(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let mix = d.params.iter().position(|p| p.id == "mix" && p.unit == Unit::Percent);
    // Real delay and likeness of input and output, and the delay the host is told.
    let test = |s: &Setting, sr: f32| -> (f32, f32, f32) {
        st.at(s, sr, |rig| {
            let told = rig.engine.latency() as f32;
            let n = secs(0.5, sr);
            st.count(secs(0.5, SR));
            let mut x = ct_dsp::measure::white_noise(n, 0.18, 5);
            x[n / 2..].fill(0.0);
            let y = rig.run(&x, &x, None, &[]).0;
            let (at, like) = delay(&x, &y, 16_000);
            (told, at, like)
        })
    };
    let dry = mix.map_or(c.start.clone(), |m| c.start.with(m, 0.0));
    let mut tries: Vec<(String, Setting, f32)> = [44_100.0, SR, 96_000.0].map(|sr| (format!("{:.1} kHz", sr / 1000.0), dry.clone(), sr)).to_vec();
    let told = |s: &Setting| st.with(s, |rig| rig.engine.latency());
    let usual = told(&dry);
    for (i, p) in d.params.iter().enumerate() {
        let n = p.steps().unwrap_or(2).min(12);
        for k in 0..=n {
            let s = dry.with(i, k as f32 / n.max(1) as f32);
            if told(&s) != usual {
                tries.push((format!("{} at {}", p.name, p.format(p.to_plain(s.knobs[i]))), s, SR));
            }
        }
    }
    let got = st.each(&tries, |(_, s, sr)| test(s, *sr));
    let clear: Vec<_> = got.iter().zip(&tries).filter(|(g, _)| g.2 > 0.5).collect();
    let mut rows = vec![];
    rows.push(match clear.iter().max_by(|a, b| (a.0.1 - a.0.0).abs().total_cmp(&(b.0.1 - b.0.0).abs())) {
        None => skip("Q7", format!("The output is too unlike the input to see a delay (likeness {:.2}); the host is told {usual} samples", got[1].2)),
        Some((g, (name, ..))) => {
            let off = (g.1.round() - g.0).abs();
            let base = format!("{} settings and rates tried, {}", clear.len(), if mix.is_some() { "at Mix 0 %" } else { "through the default setting" });
            row("Q7", off, if off > 0.0 { format!("{name}: told {:.0}, measured {:.1} samples. {base}", g.0, g.1) } else { format!("{:.0} samples told and measured at 48 kHz. {base}", got[1].0) })
        }
    });
    if let Some(m) = mix {
        let (_, wet, like) = test(&c.start.with(m, 1.0), SR);
        let (_, dry, _) = test(&dry, SR);
        rows.push(if like > 0.9 {
            row("Q7m", (wet - dry).abs(), format!("The wet sound is {:.0} % like the input", like * 100.0))
        } else {
            skip("Q7m", format!("The wet sound is meant to be different (likeness {like:.2}), so a comb cannot be told from the effect"))
        });
    }
    rows
}

// ---------------------------------------------------------------------------------------------

fn rates(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let d = st.def();
    let mut sounds = vec![c.start.clone()];
    // The first presets are the essentials; two from different ends of the list.
    for h in [c.presets.first(), c.presets.get(c.presets.len() * 2 / 3)].into_iter().flatten() {
        sounds.push(h.setting.clone());
    }
    let heavy = st.load > 0.08;
    if heavy {
        sounds.truncate(1);
    }
    // Pitch is read from the default sound without vibrato, drift and detuning: a wobble that is a
    // little further on at another rate is no wrong note. Everything else is read from the sounds.
    let whole = sounds.len();
    if !is_effect(st) {
        sounds.push(c.still.clone());
    }
    let m = Marks { held: (0.0, if is_effect(st) { 0.0 } else { 1.2 }), tail: (1.22, 1.9) };
    // Room for the delay an effect reports, which is taken off again.
    let late = if is_effect(st) { 0.2 } else { 0.0 };
    let key = if is_drum(st) { 36 } else { 57 };
    // The louder channel while the note is held, to follow one partial from rate to rate.
    let steady = |x: &Stereo, sr: f32| -> Vec<f32> {
        let y = crate::measure::cut(x, sr, 0.36, 1.2);
        let y = if rms(&y.0) >= rms(&y.1) { y.0 } else { y.1 };
        y[..y.len() & !1].to_vec()
    };
    let make = |s: &Setting, sr: f32, lead: f32| {
        st.count(secs(1.9, sr));
        st.at(s, sr, |rig| {
            let (n, k) = (secs(1.9 + lead + late, sr), secs(lead, sr));
            rig.transport.beat = -(lead as f64) * rig.transport.bpm / 60.0;
            let mut x = if is_effect(st) {
                let mut x = rate_free_music(sr, 1.2);
                for ch in [&mut x.0, &mut x.1] {
                    let mut y = vec![0.0; k];
                    y.append(ch);
                    y.resize(n, 0.0);
                    *ch = y;
                }
                let side = d.sidechain.then_some((&x.0[..], &x.1[..]));
                rig.run(&x.0, &x.1, side, &[])
            } else {
                let z = vec![0.0; n];
                rig.run(&z, &z, None, &[on(k as u32, key, 0.8), off(secs(1.2 + lead, sr) as u32, key)])
            };
            let k = k + if is_effect(st) { rig.engine.latency().min(secs(late, sr)) } else { 0 };
            for y in [&mut x.0, &mut x.1] {
                y.drain(..k);
                y.truncate(secs(1.9, sr));
            }
            (Profile::of(&x, sr, m), if is_effect(st) { vec![] } else { steady(&x, sr) })
        })
    };
    let jobs: Vec<(usize, f32, f32)> = (0..sounds.len()).flat_map(|i| [(i, SR, 0.0), (i, SR, 0.0731), (i, 44_100.0, 0.0), (i, 96_000.0, 0.0), (i, 192_000.0, 0.0), (i, SR, 0.1919), (i, SR, 0.3137)]).collect();
    let got = st.each(&jobs, |(i, sr, lead)| make(&sounds[*i], *sr, *lead));
    // The largest difference that goes beyond twice the sound's own spread.
    let mut worst: [(f32, String); 4] = std::array::from_fn(|_| (0.0, String::new()));
    let mut wild = [0usize; 4];
    let mut made = [0usize; 4];
    for i in 0..sounds.len() {
        let g = &got[i * 7..i * 7 + 7];
        let read = |k: usize| -> [Option<f32>; 4] {
            let (b, o) = (&g[0].0, &g[k].0);
            let sr = [SR, SR, 44_100.0, 96_000.0, 192_000.0, SR, SR][k];
            // The same partial in both, so that a bell is not read by another one each time.
            let near = |x: &[f32], sr: f32| b.pitch.map(|p| partial_hz(x, p, 0.7, sr)).filter(|f| f.is_finite());
            // What an effect leaves behind counts if it is no more than 40 dB down.
            let last = |p: &Profile| {
                let top = |v: &[f32]| v.iter().copied().fold(-120.0, f32::max);
                let tail = &p.level[((1.22 / crate::measure::LEVEL_HOP) as usize).min(p.level.len())..];
                if !is_effect(st) { p.decay_s } else if top(tail) > top(&p.level) - 40.0 { p.release_s } else { None }
            };
            [
                (!b.is_silent()).then_some((o.lufs - b.lufs).abs()),
                b.bright.zip(o.bright).map(|(a, b)| (a - b).abs()),
                near(&g[0].1, SR).zip(near(&g[k].1, sr)).map(|(a, b)| 1200.0 * (b / a).log2().abs()),
                // Slow decays cannot be read to 5 % from a second of sound.
                last(b).zip(last(o)).filter(|(a, _)| *a < 6.0).map(|(a, b)| 100.0 * (b / a - 1.0).abs()),
            ]
        };
        // Three more starts, because one alone can agree by luck.
        let more = [read(1), read(5), read(6)];
        let own: [Option<f32>; 4] = std::array::from_fn(|j| more.iter().filter_map(|m| m[j]).reduce(f32::max));
        for (k, sr) in [(2, "44.1"), (3, "96"), (4, "192")] {
            for (j, v) in read(k).into_iter().enumerate() {
                let (Some(v), limit) = (v, [0.3, 0.06, 1.0, 5.0][j]) else { continue };
                if (j == 2) != (i >= whole) {
                    continue;
                }
                made[j] += 1;
                let own = own[j].unwrap_or(0.0);
                if 2.0 * own > limit && v <= 2.0 * own || own > 5.0 * limit {
                    wild[j] += 1;
                } else if v > worst[j].0 {
                    worst[j] = (v, format!("{} at {sr} kHz", sounds[i].name));
                }
            }
        }
    }
    ["Q8l", "Q8b", "Q8p", "Q8d"]
        .iter()
        .enumerate()
        .filter(|(j, _)| !(*j == 2 && got[0].0.pitch.is_none()))
        .map(|(j, id)| {
            let mut note = worst[j].1.clone();
            if wild[j] > 0 {
                note += &format!("{}{} of {n} comparisons left out: the sound differs as much from itself", if note.is_empty() { "" } else { "; " }, wild[j], n = made[j]);
            }
            if made[j] == 0 {
                skip(id, if *id == "Q8d" { "No tail or decay under 6 s to compare" } else { "Silent" })
            } else if wild[j] == made[j] { skip(id, note) } else { row(id, worst[j].0, note) }
        })
        .collect::<Vec<_>>()
        .into_iter()
        .chain(is_effect(st).then(|| tuned(c)))
        .collect()
}
/// An effect must not change the pitch of a tone with the sample rate.
fn tuned(c: &Case) -> Row {
    let st = c.stage;
    let read = |sr: f32| -> Option<f32> {
        let x = ct_test::sine(997.0, 0.25, sr, 1.5);
        st.count(x.len());
        let y = st.at(&c.still, sr, |rig| rig.run(&x, &x, d_side(st, &x), &[]));
        let y = crate::measure::cut(&y, sr, 0.5, 1.5);
        let y = if rms(&y.0) >= rms(&y.1) { y.0 } else { y.1 };
        let y = &y[..y.len() & !1];
        let f = partial_hz(y, 997.0, 0.7, sr);
        (f.is_finite() && db(ct_dsp::measure::tone(y, f, sr).norm() as f32) > -50.0).then_some(f)
    };
    let got = st.each(&[SR, 44_100.0, 96_000.0, 192_000.0], |sr| read(*sr));
    let Some(base) = got[0] else { return skip("Q8p", "No clear tone near a sine of 997 Hz") };
    let worst = got[1..].iter().zip(["44.1", "96", "192"]).filter_map(|(f, sr)| Some((1200.0 * ((*f)? / base).log2().abs(), sr))).max_by(|a, b| a.0.total_cmp(&b.0));
    worst.map_or(skip("Q8p", "No clear tone at another rate"), |(v, sr)| row("Q8p", v, format!("A sine of 997 Hz at {sr} kHz")))
}
fn d_side<'a>(st: &Stage, x: &'a [f32]) -> Option<(&'a [f32], &'a [f32])> {
    st.def().sidechain.then_some((x, x))
}

fn blocks(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let p = {
        let mut p = Phrase::short(st.def());
        // Notes on multiples of 512, so that blocks up to that size cut the sound alike.
        for t in &mut p.notes {
            t.at = t.at / 512 * 512;
        }
        // The second note came forward too, and must not end up in the reading of the first.
        p.marks.held.1 = (p.marks.held.1 - 512.0 / SR).max(p.marks.held.0);
        p
    };
    let make = |size: usize| {
        st.with(&c.start, |rig| {
            rig.block = size;
            st.play(rig, &p, 0.0)
        })
    };
    let sizes = [256usize, 32, 64, 512, 100, 441, 1];
    let got = st.each(&sizes, |s| make(*s));
    let gap = |a: &Stereo, b: &Stereo| {
        let one = |x: &[f32], y: &[f32]| x.iter().zip(y).fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
        db(one(&a.0, &b.0).max(one(&a.1, &b.1)).max(1e-9))
    };
    let base = Profile::of(&got[0], SR, p.marks);
    let mut rows = vec![];
    let same: Vec<(f32, usize)> = (1..4).map(|k| (gap(&got[0], &got[k]), sizes[k])).collect();
    let w = same.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    rows.push(row("Q9", w.0, if w.0 > -120.0 { format!("Largest at {} samples", w.1) } else { "Identical".into() }));
    let odd: Vec<(Steps, f32, usize)> = (4..7).map(|k| (base.steps_to(&Profile::of(&got[k], SR, p.marks)).beyond(&c.own_short), gap(&got[0], &got[k]), sizes[k])).collect();
    let w = odd.iter().max_by(|a, b| a.0.size().total_cmp(&b.0.size())).unwrap();
    rows.push(row("Q9o", w.0.size(), format!("Largest at {} samples ({}); sample by sample {} dBFS", w.2, w.0.largest(), short(w.1))));
    rows
}

fn safety(c: &Case) -> Vec<Row> {
    let st = c.stage;
    let w = worst_block(st.plugin, 64) * 100.0;
    let note = "Of the quickest of several runs; other work on the machine can still raise it";
    vec![row("Q10l", st.load * 100.0, note), row("Q10w", w, note)]
}
/// Asked last, when everything has been rendered.
pub fn faults(c: &Case) -> Row {
    row("Q10", c.stage.faults() as f32, format!("In {:.0} s of sound", c.stage.seconds_rendered()))
}

/// Whether a knob sets a time or a slow speed, which a second and a half of sound cannot show.
pub fn is_slow(p: &ct_core::ParamSpec) -> bool {
    match p.unit {
        Unit::Ms => p.max() > 700.0,
        Unit::Sec => p.max() > 0.7,
        Unit::Hz => p.max() <= 60.0,
        _ => {
            let n = p.name.to_lowercase();
            matches!(p.range, Range::Choice(_)) && ["rate", "speed", "length", "time", "lock"].iter().any(|w| n.contains(w))
                || ["decay", "release", "length", "fade", "ring", "size", "ramp"].iter().any(|w| n == *w)
        }
    }
}
