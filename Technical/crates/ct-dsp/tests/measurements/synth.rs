use crate::{RATES, show, torture};
use ct_dsp::measure::*;
use ct_dsp::physical::*;
use ct_dsp::synth::*;
use ct_dsp::util::midi_to_hz;

fn string(sr: f32, f: f32, t60: f32, bright: f32) -> KarplusString {
    let mut k = KarplusString::new(3);
    k.prepare(sr, 20.0);
    k.set_decay(t60, bright);
    k.set_freq(f);
    k.reset();
    k
}

#[test]
fn string_tuning() {
    let mut worst = 0.0f32;
    for sr in RATES {
        for note in [28.0, 40.0, 52.0, 69.0, 84.0, 96.0, 108.0] {
            for bright in [0.2, 0.9] {
                let f = midi_to_hz(note);
                let mut k = string(sr, f, 5.0, bright);
                k.pluck(1.0, 0.2, 0.8);
                let y: Vec<f32> = (0..(sr * 1.5) as usize).map(|_| k.tick(0.0)).collect();
                let c = cents(partial_hz(&y[sr as usize / 4..], f, 0.8, sr), f);
                worst = worst.max(c.abs());
                assert!(
                    c.abs() < 1.0,
                    "note {note} bright {bright} at {sr}: {c} cents"
                );
            }
        }
    }
    show("string tuning error, E1 to C8", worst as f64, "< 1 cent");
}

#[test]
fn string_decay() {
    let mut worst = 0.0f32;
    for sr in RATES {
        for (f, t60) in [(110.0, 4.0), (440.0, 2.0), (1760.0, 1.0), (1760.0, 8.0)] {
            let mut k = string(sr, f, t60, 0.5);
            k.pluck(1.0, 0.2, 0.8);
            let y: Vec<f32> = (0..(sr * 1.2) as usize).map(|_| k.tick(0.0)).collect();
            let w = (sr * 0.2) as usize;
            let (a, b) = (
                goertzel(&y[w..2 * w], f, sr),
                goertzel(&y[4 * w..5 * w], f, sr),
            );
            let got = -60.0 / (db((b / a) as f64) / 0.6) as f32;
            worst = worst.max((got / t60 - 1.0).abs() * 100.0);
        }
    }
    show("string T60 error at the fundamental", worst as f64, "< 5 %");
    assert!(worst < 5.0);
}

#[test]
fn string_bends_without_clicks() {
    let sr = 48000.0;
    let mut k = string(sr, 220.0, 8.0, 0.3);
    k.pluck(1.0, 0.3, 0.2);
    let y: Vec<f32> = (0..96000)
        .map(|i| {
            if i > 24000 {
                k.set_freq(220.0 * (((i - 24000) as f32 / 48000.0).min(1.0) * 7.0 / 12.0).exp2());
            }
            k.tick(0.0)
        })
        .collect();
    let jump = |r: std::ops::Range<usize>| {
        y[r].windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max)
    };
    assert!(
        jump(24000..96000) < 1.3 * jump(12000..24000),
        "{} {}",
        jump(24000..96000),
        jump(12000..24000)
    );
    assert!(cents(partial_hz(&y[76000..], 329.63, 0.8, sr), 329.628).abs() < 2.0);
}

#[test]
fn modes_have_exact_pitch_level_and_decay() {
    for sr in RATES {
        for (f, t60) in [(60.0, 3.0), (1000.0, 1.0), (9000.0, 0.3)] {
            let mut m = ModalBank::new();
            m.prepare(sr, 4);
            m.set_mode(0, f, t60, 0.5);
            let y: Vec<f32> = impulse((sr * 0.5) as usize)
                .iter()
                .map(|&x| m.tick(x))
                .collect();
            assert!(cents(partial_hz(&y, f, 0.5, sr), f).abs() < 0.2);
            assert!(
                (rt60(
                    &{
                        let mut y = y.clone();
                        y.extend((0..(sr * t60) as usize).map(|_| m.tick(0.0)));
                        y
                    },
                    sr
                ) / t60
                    - 1.0)
                    .abs()
                    < 0.02
            );
            assert!((peak(&y) / 0.5 - 1.0).abs() < 0.05, "{}", peak(&y));
        }
    }
    assert!(
        (ModalShape::Bar.ratio(1) - 2.756).abs() < 0.01
            && (ModalShape::Bar.ratio(2) - 5.404).abs() < 0.01
    );
    assert!((ModalShape::Membrane.ratio(1) - 1.594).abs() < 0.002);
    let mut m = ModalBank::new();
    m.prepare(48000.0, 64);
    m.set_shape(ModalShape::Bell, 440.0, 4.0, 0.5, 0.3, 64);
    let y: Vec<f32> = impulse(48000).iter().map(|&x| m.tick(x)).collect();
    assert!(is_sane(&y, 10.0));
}

