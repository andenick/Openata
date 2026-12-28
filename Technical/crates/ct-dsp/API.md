# ct-dsp cheat-sheet

Shared DSP for Common Tone plugins. Every `rust` block here is compiled and run by `cargo test`.

**Conventions.** Audio is `f32`, full scale ±1. Every processor has `new(..)`, `prepare(sample_rate, ..)`,
`reset()`, setters and `tick(..)`; below, `prepare(sr)` and `reset()` are listed only when they take more.
- `new`, `prepare` and `Wavetable` builders may allocate. Setters, `reset` and `tick` never do: call them on the audio thread.
- **Call `prepare`, then the setters**, for each sample rate. Processors are mono unless `tick` takes `(l, r)`: use one per channel.
- `_ms`, `_s`, `_hz`, `_db` name the unit. Pan is -1..1, phase is in turns (0..1). `latency()` is in host samples: report it.
- Setters do not smooth unless noted. Smooth with `synth::Smoothed`, or call `Svf`/`Ladder` setters every sample.
- Inputs must be finite. States recover from NaN, but the NaN sample itself passes through.
- `magnitude_at(hz) -> f32` (linear) exists on every linear filter: draw EQ curves with it.

**Which one?** Modulated filter: `Svf`. Static EQ: `Biquad` + `matched_*`. Distortion: `Oversampler` 4x around `Adaa1`.
Pitch shift: `GrainShifter` for monophonic and low latency, `PhaseVocoder` for chords. Reverb: `EarlyReflections` + `Diffuser` + `Fdn16`, or `Plate`.

