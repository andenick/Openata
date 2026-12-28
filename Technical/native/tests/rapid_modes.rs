//! A 30 ms crossfade leaves both engines on the audio thread. A key or pedal
//! released while one engine fades out must stay released if it returns early.
use ct_core::{Engine, Note, Shared, Timed, Transport};
use std::sync::Arc;

fn run(start: usize, sample_rate: f32, release: Note) -> (f32, f32) {
    let d = &openata::plugins()
        .iter()
        .find(|p| p.def.slug == "synth")
        .unwrap()
        .def;
    let shared = Arc::new(Shared::new(d.params));
    let mut engine = Engine::new(d, shared.clone());
    engine.prepare(sample_rate);
    let mut block = |mode: usize, seconds: f32, notes: &[Note]| {
        shared.store_plain(8, mode as f32);
        let mut l = vec![0.; (sample_rate * seconds) as usize];
        let mut r = vec![0.; l.len()];
        let timed: Vec<_> = notes.iter().map(|&note| Timed { note, at: 0 }).collect();
        engine.process(
            &mut l,
            &mut r,
            None,
            &timed,
            Transport::default(),
            &mut vec![],
        );
        l.iter().chain(&r).fold(0f32, |peak, x| peak.max(x.abs()))
    };
    let hit = Note::On {
        key: 60,
        ch: 3,
        vel: 0.9,
    };
    let up = Note::Off {
        key: 60,
        ch: 3,
        vel: 0.5,
    };
    let before = block(start, 0.25, &[hit]);
    if matches!(release, Note::Cc { .. }) {
        block(
            start,
            0.01,
            &[
                Note::Cc {
                    cc: 64,
                    ch: 3,
                    v: 1.,
                },
                up,
            ],
        );
    }
    block(1 - start, 0.005, &[]);
    block(1 - start, 0.005, &[release]);
    block(start, 2., &[]);
    (before, block(start, 0.2, &[]))
}

#[test]
fn rapid_return_cannot_revive_a_released_key_or_pedal() {
    for rate in [44100., 48000., 96000.] {
        for mode in [0, 1] {
            for event in [
                Note::Off {
                    key: 60,
                    ch: 3,
                    vel: 0.5,
                },
                Note::Cc {
                    cc: 64,
                    ch: 3,
                    v: 0.,
                },
                Note::AllOff,
            ] {
                let (hit, tail) = run(mode, rate, event);
                assert!(
                    hit > 0.01 && tail < 1e-5,
                    "{rate} Hz mode {mode} {event:?} hit {hit} tail {tail}"
                );
            }
        }
    }
}