#[test]
fn bow_and_reed_speak_in_tune() {
    for sr in RATES {
        for f in [110.0, 220.0, 440.0] {
            let mut b = BowedString::new();
            b.prepare(sr, 30.0);
            b.set_freq(f);
            b.set_bow(0.6, 0.7, 0.13);
            let y: Vec<f32> = (0..(sr * 2.0) as usize).map(|_| b.tick()).collect();
            let y = &y[sr as usize..];
            assert!(rms(y) > 0.02 && peak(y) < 2.0, "bow {f} {sr}: {}", rms(y));
            let c = cents(partial_hz(y, f, 1.0, sr), f);
            show(
                &format!("bowed string {f} Hz at {sr}"),
                c as f64,
                "< 15 cents",
            );
            assert!(c.abs() < 15.0);

            let mut r = ReedTube::new(1);
            r.prepare(sr, 30.0);
            r.set_freq(f);
            r.set_breath(0.7, 0.0, 0.3);
            let y: Vec<f32> = (0..(sr * 2.0) as usize).map(|_| r.tick()).collect();
            let y = &y[sr as usize..];
            assert!(rms(y) > 0.05 && peak(y) < 3.0, "reed {f} {sr}: {}", rms(y));
            let c = cents(partial_hz(y, f, 1.0, sr), f);
            show(&format!("reed {f} Hz at {sr}"), c as f64, "< 15 cents");
            assert!(c.abs() < 15.0);
        }
    }
}

#[test]
fn physical_models_survive_torture() {
    torture(
        "string",
        1500.0,
        || string(48000.0, 100.0, 60.0, 1.0),
        |k, x| k.tick(x),
    );
    torture(
        "modes",
        3000.0,
        || {
            let mut m = ModalBank::new();
            m.prepare(48000.0, 32);
            m.set_shape(ModalShape::Harmonic, 60.0, 60.0, 0.0, 0.5, 32);
            m
        },
        |m, x| m.tick(x),
    );
    let mut r = ct_dsp::util::Rng::new(1);
    let (mut b, mut t) = (BowedString::new(), ReedTube::new(1));
    for i in 0..400_000 {
        if i % 50 == 0 {
            b.set_freq(20.0 + 3000.0 * r.uniform());
            b.set_bow(r.uniform(), r.uniform(), r.uniform());
            t.set_freq(20.0 + 3000.0 * r.uniform());
            t.set_breath(r.uniform(), r.uniform(), r.uniform());
        }
        let (x, y) = (b.tick(), t.tick());
        assert!(x.abs() < 10.0 && y.abs() < 10.0, "{x} {y}");
    }
    let _ = ModalBank::new().tick(1.0);
}