## util
```text
db_to_lin(db) lin_to_db(lin) midi_to_hz(note) hz_to_midi(hz) semitones_to_ratio(st)      all f32 -> f32
lerp(a, b, t)  smoothstep(t)  fast_tanh(x)  fast_sin(rad)  sin_turns(turns)  voice_gain(n) = 1/sqrt(n)
fast_log2(x) fast_exp2(x) fast_power_db(power) fast_db_to_lin(db): for loops over bands or bins, they vectorise
flush(f64) flush32(f32): denormals and NaN to 0, for your own feedback states
time_coef(ms, sr) -> f64: one-pole coefficient, y += c * (x - y)
ms_encode(l, r) ms_decode(m, s) stereo_width(l, r, width 0..2) mix_equal_power(mix) -> (dry, wet)
PanLaw { Linear, EqualPower, Minus4_5, Balance }.gains(pan) -> (l, r)
Rng::new(seed: u64): next_u32() uniform() 0..1  bipolar() -1..1  range(lo, hi)  gaussian()
Noise::new(seed): white() pink() brown() tick(NoiseColor { White, Pink, Brown })
DcBlock::new(): prepare(sr) [5 Hz]  prepare_with_cutoff(sr, hz)  tick(x)
OnePoleSmoother::new(value): prepare(sr, ms)  reset(value)  tick(target)  value()
Ramp::new(value): prepare(sr, ms)  reset(value)  set_target(v)  tick()  value()  is_moving()
```
```rust
use ct_dsp::util::*;
let (l, r) = PanLaw::EqualPower.gains(-0.5); let (m, s) = ms_encode(l, r);
let mut noise = Noise::new(1); // different seed per voice
noise.prepare(48000.0); let n = noise.pink() * db_to_lin(-12.0);
let mut dc = DcBlock::new(); dc.prepare(48000.0); let y = dc.tick(m + s + n);
let mut gain = Ramp::new(0.0); gain.prepare(48000.0, 20.0); gain.set_target(1.0);
let mut lp = OnePoleSmoother::new(0.0); lp.prepare(48000.0, 5.0);
let out = y * gain.tick() + lp.tick(Rng::new(7).bipolar());
```
## osc
```text
Phasor: set_freq(hz) set_phase(turns) tick() -> phase  phase()  wrapped() -> Option<f32> (for hard sync)
Osc::new(Wave { Sine, Triangle, Saw, Square }): set_wave set_freq(hz, any rate) set_pulse_width(0.01..0.99)
    set_phase  tick()  tick_sync(Option<f32>)      aliases < -90 dB; output is Osc::LATENCY = 16 samples late
BlepBuffer: step(ago 0..1, height) corner(ago, slope_change) tick(naive) -> clean, 16 samples late
poly_blep(phase, dt) -> f32: cheap 2-point correction, only about 40 dB; subtract from a rising saw 2p - 1
SuperSaw::new(seed): set_freq(hz) set(detune 0..1, mix 0..1, spread 0..1) tick() -> (l, r)
Wavetable::classic() [sine, tri, saw, square]  from_cycles(&[Vec<f32>])  from_spectra(&[Vec<Complex<f32>>])
    normalize(peak) frames() sample(frame, phase)    ~120 kB per frame; build off the audio thread, share by Arc
WavetableOsc: set_freq(hz) set_position(0..1) set_phase tick(&table) tick_pm(&table, turns) harmonics(&table)
Lfo::new(seed): set_shape(LfoShape { Sine, Triangle, SawUp, SawDown, Square, SampleHold, SmoothRandom })
    set_rate(hz) set_division(index, bpm) set_phase_offset(turns) sync_to_beats(beats: f64, division)
    tick() -> -1..1   peek(extra_turns) -> value without advancing (second channel, visualiser)
DIVISIONS: [(name, quarter-note beats); 21], "8 bars".."1/64 T"  division_hz(i, bpm)  division_seconds(i, bpm)
```
```rust
use ct_dsp::osc::*;
let (mut master, mut osc) = (Phasor::new(), Osc::new(Wave::Saw)); master.prepare(48000.0);
osc.prepare(48000.0); master.set_freq(110.0); osc.set_freq(300.0);
master.tick(); // hard sync: tick the master, then the slave
let saw = osc.tick_sync(master.wrapped());
let mut ss = SuperSaw::new(1); ss.prepare(48000.0); ss.set(0.3, 0.7, 1.0);
let (l, r) = ss.tick(); let table = std::sync::Arc::new(Wavetable::classic());
let mut wt = WavetableOsc::new(); wt.prepare(48000.0); wt.set_freq(220.0); wt.set_position(0.4);
let w = wt.tick(&table); let mut lfo = Lfo::new(1); lfo.prepare(48000.0);
lfo.set_division(DIVISIONS.iter().position(|d| d.0 == "1/8").unwrap(), 120.0);
let (left, right) = (lfo.peek(0.0), lfo.peek(0.25)); // read both, then advance
lfo.tick(); let mut blep = BlepBuffer::new();
blep.step(0.25, 2.0); // the naive signal jumped by +2 a quarter sample ago
let clean = blep.tick(1.0);
```
## filter
```text
Svf: set(SvfMode, hz, q, gain_db) set_freq(hz) tick(x) tick_multi(x) -> SvfOut { lp, bp, hp } response_at(hz)
    SvfMode { Lowpass, Highpass, Bandpass, Notch, Allpass, Peak, LowShelf, HighShelf }   safe at audio-rate modulation
OnePole: set_freq(hz) tick_lp(x) tick_hp(x) tick_ap(x) [phaser stage] tick_both(x) -> (lp, hp) magnitude_hp_at(hz)
Comb: prepare(sr, min_hz) set(hz, feedback ±0.999, feedforward ±0.999, damping 0..1) tick(x)
BiquadCoeffs { b: [f64; 3], a: [f64; 2] }: IDENTITY, response_at(hz, sr), magnitude_at(hz, sr)
    ::lowpass|highpass|bandpass|notch|allpass(sr, hz, q)  ::peak|low_shelf|high_shelf(sr, hz, q, gain_db)
    ::matched_lowpass|matched_highpass|matched_bandpass(sr, hz, q)  ::matched_peak(sr, hz, q, gain_db): no cramping
Biquad: set(coeffs) coeffs() tick(x) tick64(x: f64)
Ladder: set(hz, resonance 0..1.2; self-oscillates from 1) set_drive_db(db) set_bass_compensation(0..1) tick(x)
    set_mode(LadderMode { Lp24, Lp18, Lp12, Lp6, Bp12, Bp24, Hp12, Hp24 })   oversample 2x when driven hard
DiodeSvf (MS-20 flavour): set(hz, resonance 0..1.2) set_drive_db(db) tick(x) set_mode(DiodeSvfMode { Lowpass, Bandpass, Highpass })
LinkwitzRiley4: set_freq(hz) tick(x) -> (low, high) magnitude_at(hz) -> (low, high)
Crossover: prepare(sr, &freqs) set_freqs(&freqs ascending) bands() tick(x) -> [f32; 8] magnitude_at(band, hz)
    n freqs give n + 1 bands (max 8); the band sum is exactly flat in magnitude (allpass phase)
TiltEq: set(pivot_hz, tilt_db: highs +, lows -) tick(x)
FormantBank: set(position 0..9 in VOWELS, shift 1 = male, sharpness 1 = natural) tick(x)
VOWELS: [Vowel { name, freq: [f32; 3], level_db: [f32; 3] }; 10]
```
```rust
use ct_dsp::filter::*;
let (sr, x) = (48000.0, 0.1);
let mut svf = Svf::new(); svf.prepare(sr); svf.set(SvfMode::Lowpass, 1000.0, 0.707, 0.0);
let y = svf.tick(x); // one tick (or tick_multi) per sample
let mut eq = Biquad::new(); eq.prepare(sr); eq.set(BiquadCoeffs::matched_peak(sr, 8000.0, 1.0, 6.0));
let (y, curve) = (eq.tick(y), eq.magnitude_at(8000.0));
let mut lad = Ladder::new(); lad.prepare(sr); lad.set(800.0, 0.7); let y = lad.tick(y);
let mut ms20 = DiodeSvf::new(); ms20.prepare(sr); ms20.set(800.0, 0.9); let y = ms20.tick(y);
let mut xo = Crossover::new(); xo.prepare(sr, &[200.0, 2000.0]);
let y: f32 = xo.tick(y)[..xo.bands()].iter().sum();
let mut lr = LinkwitzRiley4::new(); lr.prepare(sr); lr.set_freq(500.0); let (low, high) = lr.tick(y);
let mut tilt = TiltEq::new(); tilt.prepare(sr); tilt.set(700.0, 3.0);
let mut vowel = FormantBank::new(); vowel.prepare(sr); vowel.set(4.5, 1.0, 1.0);
let mut comb = Comb::new(); comb.prepare(sr, 20.0); comb.set(220.0, 0.9, 0.0, 0.2);
let mut ap = OnePole::new(); ap.prepare(sr); ap.set_freq(500.0);
let y = ap.tick_ap(comb.tick(vowel.tick(tilt.tick(low + high))));
```
## dynamics
```text
EnvelopeFollower::new(Detector { Peak, Rms }): set_times(attack_ms, release_ms) set_rms_window(ms) tick(x) value()
GainComputer::new(threshold_db, ratio, knee_db) [pub fields]: compress_db(level_db) expand_db(level_db) -> gain_db <= 0
GainSmoother: set(attack_ms, Release) tick(target_db) -> gain_db  gain_db()
    Release { Fixed { ms }, Auto { ms }, Opto }
Compressor::new(Detector): pub curve: GainComputer; set_times(attack_ms, Release) tick(sidechain) -> linear gain  gain_db()
Limiter (stereo-linked lookahead): prepare(sr, lookahead_ms) set_ceiling_db set_release_ms set_true_peak(bool)
    tick(l, r) -> (l, r)  latency()  gain_db()    set_true_peak comes before prepare; leave 0.2 dB below a hard dBTP spec
Gate: set_threshold(open_db, hysteresis_db, range_db) set_times(attack_ms, hold_ms, release_ms)
    tick(key) -> linear gain  is_open()  gain_db()
guard::Guard: prepare(sr) tick(l, r) -> (l, r)    ceiling at -0.5 dBFS without delay, for instruments; clean below -4.4 dBFS
guard::ChunkGuard: run(&mut l, &mut r, sr)    the same per chunk of 32, near -1.1 dBFS; softer on sudden blows
TransientDetector: set_sensitivity(threshold_db, floor_db) tick(x) -> Transient { attack_db, sustain_db, onset }
```
```rust
use ct_dsp::{dynamics::*, util::db_to_lin};
let (sr, l, r) = (48000.0, 0.5_f32, -0.4_f32); let mut comp = Compressor::new(Detector::Rms); comp.prepare(sr);
comp.curve = GainComputer::new(-18.0, 4.0, 6.0); comp.set_times(10.0, Release::Auto { ms: 120.0 });
let g = comp.tick(l.abs().max(r.abs())) * db_to_lin(6.0); // linked, with make-up gain
let mut lim = Limiter::new(); lim.prepare(sr, 2.0); lim.set_ceiling_db(-1.2);
let (l, r) = lim.tick(l * g, r * g);
let mut gate = Gate::new(); gate.prepare(sr); gate.set_threshold(-40.0, 6.0, 60.0); gate.set_times(1.0, 50.0, 100.0);
let gated = l * gate.tick(l); let mut tr = TransientDetector::new(); tr.prepare(sr);
let t = tr.tick(l); // transient shaper, amounts -1..1:
let shaped = l * db_to_lin(0.5 * t.attack_db - 0.3 * t.sustain_db);
let mut env = EnvelopeFollower::new(Detector::Peak); env.prepare(sr); env.set_times(1.0, 80.0);
let level = env.tick(l);
let mut smooth = GainSmoother::new(); // build your own: curve in dB, then smooth
smooth.prepare(sr); smooth.set(5.0, Release::Opto);
let gain_db = smooth.tick(GainComputer::new(-20.0, 2.0, 0.0).compress_db(-10.0));
```
## shape
```text
trait Shaper { fn f(&self, x: f64) -> f64; fn ad(&self, x: f64) -> f64 /* antiderivative */ }   write your own
    Tanh  Algebraic  HardClip  Tube::new(bias 0..1.5; add a DcBlock after)  SineFold  TriangleFold
shape(&shaper, x) -> f32: plain, aliases
Adaa1::new(shaper): set_shape(shaper) reset() tick(x)    half-sample delay, dulls highs at 1x: use it oversampled
    your own curve: impl Shaper { f, ad = antiderivative, near = 0.01 if the curve has no corners (cheaper) }
Oversampler: prepare(sr, factor 1|2|4|8, OversamplePhase { Linear, LowLatency }) tick(x, |v| ..) process(&mut [f32], |v| ..) copy_state(&other)
    latency() [Linear 71/79/82, LowLatency 4/5/5 samples] factor()    prepare inner processors with sr * factor
Down::new(factor 1|2|4): run(&mut bus, l, r)  latency()    only the way down of LowLatency, both channels at once, for synths
    whose `bus` is written at factor times the rate; run_two() adds a second bus at twice the rate, lead() samples early
Hysteresis (tape curve, no bias/wow/head loss; run oversampled): set(drive_db, width 0..1; per block) tick(x)
Bitcrush: set(bits 1..24, rate_hz, dither: bool) tick(x)
```
```rust
use ct_dsp::shape::*;
let mut os = Oversampler::new(); os.prepare(48000.0, 4, OversamplePhase::Linear);
let (mut clip, mut tape) = (Adaa1::new(Tanh), Hysteresis::new());
tape.prepare(48000.0 * 4.0); tape.set(6.0, 0.5);
let y = os.tick(0.3, |v| tape.tick(clip.tick(4.0 * v))); // delay the dry path by os.latency()
let mut crush = Bitcrush::new(); crush.prepare(48000.0); crush.set(8.0, 11025.0, true);
let y = crush.tick(y) + shape(&SineFold, 1.5);
```
## delay
```text
DelayLine: with_capacity(samples) prepare(sr, max_ms) push(x) read(usize) read_linear(f32) read_cubic(f32) max_delay()
    after push, read(0) is the newest sample. Feedback loop: read(d - 1), then push. Over-long reads clamp.
hermite(xm1, x0, x1, x2, t)
Thiran: set_delay(samples 0.5..1.5) set_delay_at(samples: f64, hz, sr) tick(x)    static tuned loops only; no prepare
MultiTap: prepare(sr, max_ms) set_taps(&[Tap { time_ms, gain, pan }], max 16; glides) tick(x) -> (l, r)
ModDelay::new(seed): prepare(sr, max_ms) set(time_ms, depth_ms, rate_hz, feedback ±0.99; time glides)
    set_shape(LfoShape) lfo() -> &mut Lfo  tick(x) -> wet only
```
```rust
use ct_dsp::delay::*;
let mut line = DelayLine::new(); line.prepare(48000.0, 1000.0);
let echo = line.read_cubic(12000.0 - 1.0); // 250 ms feedback echo
line.push(0.2 + 0.5 * echo); let mut chorus = [ModDelay::new(1), ModDelay::new(2)];
for (c, offset) in chorus.iter_mut().zip([0.0, 0.25]) {
    c.prepare(48000.0, 50.0);
    c.set(12.0, 3.0, 0.6, 0.0);
    c.lfo().set_phase_offset(offset);
}
let wet = chorus[0].tick(echo); let mut taps = MultiTap::new(); taps.prepare(48000.0, 500.0);
taps.set_taps(&[Tap { time_ms: 120.0, gain: 0.7, pan: -0.5 }, Tap { time_ms: 240.0, gain: 0.5, pan: 0.5 }]);
let (l, r) = taps.tick(wet); let mut frac = Thiran::new(); frac.set_delay(0.7); let y = frac.tick(l + r);
```
## reverb
```text
Fdn<N> (Fdn8, Fdn16): prepare(sr, max_ms: room 40, hall 100) set_size(0.05..1; glides) set_decay(Decay)
    set_mix(FdnMix { Hadamard, Householder }) set_modulation(ms) set_freeze(bool) tick(l, r) -> (l, r) wet
Decay { low_s, mid_s, high_s, low_hz, high_hz }  Decay::flat(seconds)
Diffuser: prepare(sr, &times_ms) set_amount(0..0.9) tick(x)
Plate (Dattorro): set(rt60_s, predelay_ms max 500, bandwidth_hz, damping_hz, modulation 0..1) tick(l, r) -> (l, r) wet
EarlyReflections: set_room(&Room; clicks while sounding) taps() -> &[(samples, gain_l, gain_r)] tick(x) -> (l, r) wet
Room { size_m: [w, d, h], source: [0..1; 3], listener: [0..1; 3], reflection 0..0.98, damping_hz }: Default
```
```rust
use ct_dsp::reverb::*;
let (mut early, mut late) = (EarlyReflections::new(), Fdn16::new());
early.prepare(48000.0); early.set_room(&Room { size_m: [8.0, 12.0, 4.0], ..Default::default() });
late.prepare(48000.0, 100.0);
late.set_decay(Decay { low_s: 2.5, mid_s: 2.0, high_s: 0.8, low_hz: 200.0, high_hz: 5000.0 });
let mut diff = Diffuser::new(); diff.prepare(48000.0, &[4.7, 3.6, 12.7, 9.3]);
let (el, er) = early.tick(0.5); let d = diff.tick(0.5); let (ll, lr) = late.tick(d, d);
let mut plate = Plate::new(); plate.prepare(48000.0); plate.set(2.0, 20.0, 12000.0, 6000.0, 0.5);
let (pl, pr) = plate.tick(el + ll, er + lr);
```
## spectral
```text
Stft: prepare(sr, fft_size, overlap 2|4|8|16) tick(x, |bins: &mut [Complex<f32>]| ..) size() bins() hop() latency() bin_hz(k)
    amplitude_scale(): |bin| * scale = sine peak amplitude     StereoStft: the same, tick(l, r, |bl, br| ..) -> (l, r)
    set_start(samples): how far into its first hop it starts, after every reset too; from Processor::set_start
PhaseVocoder::<1>: prepare(sr, fft_size) set_ratio(0.25..4) set_transient_reset(bool) latency() tick(x)
StereoPhaseVocoder: the same, tick(l, r) -> (l, r), keeps the image    pitch only; formants move with it
SpectralFreeze::new(seed): prepare(sr, fft_size) set_frozen(bool) set_drift(0..1) latency() tick(x)
SpectrumAnalyzer: prepare(sr, fft_size) push(x) update(fall_db) levels_db() -> &[f32] bin_hz(k) level_between(lo_hz, hi_hz)
                  update_power() -> &[f32]: power per bin instead of dB, for meters that add bins up
```
FFT work lands on one sample per hop, so the load is uneven at small host buffers.
```rust
use ct_dsp::spectral::*;
let mut stft = Stft::new(); stft.prepare(48000.0, 2048, 4);
let y = stft.tick(0.1, |bins| bins[200..].fill(Default::default())); // brick-wall lowpass
let mut pv = PhaseVocoder::<1>::new(); pv.prepare(48000.0, 2048); pv.set_ratio(1.5);
let mut freeze = SpectralFreeze::new(1); freeze.prepare(48000.0, 4096); freeze.set_frozen(true);
let y = freeze.tick(pv.tick(y)); let mut an = SpectrumAnalyzer::new(); an.prepare(48000.0, 4096); an.push(y);
an.update(1.5); // once per drawn frame
let column_db = an.level_between(990.0, 1010.0);
```
## pitch
```text
Yin: prepare(sr, min_hz, max_hz) set_threshold(0.05..0.3) push(x) -> bool (new analysis) latency()
    estimate() -> Option<PitchEstimate { hz, clarity 0..1 }>, None = unvoiced
GrainShifter: prepare(sr, window_ms 15..100) set_ratio(0.25..4, any rate) latency() [half the window] tick(x)
FreqShifter: set_shift(hz) tick(x) -> (up, down) quadrature(x) -> (i, q)
Drift::new(seed): prepare(sr, wander_hz) tick() -> about ±1 (std. dev.); multiply by a depth in cents
```
```rust
use ct_dsp::{pitch::*, util::semitones_to_ratio};
let mut yin = Yin::new(); yin.prepare(48000.0, 60.0, 1500.0);
if yin.push(0.1) && let Some(p) = yin.estimate() { println!("{} Hz", p.hz); }
let (mut shift, mut drift) = (GrainShifter::new(), Drift::new(1));
shift.prepare(48000.0, 30.0); drift.prepare(48000.0, 1.0);
shift.set_ratio(semitones_to_ratio(7.0 + 0.05 * drift.tick())); let y = shift.tick(0.1);
let mut fs = FreqShifter::new(); fs.prepare(48000.0); fs.set_shift(3.0); let (left, right) = fs.tick(y);
```
## grain
```text
GrainEngine::new(seed): prepare(sr, buffer_seconds) pub params: GrainParams; set_frozen(bool) trigger() active()
    tick(l, r) -> (l, r) wet    MAX_GRAINS = 128
GrainParams { position_s, spray_s, size_s, density_hz, jitter 0..1, pitch [ratio], pitch_spread [st], pan_spread 0..1,
    reverse 0..1, shape 0..1 }: Default is a transparent delayed copy
```
```rust
use ct_dsp::grain::*;
let mut cloud = GrainEngine::new(1); cloud.prepare(48000.0, 4.0);
cloud.params = GrainParams { spray_s: 0.5, jitter: 1.0, pitch: 0.5, pan_spread: 1.0, ..Default::default() };
let (l, r) = cloud.tick(0.1, 0.1);
```
## physical
```text
KarplusString::new(seed): prepare(sr, min_hz) set_freq(hz, any rate) set_decay(t60_s, brightness 0..1)
    pluck(velocity, position 0..0.5, hardness 0..1) tick(input)
ModalBank: prepare(sr, max_modes) set_mode(i, hz, t60_s, gain) set_count(n) tick(excitation)
    set_shape(ModalShape { Harmonic, OddHarmonic, Bar, Membrane, Bell }, hz, t60_s, damping 0..2, position 0..0.5, count)
    ModalShape::ratio(i)
BowedString: prepare(sr, min_hz) set_freq(hz) set_bow(speed 0..1, pressure 0..1, position 0.03..0.5) tick()
ReedTube::new(seed): prepare(sr, min_hz) set_freq(hz) set_breath(pressure 0..1, speaks from ~0.35, noise, stiffness) tick()
```
```rust
use ct_dsp::physical::*;
let mut string = KarplusString::new(1); string.prepare(48000.0, 30.0); string.set_freq(196.0);
string.set_decay(4.0, 0.6); string.pluck(0.8, 0.13, 0.5);
let mut body = ModalBank::new(); body.prepare(48000.0, 32); body.set_shape(ModalShape::Bar, 220.0, 2.0, 1.0, 0.2, 32);
let y = body.tick(string.tick(0.0)); let (mut bow, mut reed) = (BowedString::new(), ReedTube::new(1));
bow.prepare(48000.0, 30.0); bow.set_freq(220.0); bow.set_bow(0.6, 0.7, 0.13);
reed.prepare(48000.0, 30.0); reed.set_freq(220.0); reed.set_breath(0.7, 0.05, 0.3);
let y = y + bow.tick() + reed.tick();
```
## synth
```text
Adsr: set(attack_ms, decay_ms, sustain 0..1, release_ms) trigger() release() tick() -> 0..1 level() is_active()
    stage() -> Stage { Idle, Attack, Decay, Sustain, Release }
Smoothed::new(SmoothStyle { Linear, Log [positive values: hz, ms], Exponential }, value): prepare(sr, ms) reset(value)
    set(target) tick() value() target() is_moving()
VoiceAllocator<N>: set_mode(VoiceMode { Poly, Mono, Legato }) set_glide_ms(ms) note_on(note: u8, vel 0..1) note_off(note)
    set_pedal(bool) all_notes_off() next_event() voice_finished(v) tick() pitch(v) [MIDI note] gain(v) is_active(v)
VoiceEvent { Start { voice, note, velocity, kind }, Release { voice } }
StartKind { Fresh: reset and trigger, Retrigger: trigger only, Legato: do nothing }
```
- `voice_finished(v)` says that the voice has died away. Call it whenever the envelope is idle, but after the events of the
  sample were read: a voice that was handed to a new note in the meantime is kept, so no guard of your own is needed.
