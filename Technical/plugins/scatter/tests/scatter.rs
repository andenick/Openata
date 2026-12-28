use ct_scatter::PLUGIN;
use ct_scatter::pattern::{FX, Pattern, REPEAT, THRU};
use ct_test::*;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;
/// One bar, and one 1/16 step, at 120 bpm.
const BAR: usize = 96_000;
const STEP: usize = 6000;
const LAT: usize = 16;

/// A rig with an empty pattern except for `steps` (step number from 1, effect, amount).
fn rig(steps: &[(usize, &str, f32)], values: &[(&str, f32)]) -> Rig {
    let mut r = Rig::new(&PLUGIN.def, SR);
    for k in 1..=16 {
        let (fx, amt) = steps.iter().find(|s| s.0 == k).map_or((0, 0.5), |s| (FX.iter().position(|f| *f == s.1).unwrap(), s.2));
        r.set(&[(&format!("fx_{k}"), fx as f32), (&format!("amount_{k}"), amt)]);
    }
    r.set(&[("fade", 0.0)]).set(values);
    r
}
fn worst(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
}

/// Processor time spent by this thread, in seconds; other programs do not count.
fn cpu() -> f64 {
    let s = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    s.split(' ').next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) * 1e-9
}
#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// The states a user will see besides the two standard ones, written when CT_SHOTS is set.
#[test]
fn extra_views() {
    if std::env::var_os("CT_SHOTS").is_some() {
        let (x, _) = music(SR, 10.0, 1);
        let mut r = Rig::new(&PLUGIN.def, SR);
        let t = cpu();
        r.mono(&x);
        println!("processor time {:.1} %", (cpu() - t) * 10.0);
        for (k, p) in PLUGIN.def.presets.iter().enumerate() {
            screenshot(&PLUGIN, Some(p.name), true, &format!("scatter_x{k}.png"));
        }
    }
}

#[test]
fn untouched_at_mix_zero_and_at_chance_zero() {
    let (l, r) = music(SR, 4.0, 4);
    for v in [("mix", 0.0), ("chance", 0.0)] {
        let mut rig = Rig::new(&PLUGIN.def, SR);
        rig.set(&[v]);
        assert_eq!(rig.engine.latency(), LAT);
        let out = rig.run(&l, &r, None, &[]);
        let e = worst(&out.0[LAT..], &l).max(worst(&out.1[LAT..], &r));
        println!("{v:?}: residual {:.0} dBFS", db(e));
        assert!(db(e) < -120.0);
    }
}

#[test]
fn moving_fade_and_amount_preserves_the_slice_and_the_blend() {
    let (x, _) = music(SR, 1.0, 11);
    let steps = [(2, "Repeat", 0.5), (3, "Repeat", 0.5)];
    let base = rig(&steps, &[]).mono(&x);
    for id in ["amount_2", "amount_3", "fade"] {
        let mut r = rig(&steps, &[]);
        let index = r.shared.index_of(id).unwrap();
        let mut y = vec![];
        for part in x.chunks(16) {
            let f = (y.len() as f32 / (3 * STEP) as f32).min(1.0);
            // Both Amount values stay in the same Repeat division.
            r.shared.store_plain(index, if id == "fade" { -0.5 * f } else { 0.46 + 0.08 * f });
            y.extend(r.mono(part));
        }
        if id == "fade" {
            for pass in 0..4 {
                let a = STEP + LAT + pass * STEP / 2 + 1000;
                let gain = db(rms(&y[a..a + 128]) / rms(&base[a..a + 128]));
                let want = -15.0 * (a + 64) as f32 / (3 * STEP) as f32 * pass as f32 / 4.0;
                assert!((gain - want).abs() < 0.2, "repeat {pass}: {gain} dB, expected {want}");
            }
        } else {
            assert!(db(worst(&base, &y)) < -100.0, "{id} restarted a head");
        }
    }
}

/// Every repeat must be the same samples as the first pass, on the grid to the sample.
#[test]
fn repeats_are_sample_exact() {
    let (l, _) = music(SR, 2.0, 5);
    let y = rig(&[(5, "Repeat", 0.5), (6, "Repeat", 0.5)], &[]).mono(&l);
    let (at, slice) = (4 * STEP, STEP / 2);
    for n in 0..4 {
        // Leave out the 3 ms blend into the next pass.
        let a = at + n * slice;
        let e = worst(&y[a + LAT + 4..a + LAT + slice - 160], &l[at + 4..at + slice - 160]);
        println!("pass {n}: {:.0} dBFS from the first slice of the input", db(e));
        assert!(db(e) < -90.0);
    }
    let e = worst(&y[..at + LAT], &[vec![0.0; LAT], l[..at].to_vec()].concat()[..]);
    assert!(db(e) < -120.0, "steps before it were touched");
}

