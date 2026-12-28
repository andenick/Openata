# 08. Legends, part 1: analogue synthesizers

Research date 2026-12-28. Question from the owner: which legendary analogue instruments should Common Tone make its own versions of, and what makes each of them sound the way it does?

**How to read the marks.** `[read]` I opened the source, the link is on the mark. `[snippet]` I saw only a search extract of the linked page, not the page. [memory] general knowledge, no source found or looked for. [repo] read in this repository. [measured] or [computed] my own small script or sum, conditions beside it. Everything about value, effort and ranking is my judgement.

**One warning first.** The network refused most of the sites that hold service manuals, patents and long articles (list in section 9). The circuit facts below come from a few papers and permissively licensed programs that I did read, and otherwise from search extracts. Before a number marked `[snippet]` or [memory] becomes a claim in our own documentation, someone should open the page. As design targets they are good enough.

---

## 1. Conclusions

1. **We already own the middle of this field. Extend Vesper before building anything.** Vesper has the two oscillators, sync, 12 and 24 dB filters, stacked voices and stable per-voice differences that Prophet-5, Oberheim, Jupiter and Juno share. Seven small additions (section 5.1) close most of the gap to all four families at once: a built-in chorus, a high-pass in series, oscillator 1 modulating the filter and the pulse width at audio rate, a sweepable notch, a chopped saw, a sub two octaves down and a separate filter release.
2. **Four instruments are missing, and only four deserve a new plugin:**
   - a **two-layer polysynth played by pressure** (after the Yamaha CS-80 and GX-1). Best fit of all with Push, because its whole reason to exist is pressure per note;
   - a **three-oscillator mono that you overload** (after Minimoog, Taurus, Odyssey, Pro-One, Memorymoog);
   - a **folding, plucking instrument with a light-controlled gate** (after Buchla 259, 292 and the Music Easel). Nothing in the suite has a low-pass gate;
   - a **patchable synth with a pin matrix** (after EMS VCS3, ARP 2600, Korg MS-20). Great, but the dearest; last.
3. **The TB-303 is done.** Nettle has the diode ladder, the feedback high-pass, the slide and the accent that piles up. One refinement remains: the accent should grow with Resonance.
4. **Pressure is the common thread worth betting on.** The CS-80 is loved for playing, not for its oscillators. Push pads send pressure per note, and few free instruments are built around it. I found no free CS-80 or Buchla type of plugin; free Oberheim (OB-Xf, GPL) and MS-20 or ladder filters (Surge XT, GPL, [memory]) exist already.
5. **Circuit myths that did not survive a check.**
   - *"The ladder must saturate in every stage."* True of the circuit, and it matters only when driven hard: up to 0.5 of the saturation level the two versions differ by less than 1 dB in the first three harmonics (at most 4 dB in a weak eighth one); at 4 times it, by 1 to 8 dB in most of the audible harmonics and by 16 dB in one beside the resonance [measured, section 4.1]. Worth it in the new mono, not worth touching in Vesper.
   - *"Envelope curves differ a lot between makers."* An attack that aims 1.3 times above its goal (CEM chip, Vesper) and one that aims 1.58 times above (Juno-60) differ by at most 1.6 dB, and that at the very start [computed]. Leave Vesper's as it is.
   - *"Voice drift is random."* Reports about the Prophet-5 describe offsets that are stable per voice, with pitch errors growing up the keyboard. Vesper already has the first; add the second.
6. **Legends are mostly settings.** Once Vesper is extended and the mono exists, about 40 presets grouped by *playing technique* (sync lead, brass that opens under the finger, delayed sixteenth bass) will give more pleasure than two further engines.
7. **Do the parameter changes before the first public release.** A choice parameter is stored for the host as position divided by number of choices minus one (`Range::Choice` in `Technical/crates/ct-core/src/param.rs` [repo]). Adding a wave or a filter type later would shift every value that a host has automated. [CORRECTED 28 Dec 2026: this is true of VST3, so of Live, and **also when the new entry goes at the end of the list**: the wrapper sends `position ÷ (entries - 1)`, read in clap-wrapper 0.18.0, `detail/vst3/parameter.h`. CLAP hosts get the whole number, and our own saved state keeps plain values, so those two are safe with an entry at the end.]

---

## 2. What to build, in order

Value: how much musicians gain (10 is most). Effort: 10 is hardest. Order is by value against effort, and by what depends on what.

| # | Build | Legends it serves | Action | Value | Effort |
|---|---|---|---|---|---|
| 1 | **Vesper: seven additions** (5.1) | Prophet-5, OB-X/Xa/8, SEM, Jupiter-8, Juno-60/106, Polysix, Synthex, Alpha Juno | extend | 9 | 4 |
| 2 | **Technique banks for Vesper** (section 6) | the same | presets | 8 | 2 |
| 3 | **Burnish**, two layers and pressure (4.2) | CS-80, GX-1, Chroma | new plugin | 9 | 6 |
| 4 | **Stoke**, overdriven three-oscillator mono, optional six notes (4.3) | Minimoog, Taurus, Moog modular basses, Odyssey, Pro-One, SH-101, Memorymoog | new plugin | 8 | 5 |
| 5 | **Shared parts in ct-dsp**: light-controlled gate, five-cell folder, howling filter pair, small chorus, per-stage ladder (4.1) | all | framework | 7 | 3 |
| 6 | **Pleat**, folder and gate (4.4) | Buchla 259, 292, 208 | new plugin | 8 | 5 |
| 7 | **Nettle: accent grows with Resonance** | TB-303 | extend | 4 | 1 |
| 8 | **Sluice: howling pair** (high-pass into low-pass, both ringing) | MS-20 | extend | 6 | 2 |
| 9 | **Hearth: three resonators and a slow sweep** | Polymoog, Korg PS-3100/3300 | extend | 5 | 3 |
| 10 | **Burnish M** for Push standalone | CS-80 on the pad without a computer | Max for Live | 7 | 6 |
| 11 | **Pegboard**, pin matrix (4.5) | VCS3/Synthi, ARP 2600, MS-20 | new plugin | 7 | 8 |
| 12 | **Rungs: patterns for random and rotating voices** | Jupiter-4, Mono/Poly | presets | 4 | 1 |
| 13 | Full set of 15 pole-mixed filter modes | Matrix-12, Xpander | later, if missed after 1 | 3 | 3 |
| 14 | Another 303, another string machine, Polivoks, Wasp, OSCar as plugins of their own | | skip | 2 | 5 |

Names are working names. They do not clash with a plugin in the suite today; they are not trademark-checked. [Added 28 Dec 2026: *Pegboard* is already the name of a synthesizer plugin by Semitune, so choose another. See report 15, section 9.7.]

---

## 3. What we already have

From the code, the NOTES and the presets, not from the marketing lines. Nobody has listened to any of it yet [repo: KNOWN_FAULTS.md].