- An instrument hears two messages that end notes. `Note::AllOff` (CC 123, all notes off) is a normal release: lift every key
  and the pedal with `all_notes_off()`, and let releases, echo and room ring. `Note::SoundOff` (CC 120, all sound off) and a
  reset by the host are the engine's work: it calls `Processor::reset`, fades what was sounding over 3 ms and passes on
  `AllOff`. So `reset` must silence everything, tails too, and must not allocate. `ct_test::standard` checks both.
```rust
use ct_dsp::{osc::*, synth::*, util::midi_to_hz};
let mut va = VoiceAllocator::<8>::new(); va.prepare(48000.0);
let mut voices: [(Osc, Adsr); 8] = std::array::from_fn(|_| (Osc::new(Wave::Saw), Adsr::new()));
voices.iter_mut().for_each(|(o, e)| { o.prepare(48000.0); e.prepare(48000.0); e.set(5.0, 200.0, 0.7, 300.0); });
let mut cutoff = Smoothed::new(SmoothStyle::Log, 1000.0); cutoff.prepare(48000.0, 20.0); cutoff.set(4000.0);
va.note_on(60, 0.8);
for _ in 0..64 { // every sample, in this order
    va.tick();
    while let Some(event) = va.next_event() {
        match event {
            VoiceEvent::Start { voice, kind, .. } => {
                if kind == StartKind::Fresh { voices[voice].0.reset(); voices[voice].1.reset(); }
                if kind != StartKind::Legato { voices[voice].1.trigger(); }
            }
            VoiceEvent::Release { voice } => voices[voice].1.release(),
        }
    }
    let (mut out, hz) = (0.0, cutoff.tick());
    for (v, (osc, env)) in voices.iter_mut().enumerate() {
        if !va.is_active(v) { continue; }
        osc.set_freq(midi_to_hz(va.pitch(v)));
        out += osc.tick() * env.tick() * va.gain(v);
        if !env.is_active() { va.voice_finished(v); }
    }
}
```
## meter
```text
LoudnessMeter (BS.1770 / EBU R128, stereo): tick(l, r) tick_mono(x) momentary() short_term() max_momentary()
    max_short_term() integrated() -> Option<f32> LUFS  range() LU    the last two at display rate only
TruePeak: tick(x) -> linear  max_db()        k_weighting(sr) -> [BiquadCoeffs; 2]
LevelMeter (300 ms): tick(x) rms_db() [full-scale sine = -3.01] peak_db() crest_db()
Correlation: prepare(sr, ms) tick(l, r) value() -> -1..1
ThirdOctave: tick(x) levels_db() -> [f32; 31]  ThirdOctave::center_hz(band)    long-term average since reset
```
```rust
use ct_dsp::meter::*;
let (mut lufs, mut corr) = (LoudnessMeter::new(), Correlation::new());
lufs.prepare(48000.0); corr.prepare(48000.0, 300.0);
let (mut tp, mut level, mut bands) = (TruePeak::new(), LevelMeter::new(), ThirdOctave::new());
level.prepare(48000.0); bands.prepare(48000.0); let (l, r) = (0.1, 0.2); lufs.tick(l, r);
corr.tick(l, r); tp.tick(l); level.tick(l); bands.tick(l);
println!("{:.1} LUFS, {:.1} dBTP, crest {:.1}", lufs.integrated().unwrap_or(f32::NEG_INFINITY), tp.max_db(), level.crest_db());
```
## measure (tests only: allocates)
```text
sine(hz, sr, n, amp) impulse(n) white_noise(n, amp, seed) torture_signals(n) -> Vec<(name, Vec<f32>)>
rms(x) peak(x) db(f64) is_sane(x, limit) goertzel(x, hz, sr) -> amplitude  tone(..) -> Complex<f64>  spectrum(x)
thd(x, f0, sr, harmonics) -> ratio  alias_floor_db(x, f0, sr, max_hz)  snr_db(reference, test)
gain_at(hz, sr, settle, |x| ..) -> Complex<f64>  response(ir, hz, sr)  phase_delay(h, hz, sr)
rt60(ir, sr) rt60_band(ir, sr, hz)  partial_hz(x, near_hz, range_semitones, sr) -> hz  cents(measured, reference)
```
```rust
use ct_dsp::{filter::*, measure::*};
let mut f = Svf::new(); f.prepare(48000.0); f.set(SvfMode::Lowpass, 1000.0, 0.7071, 0.0);
assert!((db(gain_at(1000.0, 48000.0, 5000, |x| f.tick(x)).norm()) + 3.01).abs() < 0.01);
for (name, x) in torture_signals(4800) { assert!(is_sane(&x.iter().map(|&v| f.tick(v)).collect::<Vec<_>>(), 4.0), "{name}"); }
```
