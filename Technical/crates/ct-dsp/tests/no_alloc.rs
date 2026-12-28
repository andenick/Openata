//! Proves that `tick`, setters and `reset` never touch the allocator after `prepare`.

use ct_dsp::{
    delay::*, dynamics::*, filter::*, grain::*, guard::*, meter::*, osc::*, physical::*, pitch::*,
};
use ct_dsp::{reverb::*, shape::*, spectral::*, synth::*, util::*};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local!(static COUNT: Cell<Option<usize>> = const { Cell::new(None) });

fn note() {
    let _ = COUNT.try_with(|c| c.set(c.get().map(|n| n + 1)));
}

// SAFETY: forwards every call unchanged to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note();
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

/// Runs one second of noise through `tick` and checks the allocator stays untouched.
fn check(name: &str, mut tick: impl FnMut(f32, usize)) {
    let mut r = Rng::new(1);
    COUNT.with(|c| c.set(Some(0)));
    for i in 0..48000 {
        tick(r.bipolar(), i);
    }
    let n = COUNT.with(|c| c.replace(None)).unwrap();
    assert_eq!(n, 0, "{name} touched the allocator {n} times");
}

#[test]
fn nothing_allocates_after_prepare() {
    const SR: f32 = 48000.0;
    macro_rules! ready {
        ($e:expr $(, $arg:expr)*) => {{ let mut v = $e; v.prepare(SR $(, $arg)*); v }};
    }
    let mut o = ready!(Osc::new(Wave::Square));
    let mut ss = ready!(SuperSaw::new(1));
    let table = Wavetable::classic();
    let mut wt = ready!(WavetableOsc::new());
    let mut lfo = ready!(Lfo::new(1));
    let mut noise = Noise::new(1);
    check("osc", |x, i| {
        o.set_pulse_width(x);
        o.tick_sync((i % 7 == 0).then_some(0.3));
        ss.set(x, x, x);
        ss.tick();
        wt.set_freq(1000.0 + 900.0 * x);
        wt.tick(&table);
        lfo.set_shape(LfoShape::SmoothRandom);
        lfo.tick();
        noise.pink();
    });
    let mut svf = ready!(Svf::new());
    let mut bq = ready!(Biquad::new());
    let mut lad = ready!(Ladder::new());
    let mut dio = ready!(DiodeSvf::new());
    let mut comb = ready!(Comb::new(), 30.0);
    let mut form = ready!(FormantBank::new());
    let mut xo = ready!(Crossover::new(), &[100.0, 1000.0, 5000.0]);
    let mut tilt = ready!(TiltEq::new());
    check("filter", |x, i| {
        svf.set(SvfMode::Peak, 1000.0, 1.0, x);
        svf.tick(x);
        bq.set(BiquadCoeffs::matched_peak(SR, 1000.0, 1.0, x));
        bq.tick(x);
        lad.set(1000.0, 1.0);
        lad.tick(x);
        dio.tick(x);
        comb.set(200.0, 0.5, 0.0, 0.1);
        comb.tick(x);
        form.set(x + 1.0, 1.0, 1.0);
        form.tick(x);
        if i % 100 == 0 {
            xo.set_freqs(&[50.0, 500.0]);
            xo.reset();
        }
        xo.tick(x);
        tilt.tick(x);
    });
    let mut comp = ready!(Compressor::new(Detector::Rms));
    let mut lim = ready!(Limiter::new(), 5.0);
    let mut gate = ready!(Gate::new());
    let mut tr = ready!(TransientDetector::new());
    check("dynamics", |x, i| {
        comp.tick(x);
        lim.tick(3.0 * x, x);
        gate.tick(x);
        tr.tick(x);
        if i == 20000 {
            lim.reset();
        }
    });
    let mut os = [OversamplePhase::Linear, OversamplePhase::LowLatency]
        .map(|p| ready!(Oversampler::new(), 8, p));
    let mut adaa = Adaa1::new(Tanh);
    let mut hys = Hysteresis::new();
    let mut crush = ready!(Bitcrush::new());
    check("shape", |x, i| {
        for o in &mut os {
            o.tick(x, |v| adaa.tick(v));
        }
        if i % 1000 == 0 {
            hys.set(x, 0.5);
        }
        hys.tick(x);
        crush.tick(x);
    });
    let mut tap = ready!(MultiTap::new(), 100.0);
    let mut md = ready!(ModDelay::new(1), 100.0);
    let mut fdn = ready!(Fdn16::new(), 100.0);
    let mut diff = ready!(Diffuser::new(), &[3.0, 5.0]);
    let mut plate = ready!(Plate::new());
    let mut er = ready!(EarlyReflections::new());
    check("delay and reverb", |x, i| {
        if i % 500 == 0 {
            tap.set_taps(&[Tap {
                time_ms: 10.0,
                gain: 1.0,
                pan: x,
            }]);
            fdn.set_size(x.abs());
            fdn.set_decay(Decay::flat(1.0));
            plate.set(1.0, 10.0, 9000.0, 5000.0, 1.0);
            er.set_room(&Room::default());
        }
        tap.tick(x);
        md.set(10.0, x, 1.0, 0.5);
        md.tick(x);
        fdn.tick(x, x);
        diff.tick(x);
        plate.tick(x, x);
        er.tick(x);
    });
    let mut stft = ready!(Stft::new(), 1024, 4);
    let mut st = ready!(StereoStft::new(), 1024, 4);
    let mut pv = ready!(PhaseVocoder::<1>::new(), 2048);
    let mut fr = ready!(SpectralFreeze::new(1), 2048);
    let mut an = ready!(SpectrumAnalyzer::new(), 4096);
    check("spectral", |x, i| {
        stft.tick(x, |b| b[0].re = 0.0);
        st.tick(x, x, |l, r| l.swap_with_slice(r));
        pv.set_ratio(1.0 + 2.0 * x.abs());
        pv.tick(x);
        fr.set_frozen(i % 9000 > 4000);
        fr.tick(x);
        an.push(x);
        if i % 1000 == 0 {
            an.update(1.0);
            an.level_between(100.0, 200.0);
        }
    });
    let mut yin = ready!(Yin::new(), 60.0, 1500.0);
    let mut gs = ready!(GrainShifter::new(), 30.0);
    let mut fs = ready!(FreqShifter::new());
    let mut ge = ready!(GrainEngine::new(1), 1.0);
    let mut ks = ready!(KarplusString::new(1), 30.0);
    let mut mb = ready!(ModalBank::new(), 16);
    let mut bow = ready!(BowedString::new(), 30.0);
    let mut reed = ready!(ReedTube::new(1), 30.0);
    check("pitch, grain, physical", |x, i| {
        yin.push(x);
        gs.set_ratio(1.3 + x * 0.5);
        gs.tick(x);
        fs.tick(x);
        ge.tick(x, x);
        ks.set_freq(200.0 + 100.0 * x);
        if i % 5000 == 0 {
            ks.pluck(1.0, 0.1, 0.5);
            mb.set_shape(ModalShape::Bell, 300.0, 1.0, 0.5, 0.2, 16);
        }
        ks.tick(0.0);
        mb.tick(x);
        bow.set_bow(0.5, 0.5, 0.1);
        bow.tick();
        reed.tick();
    });
    let mut guard = ready!(Guard::new());
    let mut chunk = ChunkGuard::new();
    let mut down = Down::new(4);
    check("guards and down", |x, _| {
        guard.tick(4.0 * x, x);
        let (mut bus, mut half) = ([[x; 128]; 2], [[x; 64]; 2]);
        let (mut l, mut r) = ([0.0; 32], [0.0; 32]);
        down.run(&mut bus, &mut l, &mut r);
        down.run_two(None, &mut half, &mut l, &mut r);
        chunk.run(&mut l, &mut r, 48_000.0);
    });
    let mut env = ready!(Adsr::new());
    let mut va = ready!(VoiceAllocator::<8>::new());
    let mut lm = ready!(LoudnessMeter::new());
    let mut third = ready!(ThirdOctave::new());
    let mut tp = TruePeak::new();
    let mut lvl = ready!(LevelMeter::new());
    check("synth and meter", |x, i| {
        env.trigger();
        env.tick();
        if i % 50 == 0 {
            va.note_on(60 + (x * 20.0) as u8, 1.0);
        }
        va.tick();
        while va.next_event().is_some() {}
        lm.tick(x, x);
        third.tick(x);
        tp.tick(x);
        lvl.tick(x);
        if i % 5000 == 0 {
            lm.integrated();
            lm.range();
            third.levels_db();
        }
    });
}