| Legend | Covered by | What is missing |
|---|---|---|
| TB-303 | **Nettle** (diode ladder with unequal first capacitor, high-pass in the feedback, slide, accent charge that piles up), Nettle M, Acidline | accent sweep scaled by Resonance; nothing else |
| Oberheim SEM, OB-X, OB-Xa, OB-8 | **Vesper** (24 dB, 12 dB low, band and high, stacks, sync, per-voice pan and drift) | continuous sweep from low-pass through notch to high-pass |
| Prophet-5 | **Vesper** (sync, filter envelope to pitch of oscillator 2, linear FM between oscillators) | oscillator to filter, oscillator to pulse width, both at audio rate; modulating oscillator at LFO speed, separate per voice |
| Jupiter-8, Jupiter-4 | **Vesper** (cross modulation, sync, both slopes, stack of 12) | high-pass in series, arpeggio with random order (Rungs has the arpeggio in Max) |
| Juno-60, Juno-106 | **Vesper** (saw and pulse at once, sub, noise), **Sway** (bucket-brigade chorus) | chorus inside the instrument with its two or three buttons; high-pass; Juno noise colour |
| Alpha Juno "hoover" | nothing convincing | chopped saw, sub two octaves down, pitch envelope on both oscillators, noisy chorus |
| Polymoog, ARP/Solina strings | **Hearth** | three parallel resonators |
| Minimoog, Taurus, Odyssey, Pro-One, SH-101 | partly **Vesper** Solo, **Nettle**, **Wand** | third oscillator, mixer that overloads, feedback loop, oscillator 3 as a fast modulator, note priority. Two oscillators through a polite filter are not a Minimoog |
| Memorymoog | partly **Vesper** | third oscillator per voice |
| CS-80, GX-1 | no | two complete layers per note, ringing high-pass, sine past the filter, envelope with start and peak level, ring modulator with its own envelope |
| Buchla 259, 292, 208 | wavefolding alone in **Mosaic** and **Satchel** (Fold), **Ember** (effect) | the real folding law, complex pair of oscillators, light-controlled gate (no such thing anywhere in the code) |
| VCS3, ARP 2600, MS-20 as patchable machines | no | everything; `DiodeSvf` (MS-20 flavour) exists in `ct-dsp/src/filter/ladder.rs` but no plugin uses it |
| Matrix-12, Xpander | partly **Sluice** (eight filter types, morph) | per-voice pole mixing. The modulation matrix is covered by built-in Movement at control rate |

Rules from the repository that shape the briefs: at most 64 parameters, the first eight are the macros; Movement (three LFOs, steps, follower, recorded loop, camera) runs at control rate only, so **anything at audio rate must live inside the instrument**; every instrument carries Press to, Press depth, Slide to, Slide depth; budget 15 % of a core for eight voices; one idea per picture.

---

## 4. New plugins and shared parts

### 4.1 Shared parts first (ct-dsp)

Each is needed at least twice.