#[test]
fn adsr_times_and_retrigger() {
    for sr in RATES {
        let mut e = Adsr::new();
        e.prepare(sr);
        e.set(20.0, 100.0, 0.5, 200.0);
        e.trigger();
        let mut y = Vec::new();
        while e.stage() == Stage::Attack {
            y.push(e.tick());
        }
        assert!((y.len() as f32 / sr - 0.02).abs() < 2.5 / sr);
        for _ in 0..(0.2 * sr) as usize {
            y.push(e.tick());
        }
        assert_eq!((e.stage(), e.level()), (Stage::Sustain, 0.5));
        e.release();
        for _ in 0..(0.02 * sr) as usize {
            y.push(e.tick());
        }
        e.trigger();
        for _ in 0..(0.05 * sr) as usize {
            y.push(e.tick());
        }
        // Largest step stays that of the steepest curve; a retrigger adds none.
        let step = y
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0, f32::max);
        assert!(
            step < 1.3 * (1.3f32 / 0.3).ln() / (0.02 * sr) * 1.05,
            "{step}"
        );
        e.set(20.0, 100.0, 1.0, 200.0);
        for _ in 0..sr as usize * 3 {
            e.tick();
        }
        assert!((e.level() - 1.0).abs() < 1e-3);
        e.release();
        let n = (0..)
            .take_while(|_| {
                e.tick();
                e.is_active()
            })
            .count();
        assert!((n as f32 / sr - 0.2).abs() < 0.002 && e.level() == 0.0);
    }
}

#[test]
fn smoothed_styles() {
    for sr in RATES {
        let n = (0.02 * sr).round() as usize;
        for style in [SmoothStyle::Linear, SmoothStyle::Log] {
            let mut s = Smoothed::new(style, 100.0);
            s.prepare(sr, 20.0);
            s.set(400.0);
            let y: Vec<f32> = (0..n).map(|_| s.tick()).collect();
            let mid = if style == SmoothStyle::Log {
                200.0
            } else {
                250.0
            };
            assert!((y[n / 2 - 1] - mid).abs() < 2.0);
            assert!(y[n - 1] == 400.0 && !s.is_moving());
        }
        let mut s = Smoothed::new(SmoothStyle::Exponential, 0.0);
        s.prepare(sr, 20.0);
        s.set(1.0);
        for _ in 0..sr as usize {
            s.tick();
        }
        assert!(s.value() == 1.0 && !s.is_moving());
    }
}

fn drain<const N: usize>(a: &mut VoiceAllocator<N>) -> Vec<VoiceEvent> {
    std::iter::from_fn(|| a.next_event()).collect()
}

#[test]
fn voices_poly_and_stealing() {
    let mut a = VoiceAllocator::<2>::new();
    a.prepare(48000.0);
    a.note_on(60, 0.5);
    a.note_on(64, 0.6);
    let e = drain(&mut a);
    assert_eq!(
        e[0],
        VoiceEvent::Start {
            voice: 0,
            note: 60,
            velocity: 0.5,
            kind: StartKind::Fresh
        }
    );
    assert_eq!(
        e[1],
        VoiceEvent::Start {
            voice: 1,
            note: 64,
            velocity: 0.6,
            kind: StartKind::Fresh
        }
    );
    // Third note steals the released voice, after a fade.
    a.note_off(64);
    assert_eq!(drain(&mut a), [VoiceEvent::Release { voice: 1 }]);
    a.note_on(67, 0.7);
    assert!(drain(&mut a).is_empty());
    let mut fade = Vec::new();
    let start = loop {
        a.tick();
        if let Some(e) = a.next_event() {
            break e;
        }
        fade.push(a.gain(1));
    };
    assert_eq!(
        start,
        VoiceEvent::Start {
            voice: 1,
            note: 67,
            velocity: 0.7,
            kind: StartKind::Fresh
        }
    );
    assert!(fade.len() > 130 && fade.len() < 150 && *fade.last().unwrap() < 0.02);
    assert_eq!((a.gain(1), a.pitch(1)), (1.0, 67.0));
    // Same key again: same voice, no reset.
    a.note_on(60, 0.9);
    assert!(matches!(
        drain(&mut a)[..],
        [VoiceEvent::Start {
            voice: 0,
            kind: StartKind::Retrigger,
            ..
        }]
    ));
    // A note stolen for and released before the fade ends still starts and then releases.
    a.note_on(72, 1.0);
    a.note_off(72);
    (0..200).for_each(|_| a.tick());
    assert!(matches!(
        drain(&mut a)[..],
        [
            VoiceEvent::Start { note: 72, .. },
            VoiceEvent::Release { .. }
        ]
    ));
    // Pedal.
    a.reset();
    a.note_on(50, 1.0);
    a.set_pedal(true);
    a.note_off(50);
    assert_eq!(drain(&mut a).len(), 1);
    a.tick();
    a.set_pedal(false);
    assert_eq!(drain(&mut a), [VoiceEvent::Release { voice: 0 }]);
    a.voice_finished(0);
    assert!(!a.is_active(0));
}

