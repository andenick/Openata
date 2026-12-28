use ct_core::{Note, Timed};
use ct_dsp::measure::{alias_floor_db, cents, goertzel, partial_hz};
use ct_test::*;
use ct_zither::PLUGIN;

#[global_allocator]
static A: CountingAlloc = CountingAlloc;
const SR: f32 = 48_000.0;

#[test]
fn standard() {
    ct_test::standard(&PLUGIN);
}

/// Not a check: a table of level and colour for every preset, for tuning by eye.
#[test]
#[ignore = "prints a survey"]
fn survey() {
    let centroid = |x: &[f32]| {
        let s = ct_dsp::measure::spectrum(&x[..8192]);
        let (a, b) = s.iter().enumerate().fold((0.0, 1e-12), |(a, b), (i, m)| (a + i as f64 * m, b + m));
        a / b * SR as f64 / 8192.0
    };
    let mut names = vec!["default"];
    names.extend(PLUGIN.def.presets.iter().map(|p| p.name));
    for name in names {
        let make = || {
            let mut r = Rig::new(&PLUGIN.def, SR);
            if name != "default" {
                r.preset(name);
            }
            r
        };
        print!(" load {name:<18}");
        for key in [36, 48, 60, 72, 84] {
            let y = make().note(key, 0.8, 1.0, 1.5).0;
            print!(" {:>4.0}/{:<4.0}", db(peak(&y)), centroid(&y));
        }
        let z = vec![0.0; 72_000];
        let chord: Vec<Timed> = [48, 55, 60, 64].iter().map(|k| on(0, *k, 0.8)).collect();
        let y = make().run(&z, &z, None, &chord).0;
        print!(" chord {:>4.0}", db(peak(&y)));
        for v in [0.2, 0.5, 1.0] {
            let y = make().note(60, v, 1.0, 1.0).0;
            print!(" v{v} {:.0}/{:.0}", db(peak(&y)), centroid(&y));
        }
        let mut ev = vec![on(0, 60, 0.8)];
        ev.extend((0..50).map(|k| Timed { at: 24_000 + k * 240, note: Note::Pressure { v: (k + 1) as f32 / 50.0, ch: 0, key: Some(60) } }));
        let y = make().run(&z, &z, None, &ev).0;
        println!(" press {:.0} to {:.0} dB c{:.0}", db(rms(&y[18_000..24_000])), db(rms(&y[60_000..])), centroid(&y[60_000..]));
    }
}