| Part | Used by | What it must do | Test |
|---|---|---|---|
| **Light-controlled gate** (a lamp and a slow photo-resistor steering a gentle filter) | Pleat, Pegboard, later Satchel's Fold engine | Modes Tone, Both, Level. Resistance from about 1 megohm to under 10 kilohm moves the cutoff from 70 Hz to 7 kHz; feedback gain between 1 and 2 adds ring [snippet](https://low-pass-gate.readthedocs.io/en/stable/theory.html). Lamp follower: rise about 2.5 ms, fall 35 ms to 100 kilohm by datasheet [snippet](https://www.qsl.net/w/wa1ion/vactrol/vactrol.pdf), with a tail that slows as it gets darker, and memory: light that has shone longer fades slower [snippet](https://dafx.de/paper-archive/2013/papers/44.dafx2013_submission_56.pdf) | Rise 2 to 3 ms; the brightness falls before the loudness does; a strike after a long hold rings longer than one after silence |
| **Five-cell folder** | Pleat, Pegboard | Formula in 4.4 | Table in 4.4 within 0.5 dB at 55 Hz |
| **Howling pair** | Stoke, Sluice, Pegboard | Two-pole high-pass, then two-pole low-pass, both able to sing, diodes only in the resonance path. Start from the existing `DiodeSvf`; compare it with a version solved implicitly, because a delay in the loop detunes high cutoffs [read](https://github.com/acobley/FilterDrum-VSTi). Run it at 2x: that project measured alias tones at -26 dB beside a 6 kHz self-oscillation before it did | Pitch of self-oscillation within 5 cents from 55 Hz to 5 kHz |
| **Per-stage ladder** | Stoke, Pegboard | Equation below | Drive test below |
| **Small chorus** | Vesper, Burnish, Stoke | Sway's bucket model reduced to two lines and one triangle. Sway itself measured 4 to 14 % of a busy core [repo], too much inside an instrument: aim for 3 % | Pitch wobble as computed in 5.1 |

**The ladder equation** [read](https://www.alphaxiv.org/abs/2104.04376) (S. Bilbao, 2021), with x the four capacitor voltages, w0 the cutoff in radians per second and k the loop gain from 0 to 4:

```
x1' = w0 * ( -tanh(x1) - tanh(k*x4 - input) )
x2' = w0 * ( -tanh(x2) + tanh(x1) )
x3' = w0 * ( -tanh(x3) + tanh(x2) )
x4' = w0 * ( -tanh(x4) + tanh(x3) )
```

The paper writes k as the fourth power of alpha, alpha = sqrt(2) times r to the power 1/4, r from 0 to 1, and proves the filter globally stable over that range. [CORRECTED 28 Dec 2026, limit added: the proof is for the continuous circuit with no input and with cutoff and resonance held still. It does not cover fast modulation or a digital solver, so test those separately.] The input term is my addition for clarity.

Does it matter? I compared it with one saturator at the summing point, which is Vesper's structure (not Vesper's code) [measured: 100 Hz saw, cutoff 500 Hz, Runge-Kutta at 192 kHz; harmonics relative to the fundamental]:

| Loop gain | Saw peak against saturation level | Harmonic | Every stage | Summing point only | No saturation |
|---|---|---|---|---|---|
| 0 | 0.05 | 5 | -25.3 dB | -25.3 | -25.3 |
| 0 | 4 | 3 / 5 / 8 | -14.9 / -24.5 / -39.1 | -17.8 / -30.2 / -44.5 | -14.2 / -25.3 / -39.4 |
| 2.5 | 0.5 | 3 / 5 / 8 | -5.7 / -8.8 / -34.8 | -6.0 / -8.4 / -30.7 | -5.6 / -7.0 / -28.6 |
| 2.5 | 4 | 3 / 5 / 8 | -10.4 / -18.0 / -37.6 | -12.3 / -34.1 / -39.9 | -5.6 / -7.0 / -28.6 |
| 3.8 | 4 | 3 / 5 / 8 | -10.7 / -17.2 / -38.6 | -10.0 / -17.4 / -35.1 | -6.3 / +13.3 / -25.4 |

So: the same when quiet, fuller in the middle harmonics when pushed. That suits an instrument whose point is being pushed.

### 4.2 Burnish: two layers under each finger

*Burnish: to polish by pressing.* After the Yamaha CS-80 and GX-1.

**Why people love it.** Vangelis called the CS-80 the most important synthesizer of his career (E&MM, 1984) [snippet](https://www.musictech.com/news/vangelis-yamaha-cs-80-died-aged-79-blade-runner-chariots-of-fire/), and said it had to be practised like an instrument. Notes swell, brighten and shake one at a time inside a chord. A chord player can bring out the melody by leaning on one finger. Push can do that; most synths ignore it.

**Circuit facts.**

| Fact | Mark |
|---|---|
| Eight notes; each has two complete layers | [snippet](https://en.wikipedia.org/wiki/Yamaha_CS-80) |
| Per layer: oscillator, high-pass, low-pass, amplifier; a sine is mixed in at the amplifier, past the filters | [snippet](https://www.cs80.com/tour.html) |
| Both filters are 12 dB per octave and ring but do not self-oscillate; the high-pass output feeds the low-pass | [snippet](https://reverbmachine.com/blog/exploring-the-yamaha-cs-80/), [snippet](https://www.kvraudio.com/forum/viewtopic.php?t=139666). An older forum analysis calls the chips gentler than 12 dB; the slope is not settled |
| Filter envelope has no sustain; instead a **start level** and a **peak level**. The brilliance lever sets where it rests | [snippet](https://reverbmachine.com/blog/exploring-the-yamaha-cs-80/) |
| **Initial bend**: a note begins up to about a semitone flat and rises into pitch, more when hit harder | [snippet](https://hollowsun.com/nostalgia/contributors/cs80/index.html) |
| Pressure per key acts on brightness, loudness and the depth of the slow oscillator | [snippet](https://downloads.arturia.com/products/cs-80v/manual/CS80V_Manual_2_6_0_EN.pdf) |
| Ring modulator with attack, decay, depth, speed, modulation; its small envelope moves the *speed* | [snippet](https://www.soundonsound.com/reviews/yamaha-cs80), [snippet](https://www.manualslib.com/manual/1150423/Yamaha-Cs-80.html?page=53) |
| Glide and stepped glissando for every voice; ribbon | [snippet](https://www.cs80.com/tour.html) |

**Famous for.** Blade Runner: slow attack, filter opened by pressure, ribbon slides [snippet](https://reverbmachine.com/blog/vangelis-blade-runner-synth-sounds/). GX-1: Emerson's "Fanfare for the Common Man", Stevie Wonder's *Songs in the Key of Life* [snippet](https://en.wikipedia.org/wiki/Yamaha_GX-1). Toto "Africa" brass [memory].

**Signal path.**

```
per note, twice (layer A and layer B):
  saw + pulse (moving width) + noise -> high-pass 12 dB, ringing -> low-pass 12 dB, ringing -> layer level
  sine of the same oscillator ------------------------------------------------------------^ (skips the filters)
  filter envelope: start level -> peak level -> rest at the knob; loudness envelope A D S R
layer A and B, faded by Blend -> note level and pan -> all notes added
  -> ring modulator (sine, one for all notes, own attack/decay moving its speed) -> chorus -> out
```

One ring modulator for the whole instrument is enough: multiplying is linear, so the sum of ringed notes equals the ringed sum.

**Routing option (from the Rhodes Chroma).** The Chroma pairs two channels and lets the player choose how: side by side, one filter after the other, second oscillator onto the first filter, ring, sync [snippet](https://rhodeschroma.com/?id=panelparameterdescriptions). One parameter "Layers" with *Side by side, A through B, B moves A's filter, Sync* gives that for little.

**Parameters** (59, leaves room): eight macros; per layer 16 (saw, pulse, sine, noise, width, high-pass, its ring, low-pass, its ring, start level, peak level, rise, fall, attack, decay, sustain); ring 4; slow oscillator 3; glide, stepped glide, bend-in 3; pulse motion, drift, chorus, width, level 5; Touch 4.

**Eight macros:** Blend, Brilliance (both low-passes), Resonance, Bloom (peak level and rise time together), Attack, Release, Detune, Ring.

**Pressure** (default *Lean in*): opens both low-passes by up to 2 octaves, adds up to 6 dB, and from 60 % of the way adds vibrato up to 25 cents. Choices: Lean in, Brilliance, Swell (the note is silent until pressed), Vibrato, Ring, Blend. **Slide** (default *Blend*): fades from layer A to B for that note alone. Choices: Blend, High-pass, Resonance, Ring speed. Bend works as the ribbon.

**Targets.**

| What | Target |
|---|---|
| Slope of each filter | 11 to 13 dB per octave |
| Ring at full Resonance | peak 15 to 20 dB, dies away, never sings by itself |
| Bend-in at full velocity | starts 100 +/- 5 cents flat, within 5 cents of pitch after 80 +/- 20 ms; none at velocity 1 |
| Sine with both filters shut | unchanged within 0.1 dB |
| Pressure on one of four notes | its fifth harmonic at least +10 dB, neighbours within 0.3 dB |
| Loudest case: four notes, full pressure, all choices | under 0 dBFS (Partials reached +30 dBFS this way [repo: KNOWN_FAULTS.md]) |
| Zipper noise on a pressure ramp | largest step no more than 1.15 times the held sound's own |
| Glide | every voice from its own last note, together at the goal within 1 ms |
| Alias of a 3951 Hz saw | below -80 dB |
| Load, eight notes (16 oscillators, 32 filters) | 15 % of a core |

**Picture.** Two overlapping hills, the pass-band of layer A and of layer B as they are now. Each sounding note is a mark standing on the hills; pressing lifts its mark and widens its light. It answers: which part of the sound does this finger hold open?

**Rights.** Hardware from the 1970s, far beyond patent life [memory: 20-year term]. Do not use the names Yamaha or CS-80, nor its coloured-lever panel.

### 4.3 Stoke: a mono that you overload

After the Minimoog, with the Taurus, Odyssey, Pro-One and SH-101 in reach of its knobs.

**Why people love it.** One finger fills the low end; it goes from flute to growl by pushing levels. Players run the headphone or main output back into the external input: it first adds a low bump, then distorts; the sweet spot is just when the overload lamp blinks, around 6 to 7 on the knob [snippet](https://www.sweetwater.com/insync/feedback-loop-trick-for-minimoogs/), [snippet](https://forum.moogmusic.com/viewtopic.php?t=11270).

**Circuit facts.**

| Fact | Mark |
|---|---|
| Contours: attack and decay 10 ms to 10 s, sustain 0 to 100 %, filter sweep up to 4 octaves | [snippet](https://www.scribd.com/document/471763987/Moog-Minimoog-Service-Manual-pdf) |
| Reissue: attack from 1 ms, decay 4 ms to more than 35 s; a switch makes Decay double as release; main output normalled to the external input | [snippet](https://cdn.inmusicbrands.com/Moog/Model%20D/Minimoog_Model_D_Manual.pdf) |
| Ladder: saturation in each stage and in the feedback; resonance takes bass away, by 6 dB at loop gain 1, 12 dB at 3, 14 dB at 4 | equation [read](https://www.alphaxiv.org/abs/2104.04376), losses [computed] as 1/(1+k) |
| Taurus: its oscillators have deliberately unequal levels, so beating never cancels the note | [snippet](https://www.soundonsound.com/reviews/moog-taurus-3) |
| Taurus: coupling capacitors between filter and amplifier lift the region near 20 Hz | [snippet](http://www.analoguediehard.com/studio/keyboards/moog_taurus/) |
| Odyssey: three filters in its life: 12 dB, then a 24 dB ladder, then a 24 dB design with a duller top (12 to 14 kHz) | [snippet](https://www.soundonsound.com/reviews/korg-arp-odyssey), [snippet](https://gearspace.com/threads/5-filter-types-in-different-arp-odyssey-revisions.982294/); sources disagree about part numbers |
| Pro-One: filter envelope, oscillator B and LFO can each go directly or through the wheel to oscillator A, its pulse width, oscillator B's, or the filter | [memory] |
| Memorymoog: 3 oscillators times 6 voices; amount of oscillator 3 follows the filter envelope | [snippet](https://greatsynthesizers.com/en/review/moog-memorymoog-top-vintage-synth-with-18-vcos/) |
| SH-101: one oscillator whose pulse, saw, sub (one or two octaves down) and noise are mixed; snappy envelope; its filter self-oscillates | [snippet](https://www.soundonsound.com/reviews/roland-sh101-retrozone) |
| Keyboard sends the lowest note; glide is exponential | [memory] |

**Famous for.** Parliament "Flash Light" (Worrell, several linked Minimoogs) [snippet](https://en.wikipedia.org/wiki/Flash_Light_(song)); Kraftwerk "Autobahn", Gary Numan "Cars", Dr. Dre "Nuthin' But a 'G' Thang" whine [snippet](https://reverb.com/news/10-musicians-who-made-the-minimoog-the-most-influential-synth-of-all-time); Donna Summer "I Feel Love", Moog modular, sixteenths doubled by a delay at about 126 BPM [snippet](https://en.wikipedia.org/wiki/I_Feel_Love); Herbie Hancock "Chameleon", Odyssey bass, confirmed for a live version [snippet](https://www.arpsynth.com/en/experience/sounds/2015/06/music/); Yazoo "Don't Go" and "Only You", Pro-One [snippet](https://musicradar.com/news/the-40-greatest-synth-sounds-of-all-time-no-12-yazoo-dont-go); A Guy Called Gerald "Voodoo Ray", SH-101 [snippet](https://daily.redbullmusicacademy.com/2017/09/roland-sh101-instrumental-instruments/).

**Signal path.**

```
osc 1 (+ sub) + osc 2 (sync to 1) + osc 3 (key follow on/off, down to 0.1 Hz) + noise + ring 1x2
   -> mixer that clips softly, pushed by "Push"  <------ "Stoke": the output, one sample late, through a 20 Hz high-pass
   -> low cut (off) -> filter: Ladder (each stage saturates) | Two-pole | Howling pair | Ladder, dull top
   -> amplifier that saturates off centre -> 15 Hz high-pass -> out
osc 3 and noise -> pitch of 1 and 2, pulse width, cutoff, all at audio rate; amount by knob, pressure or filter envelope
```

Oscillators start at 0, -1.5 and -3 dB relative to each other (the Taurus trick; my numbers). Voices: Mono (last, low or high note first), Legato, **Six notes** (Memorymoog territory). Glide exponential, about 1 ms to 5 s. A switch lets Decay act as release.

**Eight macros:** Cutoff, Resonance, Filter env, Decay, Push (mixer), Stoke (feedback), Detune, Glide.

**Pressure** (default *Growl*): oscillator 3 onto the cutoff at audio rate, plus half an octave of cutoff. Choices: Growl, Open, Stoke, Vibrato, Sync sweep. **Slide** (default *Sync sweep*): moves oscillator 2 up by as much as 24 semitones while it stays synced. Choices: Sync sweep, Resonance, Pulse width, Oscillator 3 level.

**Targets.**

| What | Target |
|---|---|
| Self-oscillation against the cutoff, 55 Hz to 7 kHz | 3 cents |
| Harmonics against the table in 4.1, "every stage" | within 1 dB |
| Resonance and bass | loss at k = 3.8 is 13.6 dB with "Keep bass" at 0, under 4 dB at 100 % |
| Stoke at 40 % on a 55 Hz saw | fundamental +2 to +4 dB, third harmonic changes under 3 dB |
| Stoke at 100 %, any setting, 60 s of noise and notes | peak under -3 dBFS, no value that is not finite |
| Stoke against block size | same output at 32, 64 and 512 samples |
| Unequal oscillators beating at unison | dips no deeper than 14 dB (equal ones cancel fully) |
| Attack 1 ms | no click above the note's own largest step |
| Alias, sync sweep at 2 kHz with Push at full | below -70 dB |
| Load | mono 5 %, six notes 15 % of a core |

**Picture.** The mixer's real waveform, one cycle, in a box whose lid is the clipping level. The clipped tops are filled in. A return pipe from the end to the start is as thick as the feedback is loud. It answers: how hard am I pushing it?

**Rights.** The ladder patent is US 3,475,623, filed 1966, issued 28 October 1969 [snippet](https://till.com/articles/moog/patents.html). [CORRECTED 28 Dec 2026: US 3,974,461 is not the same circuit. It is David Luce's later wide-range version for Moog Music that switches the ladder with pulses, filed 1974, issued 10 August 1976 [snippet, same page].] Both are long expired [memory: term of the time]. "Moog", "Minimoog" and "Taurus" are live trademarks [memory]: do not use them.

### 4.4 Pleat: folds and a gate of light

After Buchla's complex oscillator (259), low-pass gate (292) and Music Easel (208).

**Why people love it.** The opposite of a filter synth: start from a pure wave and add harmonics by folding, then strike a gate that lets high tones die first. The result sounds like wood, skin and bells and answers a finger naturally. The Easel manual itself speaks of a "resonant percussive sound" [snippet](https://buchla.com/guides/Buchla_Music_Easel_Manual.pdf).

**Circuit facts.** Five unequal folding cells beside a direct path [read](https://github.com/rgeissen/schwung-fivefold) (MIT, quoting Esqueda and others, DAFx-17). For input V in volts, each cell gives nothing up to its threshold, then a straight line:

```
cell(V) = 0                    for |V| <= b/a
        = a*V - b*sign(V)      above
out = 5*V + sum of gain * cell(V), then a one-pole low-pass near 1.33 kHz
```

| Cell | a | b | Threshold b/a (V) | Gain in the sum |
|---|---|---|---|---|
| 1 | 0.8333 | 0.5000 | 0.60 | -12.000 |
| 2 | 0.3768 | 1.1281 | 2.99 | -27.777 |
| 3 | 0.2829 | 1.5446 | 5.46 | -21.428 |
| 4 | 0.5743 | 1.0338 | 1.80 | +17.647 |
| 5 | 0.2673 | 1.0907 | 4.08 | +36.363 |

What it does to a sine [measured with the formula above; odd harmonics relative to the strongest, before the low-pass]:

| Peak in (V) | RMS out (V) | 1 | 3 | 5 | 7 | 9 | 11 | 13 | 15 |
|---|---|---|---|---|---|---|---|---|---|
| 0.5 | 1.77 | 0 | none | | | | | | |
| 1 | 1.79 | 0 | -4 | -37 | -21 | -30 | -32 | -32 | -49 |
| 2 | 1.96 | 0 | -1 | -1 | -18 | -19 | -54 | -20 | -28 |
| 4 | 1.71 | -12 | -5 | -1 | -8 | 0 | -5 | -21 | -29 |
| 6 | 2.11 | 0 | -4 | -14 | -11 | -6 | -24 | -4 | -4 |
| 8 | 1.58 | -6 | -3 | 0 | -33 | -5 | -26 | -5 | -11 |

Two lessons. The level stays between about 1.4 and 2.2 V while the brightness climbs, so folding is almost a pure tone control. [CORRECTED 28 Dec 2026: was "between 1.5 and 2.1 V", which holds only for the six rows above. A sweep from 0.5 to 9 V gives 1.42 to 2.19 V, a change of 3.8 dB. Below 0.6 V nothing folds and the level simply follows the input.] And the harmonics rise and fall in turn instead of all at once: that is the vowel-like movement a plain sine folder lacks. An offset of half a volt brings in the even harmonics.

The gate: section 4.1. Easel facts: fold on the sine only; the second oscillator can bend pitch, loudness or ring; three gate modes [snippet](https://www.perfectcircuit.com/buchla-music-easel-modern-edition.html), [snippet](http://fluxmonkey.com/historicBuchla/208-programsource.htm).

**Famous for.** Morton Subotnick *Silver Apples of the Moon*; Suzanne Ciani's 1975 concerts on a Buchla 200 [snippet](https://suzanneciani.bandcamp.com/album/buchla-concerts-1975). That the first was made on Buchla's instrument is [memory].

**Signal path.**

```
second oscillator (sine, triangle, square, saw; ratio or free Hz) -> pitch | loudness | ring of the first
first oscillator (sine) + offset (Lean) -> five-cell folder at 2x with two-step antiderivative smoothing -> soft low-pass (Shade)
   -> light-controlled gate: Tone | Both | Level   <- strike (1 to 10 ms burst, by velocity) + hold (Sustain, pressure) + own pulser
   -> pan, small spring -> out.   Eight notes.
```

The pulser restarts the strike by itself, 0.2 to 30 Hz, per note, faster under pressure if chosen. No step sequencer: Movement has one.

**Eight macros:** Fold, Lean, Bend (depth of the second oscillator), Ratio, Strike, Ring (how long the light fades), Shade, Space.

**Pressure** (default *Hold the gate open*): the note is a pluck when tapped and a held tone when leaned on; this is the most natural pressure mapping in the whole suite. Choices: Gate, Fold, Bend, Pulser speed. **Slide** (default *Fold*). Choices: Fold, Lean, Ratio in whole steps, Ring.

**Targets.**

| What | Target |
|---|---|
| Harmonics at 55 Hz against the table | 0.5 dB down to -30 dB |
| Alias at full fold | -95, -78, -60, -47 dB at 110, 440, 1002, 2490 Hz were measured by the MIT project at 2x [read](https://github.com/rgeissen/schwung-fivefold); aim for -60 dB at 2.5 kHz with 4x above 1 kHz |
| Gate rise, then fall by half | 2 to 3 ms, then 15 to 40 ms at the shortest Ring |
| Colour of the tail | brightness (spectral centre) falls at least one octave while loudness falls the first 12 dB |
| Memory | ring after a 2 s hold at least 1.5 times that after a tap |
| Level across Fold | within 3 dB |
| Load, eight notes | 12 % of a core |

**Picture.** One cycle of the real wave between five faint lines, the fold thresholds; every pleat over a line is shaded. Around it a shutter, open as far as the light is on. It answers: how folded, how open?

**Rights.** The folding circuit is from around 1970, long out of patent [memory]. "Buchla" and "Music Easel" are product names: avoid. The MIT project may be studied with credit; our own code follows from the published formula.

### 4.5 Pegboard: patch with pins

After EMS VCS3 and Synthi, ARP 2600, MS-20. Last, because it needs a new kind of state in the framework.

**Why people love it.** Everything can drive everything, also at audio rate and also itself. Accidents are the instrument. The Synthi made it small and visual: 16 by 16 holes and a joystick.

**Circuit facts.**

| Fact | Mark |
|---|---|
| VCS3: three oscillators, noise, ring modulator, spring; pin matrix of 16 by 16, pins with tolerances; joystick | [snippet](https://emssynthesisers.co.uk/emsprods.html), [snippet](https://thesynthsource.com/ems-synthi-aks/) |
| VCS3 envelope: attack, on, decay, off; repeats by itself unless Off is at maximum | [snippet](https://thesynthsource.com/ems-synthi-aks/) |
| VCS3 filter: ladder of diodes instead of transistors. The stages load each other, so the poles lie apart. Slope reported as 12 dB in the first octave and then 18 dB, elsewhere as 24 dB | [snippet](https://www.musicradar.com/news/vintage-music-tech-icons-EMS-VCS3), model [snippet](https://dafx.de/paper-archive/details/y9N6dG2Rw_L1-hVzFviCrw) |
| ARP 2600: works without cables, cables override; spring reverb; first filter a ladder, then a design whose top stops at 11 to 12 kHz | [snippet](https://dl.arturia.net/products/arp2600v/manual/ARP_2600_V_Manual_3_0_0_EN.pdf) |
| MS-20: high-pass then low-pass, both sing. The early chip has diodes in the forward path, the later one only in the resonance | [snippet](https://www.soundonsound.com/reviews/korg-ms20), diodes [read](https://github.com/acobley/FilterDrum-VSTi) |
| MS-20 high-pass slope: 6 dB in one review, 12 dB in another | [snippet](https://en.wikipedia.org/wiki/Korg_MS-20), not settled |
| MS-20 signal processor: outside sound through band filter to follower, pitch and trigger | [snippet](https://www.soundonsound.com/reviews/korg-ms20) |

**Famous for.** Pink Floyd "On the Run": eight notes typed into the sequencer, sped up to 165 BPM, filter moved by hand, noise pulses as hi-hat [snippet](https://en.wikipedia.org/wiki/On_the_Run_(instrumental)). ARP 2600: Edgar Winter "Frankenstein", R2-D2's voice (Ben Burtt with his own) [snippet](https://en.wikipedia.org/wiki/ARP_2600). MS-20: Mr. Oizo "Flat Beat", OMD "Bunker Soldiers", DAF [snippet](https://www.theransomnote.com/music/featured-music/the-synths-behind-the-songs-korg-ms-20-v/). Daft Punk "Da Funk" is usually named, but not settled [snippet](https://reverbmachine.com/blog/daft-punk-homework-synth-sounds/).

**Signal path.** Sources (rows): oscillators 1, 2, 3, noise, ring, filter, envelope, spring, held random, input, key, finger. Goals (columns): pitch 1, 2, 3, width, ring A, ring B, filter in, cutoff, amplifier in, amplifier level, spring in, envelope start. A grid of 12 by 12, everything at audio rate, feedback allowed with one sample of delay. Default pins already make a sound; the player adds and removes.

**The obstacle.** 144 pins do not fit into 64 parameters. Pins must be saved with the session but not offered to the host, the way Movement settings are [repo: DECISIONS.md]. That is a small extension of the framework plus a tested file format. Knobs stay ordinary parameters.

**The input.** The framework already offers a sidechain bus to instruments (`main_thread.rs`, `Kind::Instrument`) [repo], but no instrument uses it. Check in Live first; if it fails, the input row goes.

**Eight macros:** Cutoff, Resonance, Spread (pitch between oscillators), Rate (oscillator 3), On, Decay, Tangle (level of all pins that close a loop), Spring.

**Pressure** (default: the Finger row, so the player's pins decide; default pin to cutoff). **Slide**: second joystick axis; bend is the first.

**Targets.** Any 20 random pins, 1000 patches: peak under -3 dBFS and always finite. Diode ladder: rolls off 10 to 14 dB in the first octave above cutoff and 16 to 20 dB in the next. Envelope cycle time within 1 % of the sum of its parts. Pins: levels vary by a fixed plus or minus 5 % per hole (Age). Load of one voice 6 %, four voices 15 %. A pin set or pulled fades over 5 ms.

**Picture.** The board itself: a grid with pins, each glowing with the signal passing through it now. It is control and picture at once.

**Rights.** Do not copy the EMS panel or its colours, nor the ARP or Korg drawings. EMS, ARP, Korg are trademarks [memory].

---

## 5. Extensions

### 5.1 Vesper: seven additions

35 parameters now, 46 after. All new controls off or neutral by default, so the 30 presets keep their sound.

| # | Add | Detail and numbers | Serves | Test |
|---|---|---|---|---|
| 1 | **Chorus**: Off, I, II, Both; plus Hiss | One triangle, right side opposite. I: 0.513 Hz, II: 0.863 Hz, delay 1.66 to 5.35 ms; Both: 9.75 Hz, 3.3 to 3.7 ms, mono. 256 stages, clock near 70 kHz, no compander [read](https://github.com/pendragon-andyh/Juno60) | Juno, Polysix, Synthex | wobble 6.5, 11.0 and 13.5 cents each way [computed from these figures] |
| 2 | **Low cut** before the filter | 6 dB per octave, off to 5 kHz. Juno-60 steps: off, 154, 339, 720 Hz; Juno-106 adds a bass lift of 6 dB below 65 Hz; Jupiter-4 40 Hz to 5 kHz [read](https://github.com/pendragon-andyh/Juno60) | Juno, Jupiter | slope 5.5 to 6.5 dB |
| 3 | **Oscillator 1 to filter** and **to pulse width**, at audio rate; **Oscillator 1 slow** (becomes an LFO, separate per note) | On the Prophet-5 filter envelope and oscillator B reach oscillator A's pitch and pulse width and the filter [snippet](https://sequential.com/wp-content/uploads/2021/02/Prophet-5-Users-Guide-1.3.pdf). Vesper has envelope to pitch and FM already, with the oscillators the other way round | Prophet-5, Pro-One | 440 Hz on a 2 kHz cutoff: sidebands as computed for the linear filter within 1 dB; pitch unmoved |
| 4 | **Sweep 12 dB**: low-pass through notch to high-pass on one knob | The SEM filter: state-variable, 12 dB, does not sing [snippet](https://www.soundonsound.com/reviews/tom-oberheim-sem) | SEM, Four Voice, OB-6 | notch deeper than -40 dB at the middle |
| 5 | **Chopped saw** as a wave: a saw cut by a pulse of moving width; Pulse motion gets a **rate** | The "What the" patch of the Alpha Juno: pulse-width-modulated saw and pulse in step, sub two octaves down, pitch envelope, chorus [snippet](https://en.wikipedia.org/wiki/Hoover_sound) | hoover | alias below -80 dB at 2 kHz |
| 6 | **Sub: one or two octaves** down; **pitch sweep on both** oscillators | as above; SH-101 has the same two octaves | hoover, SH-101 | |
| 7 | **Filter release** of its own; **Drift also stretches the tuning**: a fixed error per voice of up to about 3 cents per octave away from middle C | Reports: offsets are stable, and voices part more towards the ends of the keyboard [snippet](https://forum.sequential.com/index.php?topic=5631.0). The 3 cents are my proposal, no measurement found | Prophet-5, OB | spread at C7 at least twice that at C4 |

Trade-off in 1: opposite sweeps leave a hole of about 12.7 dB near 150 Hz in mono, which is why Sway avoids them [repo: sway/NOTES.md]. In Vesper take the original opposite sweep and pass everything below 180 Hz dry; test that a 150 Hz tone loses under 1.5 dB in mono.

Not needed: rounder attack curve (1.5, conclusion 5), ladder per stage, a third oscillator (that is Stoke), a second layer (that is Burnish).

### 5.2 Nettle: one line of behaviour

On the TB-303 accents charge a capacitor that has no time to empty, and the Resonance knob also sets how strongly that sweep acts [snippet](https://www.firstpr.com.au/rwi/dfish/Devil-Fish-Manual.pdf). In Nettle the reach of the accent is fixed at 22 semitones times Accent (`ACCENT_REACH`) [repo]. Multiply it by 0.6 + 0.8 times Resonance (my numbers), so the default stays close and high Resonance leaps further. Reference values: slide 60 ms, normal decay 200 to 2000 ms, accented decay 200 ms, feedback high-pass 150 Hz [read](https://github.com/maddanio/open303). Nettle uses 70 ms, 30 to 3000 ms, at most 180 ms and 110 Hz: fine.

### 5.3 Sluice: the howling pair

One new type, "Howling pair": high-pass and low-pass in series, both ringing through diodes; Offset sets the distance between them. Sluice already has the sidechain, the follower and the drive, so it becomes the MS-20 signal processor that people used on drums and guitars. This makes `DiodeSvf` earn its place.

### 5.4 Hearth: three resonators

Three ringing band-passes side by side after the strings, with one slow sweep moving all three. Polymoog's "Vox Humana" is described as three parallel formant bands under a saw and a pulse with separate slow wobbles [snippet](https://forum.moogmusic.com/t/polymoog-280a-vox-humana/7530); the Korg PS-3100 has three resonators behind 48 small voices [snippet](https://www.soundonsound.com/reviews/korg-ps3100). Ranges are my proposal: 100 to 1000 Hz, 300 to 3000 Hz, 900 to 9000 Hz, gain up to 18 dB. Do not claim the true Polymoog frequencies: I did not find them.

### 5.5 Burnish M for Push without a computer

Push 3 standalone runs Max for Live but no plugins [repo: DECISIONS.md], and there is no analogue-style polysynth among our 45 devices. Four to six notes, one filter pair per layer, no chorus. Build it only after Burnish has been heard and liked.

---

## 6. Presets by technique

Names describe the sound, never the machine or the song. No melody from a recording in demos or descriptions.

| Bank | In | Heard on | Recipe |
|---|---|---|---|
| Sync leads (4) | Vesper; later Stoke | "Fletch Theme", "Release the Beast" [read](https://www.alphaxiv.org/abs/2608.27648) | Sync on, oscillator 2 at +7 to +19, Pitch sweep 0.4 to 0.8, fall 300 to 900 ms; pressure on pitch sweep |
| Brass that opens under the finger (5) | Vesper; Burnish | Van Halen "Jump" [snippet](https://en.wikipedia.org/wiki/Jump_(Van_Halen_song)) (sources disagree on OB-X or OB-Xa); Blade Runner | Two saws 8 to 12 cents apart, attack 20 to 60 ms, filter rise a little slower than loudness, resonance under 0.15 |
| Voices moving voices (5) | Vesper after 5.1 | Prophet-5 clangs, sirens, "talking" basses | Oscillator 1 to filter 0.2 to 0.5, ratio 2 or 7 semitones, fast fall |
| One oscillator and a chorus (6) | Vesper after 5.1 | Juno pads, basses | One saw + pulse, sub 0.3, low cut at 154 Hz, Chorus I; noise under 0.05 |
| Notch sweeps (3) | Vesper after 5.1 | SEM pads, Four Voice | Sweep near the middle, slow, 6 pairs, wide |
| Hoover (3) | Vesper after 5.1 | Second Phase "Mentasm" [snippet](https://en.wikipedia.org/wiki/Hoover_sound) | Chopped saw, pulse motion 3 to 6 Hz, sub two octaves down at 0.6, pitch falls 5 to 12 semitones, Chorus II |
| Broken chord in random order (2) | Vesper with Rungs | "Rio": Jupiter-4 arpeggiator, random [snippet](https://gearspace.com/board/electronic-music-instruments-and-electronic-music-production/577407-duran-duran-rio-arrpegiator.html) | Sixteenths, random, three octaves, short fall |
| One note, four oscillators in turn (2) | Vesper with Rungs | Mono/Poly [snippet](https://www.vintagesynth.com/korg/monopoly) | Voice rotation with four different detunes; Vesper already rotates its voices |
| Delayed sixteenths (3) | Stoke with an echo; as a Kit | "I Feel Love" [snippet](https://en.wikipedia.org/wiki/I_Feel_Love) | Dry left, one repeat of a sixteenth right, short fall, cutoff moved by hand |
| Pedals (3) | Stoke | Taurus, Genesis [snippet](https://thesynthsource.com/moog-taurus-story/) | Two saws an octave apart at unequal level, slow beat 0.3 Hz, cutoff 200 Hz |
| Whine, growl, scream (4) | Stoke | G-funk lead; feedback trick | One saw with glide 80 ms; oscillator 3 on the filter; Stoke 40 to 70 % |

---

## 7. Evidence for the rest of the field

Instruments with a brief above are not repeated.

| Instrument | What makes the sound | Used for, heard on | Verdict |
|---|---|---|---|
| **Moog modular** | Ladder 24 dB low-pass (904A), high-pass (904B), coupler for band and notch; fixed filter bank of 12 bands, 125 to 5600 Hz in half octaves, 12 dB per octave, plus shelves [snippet](https://modularsynthesis.com/moog/914/914.htm), [snippet](https://www.perfectcircuit.com/signal/vintage-moog-modular-filters) | *Switched-On Bach*: one line at a time on eight tracks, about 1100 hours [snippet](https://reverb.com/news/wendy-carlos-pioneering-moog-synthesis-switched-on-bach) | Stoke; the bank is not worth a plugin |
| **Prophet-5** | Revisions 1 and 2 with SSM2040 filters, revision 3 with CEM3320; envelopes change with the chips [snippet](http://www.analoguerenaissance.com/rev-1/). CEM3310 envelopes aim at about 6.5 V for a 5 V peak (1.3 times), figures from a modern copy of the chip [snippet](https://electricdruid.net/product/as3310-vcadsr/) | Talking Heads "Burning Down the House", Radiohead "Everything in Its Right Place" [snippet](https://www.theransomnote.com/music/playlists/the-songs-behind-the-synths-prophet-5/) | Vesper 3 and 7 |
| **OB-X, OB-Xa, OB-8** | OB-X: discrete 12 dB low-pass. OB-Xa: two CEM3320, 12 or 24 dB [snippet](https://oberheim.com/wp-content/uploads/2023/06/OB-X8-Manual-V2_1.pdf) | "Jump"; Prince "1999" (weak source); Rush "Tom Sawyer" [memory] | Covered |
| **Four Voice** | Four complete SEM modules | "Birdland": bass or horns, sources differ; Lyle Mays "Phase Dance" lead [snippet](https://www.soundhouse.co.jp/en/contents/column/index?post=1471) | Vesper 4 |
| **Matrix-12, Xpander** | Four-pole chip with every stage tapped: 15 responses by mixing taps [snippet](https://electricdruid.net/multimode-filters-part-2-pole-mixing-filters/) | Deep modulation, evolving pads | Later |
| **Jupiter-8** | Filter chip of four transconductance stages, 24 or 12 dB; two oscillators with cross modulation and sync; separate high-pass that does not ring; one envelope can be inverted [snippet](https://amsynths.co.uk/2022/04/06/all-about-the-ir3109-chip/), [snippet](https://en.wikipedia.org/wiki/Roland_Jupiter-8) | "Thriller", "Axel F"; "Hungry Like the Wolf" disputed [snippet](https://equipboard.com/posts/roland-jupiter-8-guide) | Vesper 2 |
| **Juno-60 envelope** | Attack 1 ms to 3.25 s (0.24 s in the middle), aims 1.58 times above its goal; decay and release 2 ms to 19.8 s (0.98 s in the middle) [read](https://github.com/pendragon-andyh/Juno60) | House and synth-pop basses | Vesper's ranges cover it |
| **Memorymoog** | 18 oscillators, coloured mixer, discrete ladder; resonance stays even over the range [snippet](https://greatsynthesizers.com/en/review/moog-memorymoog-top-vintage-synth-with-18-vcos/) | Brass, organ-like pads | Stoke, six notes |
| **Mono/Poly** | Four oscillators, stacked, shared between keys, or taking turns under the arpeggiator; one can drive the other three by sync or cross modulation [snippet](https://www.muzines.co.uk/articles/korg-mono-poly/4247) | Techno sequences | Presets with Rungs |
| **Polysix** | One oscillator per voice, chorus, phaser and ensemble on board; unison and chord memory [snippet](https://www.soundonsound.com/reviews/korg-polysix) | Strings, soft pads | Vesper 1, or Vesper with Sway's Ensemble |
| **Elka Synthex** | Two digitally steered oscillators, sync, cross pulse width, ring, multimode filter, chorus; the laser harp is a synced oscillator moved by glide [snippet](http://stereoklang.se/blog/creating-the-classic-jean-michel-jarre-laser-harp-sound) | Jean-Michel Jarre | Preset in Vesper |
| **OSCar** | Two 12 dB filters with adjustable separation, meant to be overdriven; built after players sent solos through fuzz boxes [snippet](https://www.soundonsound.com/reviews/oxford-synthesizer-company-oscar) | Ultravox "Love's Great Adventure" | Sluice Offset plus drive |
| **Polivoks** | 12 dB filter from two op-amps and six resistors that uses the op-amps' own capacitance; rough, unstable resonance [snippet](https://www.soundonsound.com/reviews/formanta-polivoks-synthesizer) | Industrial, modern techno [memory] | Skip; perhaps a filter type in Stoke |

**Free competition.** OB-Xf (GPL) had version 1.1 with MPE this month [snippet](https://synthanatomy.com/2026/12/surge-synth-team-ob-xf.html). Surge XT (GPL) offers ladder, K35 and OB-type filters [memory]. Ableton's Drift is a two-oscillator subtractive synth with per-voice drift and MPE [snippet](https://www.ableton.com/en/manual/live-instrument-reference/). So another plain two-oscillator polysynth has little to offer; pressure, overload, folds and pins do.

**Pressure on Push.** The pads can send MPE, polyphonic or mono aftertouch [snippet](https://www.ableton.com/en/push/manual/); a later firmware lets polyphonic aftertouch rise from zero instead of jumping in [snippet](https://www.ableton.com/en/release-notes/push-12/). A forum remark worth keeping in mind: aftertouch without travel is hard to control in fast playing [snippet](https://www.kvraudio.com/forum/viewtopic.php?p=7888423). So let velocity do the first 100 ms and pressure the rest.

---

## 8. Rights

| Matter | Finding |
|---|---|
| Circuits | All instruments here were sold between about 1964 and 1990. Patents filed with them have run out under the 20-year term [memory; I could not open a patent office]. |
| Newer methods | I found no patent in force on the methods proposed here, but the search was shallow because Google Patents was refused. The open risk is in **digital modelling** methods from the last 20 years by large makers. Use published academic methods, as planned. |
| Names | Moog, Minimoog, ARP, Buchla, Oberheim, Prophet, Jupiter, Juno, Korg, EMS and so on stay out of product names, presets, tags and store text. In research files they are fine. |
| Looks | Roland registered the *appearance* of the TB-303 and TR-808 as trademarks in Germany in 2019 [snippet](https://cdm.link/roland-303-808-trademarks/). Keep our own pictures; never the silver box with its row of keys. |
| Code studied | MIT: pendragon-andyh/Juno60, maddanio/open303, rgeissen/schwung-fivefold, acobley/FilterDrum-VSTi. If any code or table is taken over, add it to NOTICE.md; the folding constants come from a paper and are credited to its authors. |
| Code avoided | GPL: Surge XT, OB-Xf, Vital, Odin 2, Cardinal, and KaloKorg-M20s (I deleted that copy unread when I saw its licence). LGPL: the Huovilainen file in ddiakopoulos/MoogLadders. |
| Presets | None copied. The recipes in section 6 are written from the description of a technique. |

---

## 9. What I could not find out

**Refused by the network** (not worked around): patents.google.com, soundonsound.com, electricdruid.net, timstinchcombe.co.uk, voicecomponentmodeling.com, blog.thea.codes, firstpr.com.au, rhodeschroma.com, aaltodoc.aalto.fi, mdpi.com, en.wikipedia.org, and other hosts named in reports 03 and 04. The scholarly search service also denied access. Links to these sites above are therefore `[snippet]`.

**Open questions, with what would settle them:**

1. Slope and peak of the CS-80 filters, and the speed range of its ring modulator. *J. Haible's analysis and the service manual.*
2. Slope of the VCS3 filter (18 or 24 dB) and how much bass it keeps. *Fontana and Civolani, IEEE TASL 2010.*
3. True slope of the MS-20 high-pass. *Stinchcombe's 46-page study.*
4. Measured spread between voices in cents for a Prophet-5 or OB. *Voice Component Modeling.* Our 3 cents per octave is a guess.
5. Resonator frequencies of Polymoog and PS-3100. *Service manuals.*
6. Fall time of the lamp in a Buchla gate. I have a datasheet and one bench figure (18 ms and 35 ms); the often quoted quarter of a second is only [memory].
7. Which Oberheim is on "Jump", which synth on "Da Funk" and "Hungry Like the Wolf". Sources disagree. Do not state them.
8. Whether Live passes a sidechain to a VST3 instrument, which Pegboard's input row needs. *Five minutes in Live.*
9. Whether any of this sounds right. Every target here is a number; the owner's ears on Vesper's chorus and on the first Burnish prototype should decide whether the order in section 2 stands.

**Not covered here:** string machines beyond the two above, digital and hybrid classics (PPG, DX7, D-50, Prophet VS), drum machines, and electric pianos. They belong to other reports.

---

## 10. Sources

Opened and read:

- S. Bilbao, nonlinear Moog ladder equations and stability, 2021, https://www.alphaxiv.org/abs/2104.04376
- Roth and others, oscillator sync, DAFx26, https://www.alphaxiv.org/abs/2608.27648 (CC BY)
- Juno-60 measurements, https://github.com/pendragon-andyh/Juno60 (MIT)
- Open303, https://github.com/maddanio/open303 (MIT)
- 5Fold, Buchla 259 folding with the constants of Esqueda and others, DAFx-17, https://github.com/rgeissen/schwung-fivefold (MIT); the paper itself, https://www.dafx17.eca.ed.ac.uk/papers/DAFx17_paper_82.pdf, was not opened
- FilterDrum, MS-20 filter, https://github.com/acobley/FilterDrum-VSTi (MIT)
- Licence tables only: https://github.com/ddiakopoulos/MoogLadders and https://github.com/grame-cncm/faustlibraries
- Rare Soviet synths, read-me only, https://github.com/ernie-bird/rare-analogue-synths-emulated (MIT)
- This repository: README, ROSTER, ROSTER_M4L, DECISIONS, KNOWN_FAULTS, PLUGIN_GUIDE, API.md, research reports 03 and 04, and the code or notes of Vesper, Nettle, Hearth, Sluice, Sway, Mosaic, Satchel and Ember

Seen as search extracts only: every link marked `[snippet]` above.

Own calculations: folder harmonics and ladder comparison were made with short numpy scripts from the formulas printed in 4.1 and 4.4; the conditions stand beside the tables, so they can be repeated.

---

## 11. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | Buchla folding cells and the 1.3 kHz filter after them | rgeissen/schwung-fivefold |
| Holds, opened | Juno-60 envelope, filter and chorus figures | pendragon-andyh/Juno60 |
| Holds, opened | Ladder equations, resonance k = 4r | Bilbao, 2104.04376 |
| Holds, opened | Slide of 60 ms and the 150 Hz high-pass in the feedback path | maddanio/open303 |
| Holds, opened | Later MS-20 filter: diodes sit in the resonance path; aliasing figures | acobley/FilterDrum-VSTi |
| Corrected | "Level stays between 1.5 and 2.1 V" in the folder: it is 1.42 to 2.19 V over a full sweep | recalculated from the formula in 4.4 |
| Limited | The stability proof covers a still circuit without input, not fast modulation | same paper |
| Corrected | A new entry at the end of a choice list also moves automation in VST3 | clap-wrapper 0.18.0 |
| Clarified, searched | US 3,974,461 is Luce's later pulse-switched filter, not the ladder patent | till.com digest |

**Still open:** no patent office page could be opened. The Buchla constants were checked in the MIT project that quotes the paper, not in the paper.