#[test]
fn a_dying_note_does_not_take_its_successors_voice() {
    // A plugin reports at different moments: before it reads the new start, right after, or a chunk later.
    for report in 0..3 {
        let mut a = VoiceAllocator::<1>::new();
        a.prepare(48000.0);
        a.note_on(60, 1.0);
        a.tick();
        drain(&mut a);
        a.note_on(64, 1.0);
        while a.gain(0) < 1.0 || a.pitch(0) != 64.0 {
            a.tick();
        }
        if report == 0 {
            a.voice_finished(0);
        }
        assert!(matches!(drain(&mut a)[..], [VoiceEvent::Start { voice: 0, note: 64, .. }]));
        if report == 1 {
            a.voice_finished(0);
        }
        assert!(a.is_active(0), "report {report}");
        a.note_off(64);
        assert_eq!(drain(&mut a), [VoiceEvent::Release { voice: 0 }], "report {report}");
        a.tick();
        a.voice_finished(0);
        assert!(!a.is_active(0), "a later report means the new note");
    }
}

#[test]
fn voices_mono_legato_glide() {
    let mut a = VoiceAllocator::<4>::new();
    a.prepare(48000.0);
    a.set_mode(VoiceMode::Legato);
    a.set_glide_ms(10.0);
    a.note_on(60, 1.0);
    assert_eq!(a.pitch(0), 60.0);
    a.note_on(72, 1.0);
    (0..240).for_each(|_| a.tick());
    assert!((a.pitch(0) - 66.0).abs() < 0.1);
    (0..260).for_each(|_| a.tick());
    assert_eq!(a.pitch(0), 72.0);
    a.note_off(72); // back to the held note
    a.note_off(60);
    let kinds: Vec<_> = drain(&mut a);
    assert!(matches!(
        kinds[..],
        [
            VoiceEvent::Start {
                note: 60,
                kind: StartKind::Fresh,
                ..
            },
            VoiceEvent::Start {
                note: 72,
                kind: StartKind::Legato,
                ..
            },
            VoiceEvent::Start {
                note: 60,
                kind: StartKind::Legato,
                ..
            },
            VoiceEvent::Release { voice: 0 }
        ]
    ));
    a.set_mode(VoiceMode::Mono);
    a.note_on(60, 1.0);
    a.note_on(62, 1.0);
    assert!(drain(&mut a).iter().all(|e| matches!(
        e,
        VoiceEvent::Start {
            kind: StartKind::Retrigger,
            ..
        }
    )));
}

#[test]
fn voice_allocator_fuzz() {
    // Every Start is followed by a Release once all keys and the pedal are up.
    let mut r = ct_dsp::util::Rng::new(8);
    for mode in [VoiceMode::Poly, VoiceMode::Mono, VoiceMode::Legato] {
        let mut a = VoiceAllocator::<5>::new();
        a.prepare(48000.0);
        a.set_mode(mode);
        let mut on = [false; 5];
        let mut handle = |a: &mut VoiceAllocator<5>| {
            while let Some(e) = a.next_event() {
                match e {
                    VoiceEvent::Start { voice, .. } => on[voice] = true,
                    VoiceEvent::Release { voice } => on[voice] = false,
                }
            }
            on.iter().filter(|v| **v).count()
        };
        for _ in 0..50_000 {
            let note = 40 + (r.uniform() * 24.0) as u8;
            match (r.uniform() * 8.0) as u32 {
                0..=2 => a.note_on(note, 1.0),
                3..=5 => a.note_off(note),
                6 => a.set_pedal(r.uniform() < 0.3),
                _ => a.voice_finished(0),
            }
            (0..(r.uniform() * 60.0) as usize).for_each(|_| a.tick());
            handle(&mut a);
        }
        (0..128).for_each(|n| a.note_off(n));
        a.set_pedal(false);
        (0..500).for_each(|_| a.tick());
        assert_eq!(handle(&mut a), 0, "{mode:?}: stuck notes");
    }
}
