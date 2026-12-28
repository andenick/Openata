//! Modulation as each instrument does it: note starts, bends, and fingers that stay apart. The
//! shared movers are measured once, in `engine.rs`.

use crate::case::{Case, is_drum, is_effect, low_key};
use crate::limits::short;
use crate::measure::{Stereo, pitch};
use crate::report::{Row, row, skip};
use crate::stage::SR;
use ct_core::{Note, Timed};
use ct_test::{db, on, rms};

pub fn run(c: &Case) -> Vec<Row> {
    if is_effect(c.stage) {
        return vec![];
    }
    let mut rows = vec![starts(c)];
    if !is_drum(c.stage) {
        rows.push(bends(c));
        rows.push(apart(c));
    }
    rows
}

/// Sample at which a sound first passes a thousandth of its peak.
fn begins(x: &Stereo) -> Option<usize> {
    let top = ct_test::peak(&x.0).max(ct_test::peak(&x.1));
    if top < 1e-4 {
        return None;
    }
    x.0.iter().zip(&x.1).position(|(a, b)| a.abs().max(b.abs()) > top * 1e-3)
}

fn starts(c: &Case) -> Row {
    let st = c.stage;
    let make = |at: usize, block: usize| {
        st.with(&c.start, |rig| {
            let z = vec![0.0; 9_600 + at];
            st.count(z.len());
            rig.block = block;
            let x = rig.run(&z, &z, None, &[on(at as u32, low_key(st), 0.8)]);
            (x.0[at..].to_vec(), x.1[at..].to_vec())
        })
    };
    let first = make(0, 256);
    let Some(t0) = begins(&first) else { return skip("M4", "Silent in the first fifth of a second") };
    // Free oscillators pass the threshold a part of a cycle earlier or later each time. How much,
    // is seen from notes that all lie on a multiple of 1024.
    let own: Vec<f32> = [1usize, 2, 3, 5, 8].iter().filter_map(|k| begins(&make(k * 1024, 256))).map(|t| t as f32).chain([t0 as f32]).collect();
    let (lo, hi) = own.iter().fold((f32::MAX, f32::MIN), |m, v| (m.0.min(*v), m.1.max(*v)));
    let room = 0.5 * (hi - lo);
    // A swell worked out per chunk may pass the threshold a sample earlier or later without the
    // note being late. For the last few samples the wave itself decides: where does it fit best?
    let fits = |x: &Stereo| -> Option<f32> {
        let off = |k: isize| -> f64 {
            (0..960).map(|i| {
                let i = t0 + i;
                let at = |s: &[f32]| (i as isize + k).try_into().ok().and_then(|j: usize| s.get(j)).copied().unwrap_or(0.0);
                ((first.0.get(i).copied().unwrap_or(0.0) - at(&x.0)) as f64).powi(2) + ((first.1.get(i).copied().unwrap_or(0.0) - at(&x.1)) as f64).powi(2)
            }).sum()
        };
        let all: f64 = (t0..t0 + 960).map(|i| [&first.0, &first.1].iter().map(|s| (s.get(i).copied().unwrap_or(0.0) as f64).powi(2)).sum::<f64>()).sum();
        let (e, k) = (-4..=4).map(|k| (off(k), k)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        (e < 0.1 * all).then_some(k.unsigned_abs() as f32)
    };
    let mut worst = (0.0f32, 0usize, 0usize);
    let mut same = true;
    for (at, block) in [(1usize, 64usize), (17, 256), (31, 128), (333, 512), (1000, 1024), (4097, 441)] {
        let x = make(at, block);
        same &= x.0 == first.0;
        let e = begins(&x).map_or(f32::MAX, |t| (lo - room - t as f32).max(t as f32 - hi - room).max(0.0));
        let e = if e > 0.0 && e < 4.0 { fits(&x).unwrap_or(e) } else { e };
        if e > worst.0 {
            worst = (e, at, block);
        }
    }
    row(
        "M4",
        worst.0,
        if same {
            "Six places in blocks of 64 to 1024: the same sound, sample by sample".into()
        } else if worst.0 > 0.0 {
            format!("Note at sample {}, blocks of {}; the sound's own spread of {} samples is allowed for", worst.1, worst.2, short(hi - lo))
        } else {
            format!("Six places in blocks of 64 to 1024. The wave starts elsewhere each time, so this holds only to {} samples", short(hi - lo + room))
        },
    )
}

/// The most even preset would be better, but vibrato and drift are part of most sounds: the middle
/// of a second is taken, and the same sound without a bend is the reference.
fn bends(c: &Case) -> Row {
    let st = c.stage;
    let listen = |(semis, lead): (f32, u32)| {
        let x = st.with(&c.still, |rig| {
            let z = vec![0.0; (1.3 * SR) as usize + lead as usize];
            st.count(z.len());
            let mut ev = vec![on(lead, 57, 0.8)];
            if semis != 0.0 {
                ev.push(Timed { at: lead + 480, note: Note::Bend { semis, ch: 0, key: Some(57) } });
            }
            rig.run(&z, &z, None, &ev)
        });
        let t = lead as f32 / SR;
        pitch(&crate::measure::cut(&x, SR, 0.25 + t, 1.25 + t), SR)
    };
    // No whole octaves: a reader of pitch may land an octave off, which must not look like a bend
    // that stops half way.
    let all = [0.0, 7.0, -7.0, 19.0, -19.0];
    // The second half is the first again, a little later: how steady is the pitch by itself?
    let jobs: Vec<(f32, u32)> = all.iter().map(|s| (*s, 0)).chain(all.iter().map(|s| (*s, 3_509))).collect();
    let got = st.each(&jobs, |j| listen(*j));
    let Some(base) = got[0] else { return skip("M6", "Without a clear pitch") };
    let own = got.iter().zip(&got[all.len()..]).filter_map(|(a, b)| Some(1200.0 * ((*a)? / (*b)?).log2().abs())).fold(0.0, f32::max);
    if own > 2.0 {
        return skip("M6", format!("The pitch of the same note differs by {} cents from one time to the next", short(own)));
    }
    let errors: Vec<(f32, f32)> = all.iter().zip(&got).skip(1).filter_map(|(s, g)| {
        let e = 1200.0 * ((*g)? / base).log2() - 100.0 * s;
        Some((e - 1200.0 * (e / 1200.0).round(), *s))
    }).collect();
    match errors.iter().max_by(|a, b| a.0.abs().total_cmp(&b.0.abs())) {
        None => skip("M6", "No clear pitch once bent"),
        Some((e, s)) => row("M6", e.abs(), format!("Worst at {s:+.0} half tones; {} of 4 bends had a clear pitch. Vibrato and drift turned off where there is a knob for them", errors.len())),
    }
}

/// Two notes two octaves apart, the upper one pressed to the bottom. What changes at the pitch of
/// the lower one, whose partials the upper one shares only from the fourth on?
fn apart(c: &Case) -> Row {
    let st = c.stage;
    // What all voices share is turned down as far as it goes.
    let mut dry = c.start.clone();
    let mut left = vec![];
    for (i, p) in st.def().params.iter().enumerate() {
        let n = p.name.to_lowercase();
        if p.steps().is_none() && !p.is_bipolar() && ["drive", "room", "space", "chorus", "tremolo", "echo", "reverb", "speaker", "cabinet", "sympathy"].iter().any(|w| n == *w) {
            dry.knobs[i] = 0.0;
            left.push(p.name);
        }
    }
    let make = |press: f32| {
        st.with(&dry, |rig| {
            let z = vec![0.0; (1.4 * SR) as usize];
            st.count(z.len());
            let mut ev = vec![on(0, 41, 0.7), on(0, 72, 0.7)];
            if press > 0.0 {
                ev.extend((1..=10u32).map(|k| Timed { at: 9_600 + k * 480, note: Note::Pressure { v: press * k as f32 / 10.0, ch: 0, key: Some(72) } }));
            }
            rig.run(&z, &z, None, &ev)
        })
    };
    let (a, b) = (make(0.0), make(1.0));
    let from = (0.5 * SR) as usize;
    // First and second partial of the lower note.
    let f = 440.0 * ((41.0f32 - 69.0) / 12.0).exp2();
    let read = |x: &[f32]| [f, 2.0 * f].map(|f| ct_dsp::measure::tone(&x[from..], f, SR));
    let (p, q) = (read(&a.0), read(&b.0));
    let size: f64 = p.iter().map(|v| v.norm_sqr()).sum::<f64>().sqrt();
    if size < 1e-4 || rms(&a.0[from..]) < 1e-4 {
        return skip("M6n", "The lower note has no steady partials to follow");
    }
    // Sizes only: a shared chorus or room may turn the phase without anybody hearing it.
    let off: f64 = p.iter().zip(&q).map(|(a, b)| (a.norm() - b.norm()).powi(2)).sum::<f64>().sqrt();
    let v = db((off / size) as f32).max(-120.0);
    // Breath and strokes of the pressed voice reach everywhere. If places without any partial
    // change nearly as much, this cannot tell them from the lower voice.
    let beside = |x: &[f32]| [0.83, 1.27, 1.61, 2.37].map(|k| ct_dsp::measure::tone(&x[from..], k * f, SR).norm());
    let noise = beside(&a.0).iter().zip(beside(&b.0)).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt();
    if v > -80.0 && off < 4.0 * noise {
        return skip("M6n", format!("Reads {v:.0} dB, but noise of the pressed voice changes as much where no partial lies"));
    }
    row("M6n", v, format!("Partials 1 and 2 of key 41 while key 72 is pressed, a change of {:.2} dB. {}", 20.0 * (1.0 + off / size).log10(), if left.is_empty() { "Shared effects count too".into() } else { format!("{} turned down; what else is shared counts too", left.join(", ")) }))
}