/// The promise of the plugin: the same bar gives the same result, always.
#[test]
fn repeats_with_the_bar_and_from_anywhere() {
    let (l, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = l.iter().cycle().take(7 * BAR).copied().collect();
    let play = |name: &str, block: usize| {
        let mut r = Rig::new(&PLUGIN.def, SR);
        r.preset(name).block = block;
        r.mono(&x)
    };
    let bar = |y: &[f32], n: usize| y[n * BAR + LAT..(n + 1) * BAR + LAT].to_vec();
    for p in ["End of bar fill", "Climbing roll", "Chopped pad", "Pebbles"] {
        let y = play(p, 256);
        let e = worst(&bar(&y, 2), &bar(&y, 3));
        println!("{p}: bars differ by {:.0} dBFS", db(e));
        assert!(db(e) < -80.0);
    }
    // With variation over four cycles, bar 1 returns as bar 5 and bar 2 is something else.
    let y = play("Dice", 256);
    let (again, next) = (worst(&bar(&y, 1)[STEP..], &bar(&y, 5)[STEP..]), worst(&bar(&y, 1), &bar(&y, 2)));
    println!("four bars later {:.0} dBFS, one bar later {:.0} dBFS", db(again), db(next));
    let e = worst(&y, &play("Dice", 37));
    println!("host blocks of 37 instead of 256: {:.0} dBFS", db(e));
    assert!(db(again) < -80.0 && db(next) > -20.0 && db(e) < -60.0);
}

#[test]
fn chance_and_seed_do_what_they_say() {
    let r = Rig::new(&PLUGIN.def, SR);
    let id = |s: &str| r.shared.index_of(s).unwrap();
    let count = |chance: f32| {
        let mut on = 0;
        for seed in 1..=99 {
            let p = Pattern::resolve(
                &|i| match i {
                    i if i == id("chance") => chance,
                    i if i == id("seed") => seed as f32,
                    i if i == id("join") => 0.0,
                    i if (id("fx_1")..=id("fx_16")).contains(&i) => REPEAT as f32,
                    i => r.shared.plain(i),
                },
                0,
            );
            on += p.step.iter().filter(|s| s.fired).count();
        }
        on as f32 / (99.0 * 16.0)
    };
    let got = [0.0, 0.25, 0.5, 0.75, 1.0].map(count);
    println!("fired: {got:.3?} for chances of 0, 0.25, 0.5, 0.75, 1");
    assert!(got[0] == 0.0 && got[4] == 1.0 && (got[1] - 0.25).abs() < 0.04 && (got[2] - 0.5).abs() < 0.04 && (got[3] - 0.75).abs() < 0.04);
    // 99 seeds at full Mutate should give 99 different patterns, with some steps left alone.
    let mut seen = std::collections::HashSet::new();
    let mut idle = 0;
    for seed in 1..=99 {
        let p = Pattern::resolve(&|i| if i == id("mutate") { 1.0 } else if i == id("seed") { seed as f32 } else { r.shared.plain(i) }, 0);
        idle += p.step.iter().filter(|s| s.fx == THRU).count();
        seen.insert(p.step.map(|s| s.fx));
    }
    println!("{} different patterns from 99 seeds, {:.0} % of steps untouched", seen.len(), idle as f32 / 15.84);
    assert!(seen.len() == 99);
}

#[test]
fn rolls_climb_in_tune() {
    let x = sine(1000.0, 0.5, SR, 2.0);
    let steps: Vec<_> = (9..=16).map(|k| (k, "Repeat", 0.5)).collect();
    let y = rig(&steps, &[("repeat", 0.0), ("pitch", 7.0)]).mono(&x); // 1/8 repeats, 12000 samples each
    for n in 0..3 {
        let a = 8 * STEP + n * 12_000 + 2000;
        let part = &y[a..a + 6000];
        let z: Vec<f32> = (1..part.len()).filter(|&i| part[i - 1] < 0.0 && part[i] >= 0.0).map(|i| i as f32 - part[i] / (part[i] - part[i - 1])).collect();
        let hz = (z.len() - 1) as f32 * SR / (z[z.len() - 1] - z[0]);
        let cents = 1200.0 * (hz / 1000.0).log2() - 700.0 * n as f32;
        println!("repeat {n}: {hz:.1} Hz, {cents:+.2} cents off");
        assert!(cents.abs() < 1.0);
    }
}

#[test]
fn reverse_and_jump_read_the_right_place() {
    let (l, _) = music(SR, 2.0, 8);
    let y = rig(&[(7, "Reverse", 0.5), (8, "Reverse", 0.5)], &[]).mono(&l);
    let at = 6 * STEP;
    let e = (100..2 * STEP - 200).fold(0.0f32, |m, i| m.max((y[at + LAT + i] - l[at - i]).abs()));
    println!("reverse: {:.0} dBFS from a true reversal", db(e));
    assert!(db(e) < -80.0);
    // Amount 0 reaches back exactly one step.
    let y = rig(&[(10, "Jump", 0.0)], &[]).mono(&l);
    let e = worst(&y[9 * STEP + LAT..10 * STEP + LAT - 200], &l[8 * STEP..]);
    println!("jump: {:.0} dBFS from the step before", db(e));
    assert!(db(e) < -90.0);
}

/// Cuts on a steady tone, measured as energy where the tone has none. A bare cut is about -10 dB.
#[test]
fn cuts_do_not_click() {
    let x = sine(220.0, 0.5, SR, 6.0);
    let hiss = |y: &[f32]| {
        let mut hp = [ct_dsp::filter::Svf::new(), ct_dsp::filter::Svf::new()];
        hp.iter_mut().for_each(|f| {
            f.prepare(SR);
            f.set(ct_dsp::filter::SvfMode::Highpass, 6000.0, 0.707, 0.0);
        });
        let [a, b] = &mut hp;
        db(y.iter().map(|v| b.tick(a.tick(*v))).skip(2000).fold(0.0f32, |m, v| m.max(v.abs())) / 0.5)
    };
    for fx in ["Repeat", "Reverse", "Slow", "Stop", "Jump", "Gate", "Sweep", "Mute"] {
        let y = rig(&[(3, fx, 0.5), (4, fx, 0.5), (8, fx, 0.8), (13, fx, 0.2)], &[]).mono(&x);
        println!("{fx}: {:.0} dB above 6 kHz", hiss(&y));
        assert!(hiss(&y) < -38.0);
    }
    // Turning knobs and painting steps while it plays. Left out are the ones that can ask for
    // hundreds of cuts a second, which is a buzz by intention.
    let mut rig = Rig::new(&PLUGIN.def, SR);
    let mut rng = Rng(77);
    let mut y = vec![];
    for part in x.chunks(3001) {
        let i = (rng.next_f32() * rig.shared.specs.len() as f32) as usize;
        let id = rig.shared.specs[i].id;
        if !["mix", "smooth", "low_bypass", "mutate", "length", "repeat"].contains(&id) && !id.starts_with("amount") && rng.next_f32() < 0.8 {
            let fx = rig.shared.specs[i].id.starts_with("fx_");
            rig.shared.store_plain(i, if fx { (rng.next_f32() * 7.0).floor() } else { rig.shared.specs[i].to_plain(rng.next_f32()) });
        }
        y.extend(rig.mono(part));
    }
    println!("random edits: {:.0} dB above 6 kHz", hiss(&y));
    assert!(hiss(&y) < -36.0);
}

/// Looping one bar in the host must sound like the same bars played on: this is how most people
/// will hear it.
#[test]
fn survives_a_song_loop() {
    let (l, _) = music(SR, 2.0, 4);
    let x: Vec<f32> = l.iter().cycle().take(4 * BAR).copied().collect();
    for v in ["End of bar fill", "Climbing roll", "Chopped pad"] {
        let make = || {
            let mut r = Rig::new(&PLUGIN.def, SR);
            r.preset(v);
            r
        };
        let on = make().mono(&x);
        let mut r = make();
        r.block = 240;
        let mut looped = vec![];
        for bar in x.chunks(BAR) {
            r.transport.beat = 0.0;
            looped.extend(r.mono(bar));
        }
        let e = worst(&on[BAR..], &looped[BAR..]);
        println!("{v}: looping differs from playing on by {:.0} dBFS", db(e));
        assert!(db(e) < -70.0);
    }
}
