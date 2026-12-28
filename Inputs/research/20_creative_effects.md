# 20. Creative effects: everything in Komplete's effects folder, and the playful side of iZotope

*28 December 2026. Builds on reports 02, 04, 09, 10, 13, 14, 15, 18 and 19 and does not repeat them. Mixing and mastering tools are named here only where Komplete sells them as effects.*

**How to read the marks.** `[read]` I opened the source. `[snippet]` I saw only a search result; the search tool writes its own digest, so details can be wrong. `[measured]` I calculated or ran it for this report; the method stands beside it. `[ours]` read in our own repository. `[memory]` not looked up. `[judgement]` my opinion. The makers' own sites refused me, so **no manual of any product below was opened** (section 7).

Product names appear only to say what ours is comparable to. None may go into a plugin, preset, tag or picture.

---

## 1. Conclusions

1. **We already have most of this.** The table has 45 rows for 63 products (Guitar Rig and Stutter Edit take several rows). Seven rows are covered. Eight need only presets or racks. 16 ask for an extension of a plugin we have, one for a Max device. Ten rows lead to just five new things. Two belong in the shared framework. One we should refuse.
2. **The real hole is playing effects by hand.** In The Finger and Stutter Edit you hold a key and the sound changes. None of our 41 effects can receive a note `[ours]`. One change to the framework opens this, and it also makes pressure and slide useful in effects, where today they do nothing.
3. **People miss what was taken away.** The new Trash lost the drawn curve, the dynamics and the delay of Trash 2. Iris 2 and BreakTweaker were discontinued in 2022 `[snippet]`. In 2026 iZotope, Plugin Alliance and Native Instruments went to three different owners `[snippet]`. "It is open, so nobody can take it away" is a true and strong thing to say about our versions.
4. **The five best new things**, with briefs in section 4:

   | | Working name | In one line | Value | Effort |
   |---|---|---|---|---|
   | 1 | **Handful** | Sixteen effects under sixteen pads. The order you press them is the order of the chain, pressure is how much | 9 | 7 |
   | 2 | **Whittle** | Distortion whose curve you carve by hand, per band, with a resonating body behind it | 9 | 6 |
   | 3 | **Understudy** | Sing, hum or play one line; a synth plays it with you, in key, with your loudness and your vowels | 8 | 6 |
   | 4 | **Posy** | An instrument made of pieces cut out of spectrograms. Pressure opens the cut, slide moves between pieces | 8 | 8 |
   | 5 | **Cloister** | An old digital hall: slow build, wandering pitch, grain that grows inside the tail, and a pre-delay that sings | 7 | 6 |

   Build 1 to 3. Posy waits for shared parts that reports 09, 10, 18 and 19 already ask for. Cloister must first win a listening test against two presets, because report 13 judged that presets are enough.
5. **Two shared parts are worth more than any single plugin.** *Reach*: every effect gets a low and a high limit, and works only between them. *Corners*: put four sounds in the corners of a square and move between them. Reach would serve all 41 effects, Corners all 70 plugins. They answer FXEQ, Molekular, Neoverb's pad and half of Guitar Rig's toolbox. Report 18, written at the same time, reached Corners independently and has the brief (18, 4.1). That two separate surveys end at the same place is a good sign.
6. **Do not build an effects container.** Live's Racks do it, and Live 13's beta adds a three-band rack, a mid/side rack and 32 macros `[snippet, S1]`. Ship finished racks instead.
7. **Three legal points need a specialist before release.** (a) A patent on "gestures" over repeated slices, shown as active until October 2030, stands close to one behaviour of our **Scatter**. (b) iZotope's masking patents: Berth avoids comparing two signals on purpose, but **Clearing, Orchard and Lantern** do compare source and tail. (c) The played-effects design must stay on the safe side of (a). Section 6 has the details and a way round each.
8. **Nothing here has been heard.** Every judgement about our own plugins comes from their notes and measurements.

---

## 2. What to do, in order

Value: what a working musician gains. Effort: for this code base. Both 1 to 10, `[judgement]`. An asterisk marks work already briefed in another report.

| # | Work | Kind | Serves | Value | Effort |
|---|---|---|---|---|---|
| 1 | Legal look at Scatter's joined steps and at source-against-tail ducking | check | 7 (a) and (b) | 9 | 2 |
| 2 | **Reach**: Low limit and High limit in every effect, one word list | framework | FXEQ, crossover mix, "leave the low end alone" (14 different names today, report 15) | 8 | 4 |
| 3 | **Notes into effects**, plus sixteen Hold switches as normal parameters | framework | The Finger, Stutter Edit 2, vocoder played from keys, chord flanger, tuned rings | 9 | 5 |
| 4 | **Handful** | new | The Finger, played side of Stutter Edit 2 | 9 | 7 |
| 5 | **Whittle** | new | Trash 2, Trash, Dirt | 9 | 6 |
| 6 | Scatter: repeats that become a pitch, tuned to the song; own length per lane | extend | BreakTweaker, micro edits | 7 | 4 |
| 7 | **Understudy**, together with *Mouth in Graft** (13, 5.7) | new | The Mouth, VocalSynth 2, Harmonic Synthesizer, Oktaver | 8 | 6 |
| 8 | Sway: flanger tuned to a chord, voices scanned one by one | extend | Flair | 6 | 4 |
| 9 | Skew: sidechain as carrier, radio reception that drifts off station | extend | Freak | 7 | 4 |
| 10 | Spiral: peaks as well as notches; movement at audio rate | extend | Phasis, Mobius Filter | 6 | 4 |
| 11 | Orchard: loud notes to one echo, quiet notes to another; duck by band | extend | DDLY, Cascadia, Replika XT | 6 | 4 |
| 12 | **Corners*** (18, 4.1): four sounds, one square | framework | Molekular, Trash, Neoverb, and eight synths in 18 | 9 | 4 |
| 13 | Places and Backline: load impulse responses and open amp models | extend | Reflektor, Guitar Rig's loader and amps | 8 | 7 |
| 14 | Keepsake: record player stops and starts, unsteady clock | extend | Vinyl, Bite | 5 | 3 |
| 15 | Twelve racks and about 30 presets (section 5) | presets | Guitar Rig as sound tool, Supercharger, Solid, tube EQs | 7 | 3 |
| 16 | **Cloister**, after the listening test | new | RC 24 and 48, Raum, R2, R4 | 7 | 6 |
| 17 | **Posy**, after `ct-bank`* (09) and audio in the state* (10; 18, 4.3; 19) | new | Iris 2 | 8 | 8 |
| 18 | Ember: add only where the spectrum is empty | extend | Plasma | 5 | 5 |

Rows are in the order of building, not of value. Rows 2, 3 and 12 should come before the first public release: they add parameters to many plugins, and saved automation depends on the parameter list `[ours, 09]`.

---

## 3. Every product

**Do** uses the seven actions of the work order: covered, presets only, extend, new, Max for Live, framework, refuse. **V** is value, **E** is effort. Facts are `[snippet]` with sources in section 8, unless marked. "Loved" and "complaints" are what reviews and forums say; most reviews are short and friendly, so read "loved" with care.

### 3.1 Komplete

| # | Product | What it does and why people love it | Complaints | Technique | What we have | Do, and what ours would do better | V | E |
|---|---|---|---|---|---|---|---|---|
| 1 | **Guitar Rig 7 Pro as a rack** (and the free Player): 115 effects and tools, containers, split by band, by mix and by mid/side, modifiers (LFO, envelope, step and analogue sequencer, input level) | Quick sound design on anything, not just guitars | "A plugin inside a plugin"; large | Serial and parallel chains, macro mapping | Live's Racks; built-in movement in every plugin | **Presets only**: twelve racks. Ours open up in Live, every part can be swapped and seen on Push | 6 | 3 |
| 2 | **Guitar Rig amps and cabinets**: 26 amps, learned pedal models, own impulse responses | One box for guitar and bass | Less "feel" under the fingers than the leaders | Neural models, convolution | **Backline**: own circuit-style amp and cabinet. No loading of files; tone knobs weak when driven | **Extend backline**: read open amp models (MIT library, report 02) and impulse responses. Thousands of free community captures would then work | 8 | 7 |
| 3 | **Guitar Rig pitch**: Oktaver (one and two octaves down, one note), Harmonic Synthesizer (sub, octave, square, envelope filter) | A guitar turns into a synth bass | One note at a time, mistracks | Pitch tracking or frequency division | Graft's Follow; Footing makes a sub, for bass only | **New: Understudy** | 7 | 6 |
| 4 | **Guitar Rig delays, reverbs, filters, lo-fi**: Psyche Delay, Quad Delay, Tape Echo, Delay Man, Twin Delay, Grain Delay, Traktor's Delay and Reverb, Resochord, Tape Wobble, Noise Machine, Vintage Vibrato, Kolor, Rotator, Tremolo, Stoned Phaser, Pro Filter | Many flavours at hand | Uneven quality, some date from 2004 `[memory]` | Standard | Orchard, Clearing, Cloudbank, Sympathy, Keepsake, Reel, Ember, Whirl, Tide, Spiral, Sluice | **Presets only**, plus *Climb in Orchard** (13) for the cascades | 5 | 2 |
| 5 | **Loop Machine Pro** | Practice and layering | - | Looper | Live's Looper | **Covered** by Live | 2 | 1 |
| 6 | **Raum** (free): Grounded, Airy, Cosmic; pre-delay under 1 ms to 2 s, synced, with feedback up to 100 % and a limiter; freeze | Drones and pads; the pre-delay as comb, flanger or echo | Not a plain mixing reverb | Delay network inside a feedback delay | Clearing (dense, freeze), Lantern, Stillness. No feedback around the pre-delay | **New: Cloister** (*Return*). Ours tunes the return to notes | 7 | 6 |
| 7 | **Replika, Replika XT**: Modern, Vintage Digital, Analogue, Tape, Diffusion; seven effects, partly inside the loop; two delays; ducking | Simple, covers most needs | Diffusion cannot be combined with other modes; fixed modulation shape; no ducking with two delays; no multitap | Delay line with a treatment in the loop | **Orchard**: up to eight taps, five characters, diffusion with any of them, ducking | **Extend orchard** (see 33 and 36). Ours already combines what XT keeps apart | 6 | 4 |
| 8 | **Phasis**: up to 12 pairs of peaks and notches; Spread (vowel-like); *Ultra* pushes the movement to audio rate | Goes from phaser to something new | - | All-pass chain, audio-rate modulation | **Spiral**: 2 to 24 equal stages, endless rise and fall. Peaks and audio rate missing | **Extend spiral**: Kind from notch to peak, Rate up to 2 kHz, locked to the song's key. Joins *Lamp in Spiral** | 6 | 4 |
| 9 | **Choral**: four modes, one to three voices | Rich, simple chorus | - | Modulated delay | **Sway**: bucket-brigade, ensemble, space, flanger. **Twin** | **Presets only** | 4 | 1 |
| 10 | **Flair**: standard, through-zero, *Scan*; one to four voices; 24 chords | Flanger that plays chords | - | Combs tuned to notes | Sway has through-zero; **Sympathy** has 24 tuned strings | **Extend sway**: Chord and Scan. Ours takes the chord from the song's scale and later from held keys | 6 | 4 |
| 11 | **Freak**: Radio, Oscillator, Sidechain; one knob from AM to ring to frequency shift; feedback | Called the "jewel in the crown" of its pack | - | Single-sideband modulation, envelope detector | **Skew**: cleaner shifter (-96 dB unwanted sideband), delay loop. No sidechain carrier, no radio | **Extend skew**: Carrier (sine, sidechain), Radio (drift, fading, whistle of a neighbour station) | 7 | 4 |
| 12 | **Bite**: bits and rate, filters before and after, unsteady clock in stereo | Simple and direct | No modulation inside | Sample and hold, quantiser | **Keepsake** (13 to 3 bits, 44.1 to 2.4 kHz), Scatter's Crush, Live's Redux; our movement answers the complaint | **Extend keepsake**: *Clock wobble*, a different error left and right | 4 | 2 |
| 13 | **Dirt**: two diode stages blended, bias, tilt, three routings | Wide range from two knobs | No modulation inside | Waveshaping | **Ember** has a diode and a fold, one stage | **New: Whittle** (two curves, blend, bias) | 5 | 6 |
| 14 | **Driver**: resonant filter into distortion, envelope and audio-rate modulation | Light, wild | Highs hard to control | Filter with FM | **Sluice**: filters, drive, envelope. No audio-rate movement | **Extend sluice**: *Triggers in Sluice** (13, 5.8) | 5 | 5 |
| 15 | **Transient Master** | Three knobs, instant drums | Hardware maker's own version sounds smoother to one reviewer | Difference of two envelopes | **Snap**: also splits hit from body and by band | **Covered** | 4 | 1 |
| 16 | **Solid EQ, Solid Dynamics, Solid Bus Comp** | Desk workflow, glue | Ageing | Console equaliser, VCA compressor | Contour, Latch, **Squeeze** | **Presets only** (console glue is in 13, 3.2) | 4 | 1 |
| 17 | **Supercharger, Supercharger GT**: one Compress knob, three kinds of saturation, Punch/Gentle/Slam | Drums sound finished in seconds | - | Compressor into saturation, level matched | Squeeze, Ember, Press | **Presets only**: rack "One big knob": Squeeze, Ember, Snap on one macro, with real level match | 5 | 2 |
| 18 | **VC 76, VC 2A, VC 160** | Three famous behaviours, dry blend | - | FET, optical, VCA laws | **Squeeze** glides between clean, optical and FET | **Extend squeeze**: *Laws in Squeeze** (13, 5.4) | 6 | 4 |
| 19 | **Passive EQ, Enhanced EQ, Vari Comp** (no longer sold since Komplete 15) | Broad, flattering curves | Heavy on the processor | Passive filters, variable-mu | Contour; passive curve preset (13) | **Presets only**, plus the *Rising* law of 18 | 4 | 2 |
| 20 | **RC 24, RC 48**: small and large hall, room, dark; Shape and Spread; Random Hall with Spin and Wander | The sound of records from 1980 to 1995 | - | Loops of all-passes with moving taps, 20 kHz class bandwidth, 12-bit gain ranging (13, S36) | **Clearing** is built to be smooth and unnoticed; two chain presets proposed in 13 | **New: Cloister**, after a test | 7 | 6 |
| 21 | **Reflektor**: convolution without delay, 300 rooms, loads own | Own spaces | Old | Partitioned convolution | **Places**: makes its own rooms, no delay, morph, reverse. Cannot load files | **Extend places**: load a WAV, match its loudness, morph from yours to ours | 7 | 5 |
| 22 | **Molekular**: 35 effects in four slots, 16 modulation sources, morph field with four corners, tuned to scales | Fun, surprising | Heavy; plugin in a plugin; hard to be subtle | Modular effects | Racks of our plugins; movement | **Framework: Corners*** (18, 4.1). Ours morphs any plugin, not just one | 9 | 4 |
| 23 | **The Finger**: every key an effect, up to six at once, order pressed is order in the chain, velocity and wheel | Improvised sets, no menus | Needs a host inside; shows its age | Effect stack on a ring buffer | **Scatter**: same family, but programmed, no notes | **New: Handful** | 9 | 7 |
| 24 | **The Mouth**: sings to scale or keys, drives synth, bass and vocoder; beats mode | Quicker than setting up a vocoder | Tuning range of one octave | Pitch tracking, synth, vocoder | **Graft** (Follow), **Chorale** (one voice). Report 18 finds a rack of the two enough (value 5) | **New: Understudy**, after that rack has been tried. What a rack cannot do: a synth with sub and filter that follows loudness and vowel | 8 | 6 |
| 25 | **Effects in the Reaktor library**: Space Master 2, GrainStates FX, FlatBlaster 2 and others, plus thousands from users | Odd, deep, free | Needs Reaktor | Many | Clearing, **Cloudbank** (freeze, 128 grains), Shear, Press | **Covered** in function. We cannot say more: the list was not readable | 3 | 1 |
| 26 | **From Brainworx**: bx_console AMEK 200, bx_masterdesk PRO, bx_glue, bx_XL V3, bx_clipper, bx_enhancer (which edition holds which is disputed) | Finished channel or master in one window; every channel slightly different | - | Channel strips, component tolerances | Contour, Squeeze, Latch, Shear, Ceiling, Press, Breadth, Ember | **Presets only**: racks "Channel" and "Last stop". No mixing plugin from this report | 5 | 3 |

### 3.2 iZotope

| # | Product | What it does and why people love it | Complaints | Technique | What we have | Do, and what ours would do better | V | E |
|---|---|---|---|---|---|---|---|---|
| 27 | **Trash** (2024) **and Trash 2** (support ended 2023): bands with two distortions, *drawn curves*, two filters, dynamics, delay, over 100 "convolve" bodies; the new one has an XY pad, a screaming filter and auto gain | The widest range of any distortion | New one lost the drawn curve, dynamics, delay, equaliser, a band; reported without oversampling; Trash 2 had too many screens | Waveshaping, short convolution | **Ember**: six curves, very clean, level matched. No drawing, one band only, no body | **New: Whittle**. Drawn again, on one screen; a sketch kept false tones below -90 dB even for a wild curve (4.2, at 8x) | 9 | 6 |
| 28 | **Stutter Edit 2, played side**: effects on keys | A whole build-up from one key | Hard to learn; two bars at most; buffer starts from beat 1, not from the press; cannot sit on a send in MIDI mode | Ring buffer, timed effects | Scatter | **New: Handful**. Starts from the press, or from the beat you just missed | 8 | 7 |
| 29 | **Stutter Edit 2, gesture engine**: a stored set of curves runs over a repeated slice | See above | See above | - | Scatter's joined steps come near | **Refuse** while US 8,145,496 is in force | 6 | 7 |
| 30 | **BreakTweaker** (discontinued): steps cut so finely that repeats become a pitch; every lane with its own length and speed | Beats nobody else has | Discontinued; second version announced for 2025, none found | Repeat rate from beat to audio range | **Scatter** repeats, not into pitch. Satchel, Rudiment play drums | **Extend scatter**: *Fineness* up to a repeat of 1 ms, snapped to the scale | 7 | 4 |
| 31 | **Iris 2** (discontinued): draw on a spectrogram, play what is left | Pads nobody can place | Very heavy | Time and frequency mask | **Sieve** (live gate per frequency), **Partials**. No instrument like it | **New: Posy**. Masks are worked out once, so playing costs no more than a sampler | 8 | 8 |
| 32 | **VocalSynth 2**: vocoder, Compuvox, Polyvox, Talkbox, Biovox | Easy, words stay clear | Presets too extreme; no large update | Channel vocoder, linear prediction, pitch shifting | **Graft**, **Chorale**, **Vowel**, Twin | **Extend graft**: *Mouth** (13, 5.7), and held keys once effects get notes. Polyvox: Chorale | 7 | 5 |
| 33 | **DDLY**: loud notes go to one delay, quiet notes to another | A groove answers itself | No presets; status unclear | Level split with smooth crossover | **Orchard** has one path | **Extend orchard**: *Sort by loudness*: hits to the pattern, ghosts to the wash | 6 | 4 |
| 34 | **Mobius Filter**: endless rise or fall, phaser or peak | Tension without end | One trick | Shepard spacing of filters | **Spiral** has Rise and Fall, in time with the song | **Extend spiral**: peaks (row 8) | 4 | 2 |
| 35 | **Vinyl** (free): dust, scratch, warp, year, spin-down | Instant age, free | - | Noise, wow, band limit | **Keepsake**, **Reel** | **Extend keepsake**: *Motor* switch. Reports 10 and 13 want one in Reel and Throw too: one shared module | 5 | 3 |
| 36 | **Cascadia**: tape delay that ducks by frequency, reverse, ping-pong | Echoes stay out of the way | Processor load | Delay, spectral ducking | **Orchard**: ducks in one band | **Extend orchard**: duck in four bands, *after* the legal look (6.2) | 5 | 3 |
| 37 | **Plasma**: saturation that adds only where the spectrum lacks something | Fuller without mud | Weak when pushed; hard to notice | About 16 bands, each with its own drive | **Ember** (Focus, Dynamics), **Press** | **Extend ember**: *Fill*. Show in the picture what was added, so nobody has to guess | 5 | 5 |
| 38 | **Velvet**: de-esser that parts hiss from tone, up to six bands | Cleans without lisp | About 100 ms delay | Tonal and noise split | **Hush** (3 ms), **Balm** | **Covered**. Ours can be sung through | 3 | 1 |
| 39 | **Aurora**: reverb that ducks where it covers the source | Clear, few knobs | Tail comes back suddenly; at high settings it is only quieter | Unmasking | **Clearing**: four bands, no threshold | **Covered**; legal look (6.2) | 4 | 2 |
| 40 | **Equinox, Stratus, Symphony**: natural reverbs up to surround and Atmos | Unnoticed, smooth | Price | Large networks | Clearing. One stereo output only | **Covered** in stereo; no surround | 3 | 1 |
| 41 | **Neoverb**: three reverbs on a blending pad, assistant | Fast depth | Little to learn from it | Blend of three engines | A rack of Places, Clearing, Lantern | **Presets only**: rack "Three depths" on one macro; Corners later | 4 | 2 |
| 42 | **PhoenixVerb, R2, R4, Nimbus**: pure and coloured halls; *Warp* puts compression, overdrive and bits in the reverb | The ones engineers keep | Owners felt abandoned | Modulated networks, dirt inside | Clearing for the pure ones | **New: Cloister** for the coloured ones | 6 | 6 |
| 43 | **FXEQ**: five effects, each drawn by frequency like an equaliser | One window, exact places | Effects themselves are basic; no solo; 10 ms delay | Effect sends weighted by frequency | Clean below and above in Ember; 14 different names elsewhere | **Framework: Reach**. No delay, in every effect, one Listen button | 8 | 4 |
| 44 | **Vocal Doubler, Ozone Imager** (free) | Free, instant width | Sources warn about wide bass in mono | Delay and detune; mid/side | **Twin**, **Breadth** (shows what mono loses) | **Covered** | 3 | 1 |
| 45 | **Excalibur, Spectron** (old): four effect voices that move each other; thousands of bands with their own delay, filter, pan and a spectral morph | Deep; still asked for | Confusing windows; Spectron is gone | Cross modulation; spectral processing | Stillness, Sieve, Cloudbank, Graft, Berth. A delay per frequency is missing in the plugins | **Max for Live**: *delay by frequency* drawn as a line. None of our eleven Max audio effects does it `[ours]` | 4 | 4 |

**Named and left out on purpose.** Nectar, Neutron, Ozone, RX, Relay and Audiolens are mixing tools. Nectar 5 and Photon came or were announced in late 2026 `[snippet]`. bx_oberhausen is a synth, bx_crispytuner a tuner. The spectral side of Absynth and Reaktor belongs to the instrument reports. "Traktor's 12" and "Rammfire" were older bundles `[memory]`; I found nothing about their present state.

---

## 4. Briefs

Common rules for all five: parameter names at most 16 letters; all targets at 48 kHz; Mix 0 is bit-identical; changing any knob on a 1 kHz tone at -12 dBFS adds no click above -60 dBFS; no memory is allocated while playing; seeds are fixed. The five names were compared with our own lists only, not with trade mark registers.

**Pressure and slide in an effect** work only after the framework change in 5.1. Until then loudness, sidechain, the built-in movement and the camera can drive the same knobs. Each brief says what the touch does once notes arrive.

### 4.1 Handful (new effect): sixteen effects under sixteen pads

**What it is for.** Put it on a drum loop, a voice or the whole mix, and play it. No screen needed.

**Signal path**

    in -> ring buffer (8 s) -> slot 1 -> slot 2 ... -> slot 6 -> loudness hold -> out
                                 |  a held pad owns a slot; slots stand in the order pressed

- **Pads.** Notes 36 to 51, the grid of a Drum Rack `[memory]`. Row 1, time: Repeat, Reverse, Half, Stop. Row 2, filter: Low, High, Mouth, Comb. Row 3, dirt: Crush, Burn, Fold, Ring. Row 4, space: Echo, Hall, Freeze, Cut.
- **A slot** is added when a pad goes down and leaves when it comes up. Entering and leaving is a crossfade (*Ease*, 3 ms by default) between the signal before and after that slot, so the other slots never restart.
- **When it starts.** *Grid* Off: at once. Otherwise at the next line. *Catch*: if the pad comes up to 60 ms after a grid line, the effect behaves as if you had been on time, because the ring buffer still holds the beat. For Repeat the slice then starts exactly on the beat. This answers the main complaint about the best-known product, which always counts from beat 1.
- **Cores.** Scatter, Slowtime, Sluice, Keepsake, Ember, Skew, Orchard and Stillness have all of these sounds. Move the small core of each into `ct-dsp` and share it; do not write sixteen again.
- **Sixteen Hold switches** are normal parameters. They work from Push, from a MIDI map, from automation and in AU, where notes may never arrive. 16 + 8 macros + about 20 settings stay under 64.

**Eight macros:** 1 *Depth* (upper limit of all pressure), 2 *Colour* (moves the slide position of every held effect), 3 *Grid*, 4 *Catch*, 5 *Ease*, 6 *Tail* (how long Echo and Hall ring after release), 7 *Output*, 8 *Mix*.

**Pressure and slide.** Pressure is how much, slide is which kind, per pad:

| Pad | Pressure | Slide |
|---|---|---|
| Repeat | how far the original is replaced, 0 to 100 % | length, 1/4 to 1/64, in steps |
| Half, Stop | how far it slows | how fast it gets there |
| Low, High, Mouth, Comb | cut-off distance or amount | resonance, vowel, or note of the scale |
| Crush, Burn, Fold, Ring | drive | rate, brightness or pitch |
| Echo, Hall, Freeze | send level | time, size, blur |

Without pressure, velocity sets the depth. The effect has no stored curves and no "length of a gesture": it lives as long as the finger is down. That is musically better, and it keeps us away from the patent in 6.1.

**Targets**

| Test | Target |
|---|---|
| No pad held | Bit-identical, no delay |
| Grid 1/16, pad pressed anywhere before the line | Effect starts within 1 sample of the line |
| Catch: Repeat pressed 40 ms late | First repeated slice starts on the beat within 1 ms |
| Order: Low then Fold against Fold then Low, saw at 110 Hz | At least 6 dB apart above 2 kHz |
| Press and release of every pad on a 100 Hz sine at -12 dBFS | No residue above -60 dBFS outside the effect's own sound |
| Each effect at Depth 50 % on three test loops | Within 2 LU of the dry loop |
| Six slowest effects at once, 64-sample blocks | Under 15 % of one core, worst block under 40 % |
| Transport stop, all-notes-off, plugin bypass | All slots empty within *Ease* |

**Picture.** The sound is a ribbon running from left to right, drawn from the real signal. Every held pad is a fingertip pressed into it: its place is the order in the chain, its depth the pressure, its lean the slide. After each finger the ribbon really changes, because the signal is tapped there. A thin line enters, a kneaded one leaves. With nothing held it is a plain, quiet band.

**First step.** Before any code: does Live deliver notes from a MIDI track to a VST3 effect on an audio track? The sources disagree (section 7). If not, the Hold switches and a Max device that turns pads into those switches carry the idea.

### 4.2 Whittle (new effect): carve your own distortion

**Why not in Ember.** Ember's promise is one good curve with nothing to think about: six curves in closed form, 24 presets, one screen. Whittle is the workshop. It shares Ember's level match and oversampler.

**Signal path**

    in -> 1 to 3 bands (Linkwitz-Riley) -> drive -> bias -> curve between A and B -> filter -> body -> sum -> level match -> out
                                              ^ loudness of the band moves the place between A and B

- **Curves.** Two for the whole plugin, A and B, nine handles each (18 parameters). Every band chooses its own drive and its own place between the two. If the shared curve block of report 18 (4.3) comes first, keep A and B there and free the parameters. Between handles run cubic pieces. Beyond the ends the curve is flat.
- **No false tones.** A cubic piece has exact first and second integrals, so second-order antiderivative antialiasing needs no table. Recalculate the coefficients only when a handle moves, in 64-bit numbers (report 04, section 2). I tested this for two drawn curves, driven 6 dB past the ends:

  | Curve, test tone | 4x plain | 4x first order | 4x second order | 8x second order |
  |---|---|---|---|---|
  | Gentle, 1.2 kHz | -76 dB | -100 | **-121** | -148 |
  | Gentle, 5 kHz | -62 | -87 | **-112** | -127 |
  | Wild zigzag, 1.2 kHz | -47 | -72 | **-94** | -119 |
  | Wild zigzag, 5 kHz | -24 | -48 | **-71** | **-91** |

  `[measured]`: sum of all false tones below 20 kHz against the harmonics; perfect down-sampling, so the real filter must be at least as good. Use 4x, and 8x when the curve turns more than three times.
- **Filter.** Low, band or high-pass with resonance after the curve. *Scream* feeds a little of its output back into the drive, limited by the curve itself.
- **Body.** A bank of 8 to 24 resonances (`ModalBank` exists) computed from size and material: tin, bottle, crate, pipe, horn, small speaker, sheet, jaw. No recordings, therefore no rights, and *Size* moves them like a real object.
- **Dry path.** Aligned with the oversampler, or the bands comb when mixed.

**Eight macros:** 1 *Drive*, 2 *Shape* (A to B), 3 *Bias*, 4 *Touch* (how much loudness moves Shape), 5 *Body*, 6 *Size*, 7 *Output*, 8 *Mix*.

**Pressure and slide.** Pressure adds Drive, slide moves Shape. A bass line can then growl on the pressed note only.

**Targets.** False tones as in the table, plus 3 dB for the real filter. A straight curve with Body 0 and one band: difference below -120 dB after alignment. Bands add up flat within 0.1 dB. Loudness within 1 LU over Drive 0 to 36 dB, as Ember has it. A lopsided curve leaves less than -60 dBFS of constant offset. Body resonances within 5 cents of the drawn ones. Load under 8 % of a core at 4x with three bands, under 15 % at 8x `[judgement]`.

**Presets to start with (12).** Broken speaker, tin can choir, bass that only growls when hit, wood knock, staircase, one-sided tube, vowel scream, clean low with torn top, almost nothing, folded paper, radio in a bottle, hard left hand.

**Picture.** A solid block of wood seen from the side; its cut edge *is* the curve. You push the edge with a finger and the block gives. The sound comes in below as a thin line and leaves at the right as a thick one. Under the block lie the **shavings**: the real waveform of what was cut away (output minus input). Gentle settings leave dust, hard ones long curls. A person sees at once how much was taken.

### 4.3 Understudy (new effect): a synth that sings along

**Why not in Graft.** Graft needs two sounds and thinks in bands. This needs one voice and thinks in notes. Share the *Mouth* module of report 13 (5.7) between both. **First step:** report 18 judges that Chorale and Graft in one rack replace The Mouth. Build that rack first. If it already feels like playing a synth with your voice, stop there. I expect it will not, because its synth has no sub, no filter that follows the voice, and rounds to semitones only `[ours]`.

**Signal path**

    in (mono sum) -> high-pass 70 Hz -> pitch (YIN) ----> which note? -> synth (2 waves + sub) -> filter -> words -> level -> mix
                                     -> loudness ------------------------------> filter, level
                                     -> voiced or not ----> breath noise
                                     -> resonances (linear prediction) ------------------------------> words

- **Pitch.** Our YIN reads 55 to 988 Hz within 0.13 cents `[ours, 04]`. The limit is time: two periods, so 25 ms at 80 Hz, 18 ms at 110 Hz, 12.5 ms at 160 Hz `[measured]`. Hence a *Range* switch: Low from 70 Hz, Middle from 110 Hz, High from 160 Hz.
- **Hiding the wait.** At an onset the synth starts at once with breath noise and the last note. When the pitch is sure it slides there in 8 ms.
- **Which note.** *Snap* blends from the sung pitch to the nearest note of the scale. A note changes only after the voice is 60 % of the way to the next one, so vibrato does not flicker. *Chord* adds up to three notes from the scale.
- **Synth.** Two waves without aliasing, sub one and two octaves down, `Ladder` filter. The sub is a real oscillator at half the tracked pitch, so it replaces the octave pedal without its warble.
- **Words.** Linear prediction, order 12 at 12 kHz, frames of 20 ms every 5 ms. Two papers I read support the choice: 200 frames a second were "sufficient" in one `[read, P1]`; the other finds that calculating the filter sample by sample beats joined-up frames, and keeps it stable with reflection coefficients `[read, P2]`. Interpolate the reflection coefficients per sample.

**Eight macros:** 1 *Snap*, 2 *Octave*, 3 *Brightness*, 4 *Words*, 5 *Touch* (how far loudness opens the filter), 6 *Thicken* (sub and detune), 7 *Output*, 8 *Mix*.

**Pressure and slide.** The performer's own body plays them: **loudness acts as pressure, the brightness of the vowel acts as slide.** Say "oo" and it is dark, "ee" and it opens. When notes arrive in effects, a held key takes over the pitch, its pressure adds Touch and its slide adds Words.

**Targets**

| Test | Target |
|---|---|
| Synthetic vowel, steady, 80 to 900 Hz, Snap 0 | Synth within 3 cents |
| Onset at 110 Hz, Middle | Right note within 30 ms of the first period |
| Glides over two octaves, 20 examples | Wrong octave in under 1 % of voiced frames |
| Vibrato 5.5 Hz, 50 cents each way, Snap 0 / 100 | At least 80 % of the depth / no note change |
| Words 100 %, sung a e i o u | First three resonances within 8 % (as 13, 5.7) |
| Input over 30 dB of loudness, Touch 0 | Output level follows within 2 dB |
| Silence | Below -90 dBFS after 200 ms, never a stuck note |
| Load | Under 6 % of one core `[judgement]` |

**Picture.** A staircase seen from the side: the steps are the notes of the scale. A thin figure walks up and down freely, at the sung pitch. Its outline is the real spectral envelope, stood upright and mirrored, so it changes with every vowel. A solid figure with the *same* outline always stands on a step. The gap between the two is the correction. Tap a step to take it out of the scale.

### 4.4 Posy (new instrument): cut flowers from spectrograms

**Needs first:** `ct-bank`, sounds the suite computes for itself (report 09), and for people's own files the shared data block with sound in it (18, 4.3) and the file decoder of `ct-sample` (19). With `ct-bank` alone it can already ship with own material and save only numbers.

**Signal path**

    up to 4 sources (30 s in all) -> cut-outs drawn on each -> worked out in the background -> 3 versions of each: tight, as drawn, wide
    key -> reads the versions at the key's speed, loops -> blends them -> envelope -> slow drift -> out

- **The trick.** The mask is applied once, when you change it, and never while playing. A voice is then only a sampler voice with a few reads. Iris was known for its load `[snippet]`; this removes the cause.
- **How sharp to cut.** I masked noise with a window of 4096 samples and a soft edge of 1/12 octave: the sound is down 49 dB at 1/12 octave outside and 99 dB at 1/6. With 1024 samples it is 24 and 58 dB. In time it is the reverse: an edge takes 17 ms with 4096 and 6 ms with 1024 `[measured]`. So use three window sizes: 4096 below 1 kHz, 2048 to 4 kHz, 1024 above. It is offline, so this costs nothing that matters.
- **Cut-outs.** At most 8 per source, each up to 12 corners, plus *Every octave* and *Every harmonic* that repeat a cut upwards. Fixed size, so it can be saved the way movement is.
- **Loudness.** A thin cut is quiet. Match all versions to each other, with at most 24 dB of gain.

**Eight macros:** 1 *Blend* (which source), 2 *Open* (tight to wide), 3 *Start*, 4 *Drift*, 5 *Attack*, 6 *Release*, 7 *Space*, 8 *Level*.

**Pressure and slide.** Pressure is *Open*: press and the pad breathes out from a few partials to the full sound. Slide is *Blend*: from the first flower to the fourth.

**Targets.** Everything selected: identical to the source below -100 dB. A cut and its opposite add up to the source below -100 dB. Leak as measured above, 4 dB allowed. Ready within 0.3 s of the last pen stroke, swapped over 20 ms, never in the audio thread. Tuning within 1 cent. 16 voices under 8 % of a core. Memory: 35 MB for 30 s of sources, three versions, stereo, 32 bit; half of that in 16 bit. A set with 30 s of own mono sound grows by 2.9 MB, or 3.8 MB if written as text, before compression `[measured]`: say so in the window.

**Picture.** Pressed flowers on a page. Each source is a faint spectrogram; what you cut out is solid ink. The four cut shapes stand on stems, as a small bunch. While a note sounds, the shapes swell with the true edges of the mask as pressure opens them, and a fine line walks through each where the voice is reading.

**Relative.** The same module could run live in **Sieve**: a mask that repeats with the bar. That is an extension, cheap after Posy, and I would not build it before.

### 4.5 Cloister (new effect): an old digital hall

**Test first.** Report 13 holds that Clearing plus Keepsake is enough, and wrote both settings (3.2). Set those two presets against a prototype of Cloister and against Clearing alone, same loudness, five sources, at least five listeners, blind. Build it only if it wins on voice and snare.

**Why a preset may not be enough.** Clearing is made to be dense at once (echo density 0.9 after 17 ms) and even `[ours]`. The old halls start thin and swell. And a bit reducer *behind* a reverb roughens everything equally, while a converter *inside* the loop adds a little on each round, so the grain follows the tail down. Calculated for loops of 60 ms: 12-bit gives noise 69 dB under the tail at a decay of 2 s, 10-bit 57 dB, 8-bit 45 dB `[measured]`.

**Signal path**

    in -> band limit -> pre-delay <- Return (limited) -> build: 12 taps under a drawn envelope -> 4 all-passes
       -> ring of 8 (all-pass, wandering delay, converter, bass and treble decay) -> 14 taps -> band limit -> out

- **Build.** *Shape* and *Spread* as published: sound is fed in over a window of time; low Shape puts it at the start, high Shape at the end `[snippet, S30]`. Spread 0 to 250 ms.
- **Wander.** Each delay takes small random steps to new lengths; *Spin* sets how often. A sweep of 1 ms at 0.5 Hz bends the pitch by 2.7 cents, 3 ms at 0.7 Hz by 11 cents `[measured]`. Default at most 6 cents, full at most 25.
- **Age.** Bandwidth from 16 down to 6 kHz and converters from 16 to 8 bits together, all inside the ring. Bits work on a number with an exponent (gain ranging), so quiet tails keep their detail.
- **Return.** Pre-delay 0.5 ms to 2 s, feedback -100 to +100 %. Below about 20 ms it is a tone: 2 ms gives 500 Hz. *Tune* locks it to the scale. A limiter holds it.

**Eight macros:** 1 *Decay*, 2 *Size*, 3 *Build*, 4 *Wander*, 5 *Age*, 6 *Return*, 7 *Output*, 8 *Mix*.

**Pressure and slide.** Pressure raises *Return*, so a chord leaned on starts to sing and falls back when let go. Slide moves *Age*.

**Targets.** Decay time within 5 % at 500 Hz. The energy peak can be set from 5 to 200 ms, within 10 %. Spread of energy per third octave late in the tail at most 7 dB (noise gives 5.6 `[ours]`): coloured but not ringing. Return at 100 % for 60 s: never above -1 dBFS; its tone within 1 % of 1/time. Grain within 3 dB of the figures above. Left and right correlation under 0.3. Load under 8 % of a core `[judgement]`.

**Picture.** A row of round arches seen from the front, going off to the right. Each arch is a later moment of the real tail: its height is the energy, so with *Build* the arches first grow, then shrink. The weight of the stone is the bass. *Age* gives the outline visible steps, as fine as the converter really is. *Wander* makes the columns lean by the true delay error. At thumbnail size: a cloister.

---

## 5. Shared parts, extensions, racks

### 5.1 Framework

- **Notes into effects.** An optional event input per effect (`notes: true`), the touch group (`press_to`, `slide_to`) that instruments have, and voice-less helpers for "last key", "keys held" and "order". First users: Handful, Graft (play the built-in synth), Sympathy and Sway (chord from keys), Skew (pitch of the carrier), Chorale (harmony from keys). CLAP and VST3 allow it `[memory]`. An AU that wants notes must declare itself as a "music effect" `[memory]`; test in Live before promising.
- **Reach.** Two knobs, *Low limit* and *High limit*, in one place of every effect. The wet sound exists only between them; the rest passes untouched. Filters with the same phase on both paths so that the sum stays flat (Breadth's method: change is added to the original, so neutral is bit-exact). Target: flat within 0.1 dB with a neutral effect, no added delay. *Listen* plays the wet part alone. It replaces the 14 names counted in report 15.
- **Corners.** Use the brief in 18, 4.1. For effects add two things. Its dice test each roll with a 300 ms note; an effect needs a short built-in loop instead, and must also reject rolls that change the loudness by more than 6 dB. And delays and reverbs should fade between two settings of *time* and *size*, not slide, or every move bends the pitch.
- **Brightness and Onset** as movement sources (18, 4.2) help effects even more than synths: Handful, Whittle and Understudy all want them.

### 5.2 Extensions, enough to start

| Plugin | New parameters | Targets | Trap |
|---|---|---|---|
| **scatter** | `fineness`: Repeat goes on from 1/64 down to 1 ms; `tune_to`: Off, Song scale, Note; `lane_length` 1 to 16 for the Amount lane | A 2 ms repeat reads 500 Hz within 3 cents, in tune with the scale; length changes only at slice borders, no click above -60 dBFS | Constant pitch per step, no drawn curve over a joined roll (6.1). Repair the known fault that moving *Fade* restarts it |
| **sway** | `chord` (Off, unison, octave, fifth, minor, major, seventh, from scale), `scan` rate, `invert` | Peaks within 5 cents of the notes from 80 Hz up; Scan hands over without a gap over 1 dB | Do not touch the Type list; add new parameters |
| **skew** | `carrier` (Sine, Sidechain), `radio` 0 to 100 % | Sideband rejection stays at -96 dB with the sine; Radio at 0 identical to today | The sidechain needs `sidechain: true`, which changes the plugin's inputs in Live: do it before release |
| **spiral** | `kind` notch to peak, `rate_range` (Slow, Audio) | Peak +12 dB within 1 dB; sidebands at audio rate within 1 dB of calculation, foreign tones under -60 dB | Loudness of peaks: match to 1 LU |
| **orchard** | `sort` 0 to 100 %, `sort_at` dB, second time for quiet notes, `duck_bands` | A hit 6 dB over the line goes at least 90 % to the first echo, 6 dB under at most 10 %; the two always add up to the whole | `duck_bands` waits for 6.2 |
| **keepsake** | `motor` (On, Off) with stop and start time, `clock_wobble` | Stop from full speed to 0 in the set time within 5 %; speed falls evenly, pitch with it | Automation of Motor must land on the beat |
| **ember** | `fill` 0 to 100 % | Pink noise: at most 1 dB added per band; sound with a 12 dB hole at 2 to 4 kHz: half of it filled at 100 % | Slow gains (50 ms and up), or it pumps |
| **places** | `load` for WAV up to 10 s, 48 or 96 kHz | Loaded room equals plain convolution below -100 dB; loudness within 1 LU of our own rooms | File access and state size, together with Offcut and Posy |

### 5.3 Racks and presets

Twelve racks for the creative side, each with eight named macros: One big knob; Three depths; Channel; Last stop; Bass amp in two halves (clean low, dirty top); Radio play; Broken cinema; Guitar into synth; Drum room in a box; Voice through a wall; Chord from noise; Half the mix under water. Presets: six for each of Sway, Spiral, Skew, Keepsake and Orchard after the extensions. Report 13 already lists the vintage chains; do not make them twice.

**One general warning from the complaints.** VocalSynth's presets are called too extreme, Molekular "hard to be subtle", Plasma "hard to notice" `[snippet]`. So write every preset at a strength that works in a mix, and put the extreme on a macro. Check: at the stored setting the loudness change stays under 2 LU, and turning macro 1 to the end gives an unmistakable difference.

---

## 6. Rights

I am not a lawyer, and I read no patent in full. Everything in 6.1 and 6.2 is `[snippet]` from patent sites.

### 6.1 Gestures over repeated slices: US 8,145,496

- **What it seems to protect.** "Time varying processing of repeated digital audio samples in accordance with a user defined effect": a set of effects acts on a repeated piece of sound over a set length, and each parameter follows a curve the user defined. Filed with priority of May 2006, granted March 2012, shown as **active, adjusted expiry 23 October 2030**. A related one, US 8,452,432, is shown as active until June 2028 [S20]. Checked again on 28 December 2026 [snippet]: filed 25 May 2007, granted 27 March 2012, first applicant Sonik Architects, a later record names Brian Transeau; the date of 2030 holds. The second number could not be confirmed. Who owns both today is unknown to us, so "ask iZotope" may be the wrong door.
- **Handful** has no stored curves and no set length; the finger decides. That is a real difference in design. Still show it to a specialist.
- **Scatter needs the same look, and it is in the product today.** Its notes say that neighbouring steps join into one gesture and "a rising row of Amounts makes a roll that speeds up" `[ours]`. That is a repeated slice whose rate changes along a user-made course. The built-in movement can also draw one.
- **If the answer is bad:** let every step keep one constant rate (switch *Join* off for Repeat), and do not let recorded movement reach Amount. Older products with similar functions are named in forums as prior art. That is a claim, not a defence.

### 6.2 Masking: the iZotope family

- US 10,396,744, 10,763,812, 10,972,065 and 11,469,731 deal with finding where one recording masks another and correcting it. CORRECTED: this said "about 2038, estimate"; Google shows 24 May 2038 for the last one, and the first was granted on 27 August 2019 `[snippet]` [S21]. They now belong to whoever holds iZotope's rights after its sale to Boris FX.
- `[ours]` **Berth** was designed never to compare two signals. **Clearing** compares source and tail in four bands, **Orchard** and **Lantern** compare source and echo. The caution is not applied evenly. Whether a reverb and its own source count as two recordings is a question for a specialist.
- **A way round that costs little:** let only the loudness of the *source* move the gain, band by band, with a fixed depth. It sounds nearly the same for steady tails. It gives up one feature: easing off when the tail is already quiet.

### 6.3 The rest

| Topic | Position |
|---|---|
| Zero-delay convolution (Reflektor, "patent pending" in 2010) | No number found. Ours follows Gardner's published partitioning of 1995 `[ours]` |
| Drawing on a spectrogram | US 7,978,862 (application published in 2005) is about picking a region and repairing it `[snippet]`. CORRECTED (said "not checked"): Google lists it as **expired, end of term 5 December 2023** `[snippet]`. A follow-up application, US 2011/0235823, exists; I did not see what became of it. One look at that is left before Posy ships |
| Drawn distortion curves | No patent found, one search |
| Rooms, amp models, bodies | Never ship or copy impulse responses, captures or trained models from a product. Whittle and Cloister compute their own. Loading files is for files people own |
| Names and looks | No product or company name in names, tags, pictures, code or repository titles. My searches returned GitHub pages that pose as installers of these very products. Our public repository must not look like one of them |
| Code | The permissive list is in report 02. No third-party code was opened for this report |

---

## 7. What I could not find out

- **Refused by the network:** native-instruments.com, izotope.com and wikipedia.org. I then stopped trying ordinary sites and did not work around it. Opening these would turn most `[snippet]` marks into `[read]`: native-instruments.com with docs. and support., izotope.com with support. and help., plugin-alliance.com, soundonsound.com, musicradar.com, kvraudio.com, patents.google.com, image-ppubs.uspto.gov.
- **Does Live pass notes to an effect on an audio track?** Two forum threads say yes for VST through "MIDI To" and the lower chooser, not for AU [S22]. Another says no [S23]. All are old. This decides the shape of Handful. **Only a real copy of Live can settle it, and it is a quick test.**
- **Which Brainworx tools are in which edition of Komplete 26.** Sources contradict each other. Whether Transient Master, Driver and The Finger will survive the change of owner is not announced anywhere I could see.
- **How the products sound.** I heard none. Curves, time constants and filter orders are mostly unpublished; nothing here claims a match.
- **Not confirmed:** Trash 2024 without oversampling (one review); DDLY and Mobius Filter still on sale; the full lists of Molekular's 35 effects and The Finger's roughly 40; any release of BreakTweaker 2; the state of Excalibur.
- **Our own dark spots:** the load figures marked `[judgement]` are guesses; how Scatter's joined roll and the source-against-tail ducking would sound with the workarounds of section 6, nobody has tried.

---

## 8. Sources

### 8.1 Read

- **P1** Yu and Fazekas, singing synthesis with linear prediction, ISMIR 2023: order 22 at 24 kHz, 200 frames a second found sufficient. https://arxiv.org/abs/2306.17252
- **P2** Yu and Fazekas, time-varying linear prediction, 2024: sample by sample is better than frame by frame; reflection coefficients. https://arxiv.org/abs/2406.05128
- **P3** Sato and Smith, aliasing-to-signal ratio, DAFx25: the same measure I used in 4.2 (energy off the harmonics against energy on them). https://arxiv.org/abs/2505.04082
- **[ours]** README, ROSTER, DECISIONS, KNOWN_FAULTS, PLUGIN_GUIDE, the NOTES.md of the plugins named, and reports 02, 04, 09, 10, 13, 14, 15
- **[measured]** Two short scripts, not kept in the repository: nine-point cubic curves with exact integrals, sines at 1,244.5 and 5,003.3 Hz, twice the curve's width; and masks on noise and clicks with Hann windows, 75 % overlap

### 8.2 Seen only as search results

- **S1** Live 13: https://cdm.link/ableton-live-13-hands-on-whats-new/ , https://ra.co/news/86362 , https://www.attackmagazine.com/news/live-13-introduces-step-sequencer-drum-synth-ara-2-new-racks
- **S2** Komplete 26: https://www.gearnews.com/native-instruments-komplete-26/ , https://synthanatomy.com/2026/05/native-instruments-komplete-26-software-bundle-refresh-with-absynth-6-and-more.html , https://blog.native-instruments.com/komplete-26/ , https://www.attackmagazine.com/reviews/gear-software/komplete-26-pros-cons-best-new-features/
- **S3** Owners in 2026: https://cdm.link/ni-after-ni-which-brand-is-where-and-who-owns-whom/ , https://www.soundonsound.com/news/izotope-acquired-boris-fx , https://www.soundonsound.com/news/dirk-ulrich-reacquires-plugin-alliance-brainworx
- **S4** Guitar Rig 7: https://www.soundonsound.com/reviews/native-instruments-guitar-rig-pro-7 , https://www.musicradar.com/reviews/native-instruments-guitar-rig-pro-7-review , https://docs.native-instruments.com/online-guides/guitar-rig-manual/en/components-reference
- **S5** Raum: https://reaper.blog/2019/12/ni-raum-review/ , https://cdm.link/2019/12/free-reverb-plugin-ni-raum/ . Replika XT: https://www.musicradar.com/reviews/tech/native-instruments-replika-xt-641038 , https://www.databroth.com/blog/replika-xt-review , https://www.kvraudio.com/forum/viewtopic.php?t=556102
- **S6** Choral, Flair, Phasis: https://www.musicradar.com/reviews/native-instruments-effects-series-mod-pack . Bite, Dirt, Freak: https://www.musicradar.com/reviews/native-instruments-crush-pack
- **S7** Driver: https://www.kvraudio.com/product/driver-by-native-instruments . Transient Master: https://en.audiofanzine.com/transient-shaper/native-instruments/transient-master/editorial/reviews/transients-without-sorrows.html . Supercharger GT: https://docs.native-instruments.com/online-guides/supercharger-gt-manual/en/overview
- **S8** Compressors, desk and tubes: https://www.soundonsound.com/reviews/ni-vintage-compressors , https://www.musicradar.com/reviews/tech/native-instruments-solid-mix-series-522066 , https://support.native-instruments.com/support/solutions/articles/69000879170-notes-on-the-premium-tube-series- , https://ra.co/reviews/12111
- **S9** RC 24, RC 48: https://www.soundonsound.com/reviews/ni-reverb-classics-rc24-rc48 . Reflektor: https://www.soundonsound.com/reviews/native-instruments-reflektor
- **S10** Molekular: https://www.native-instruments.com/en/products/komplete/effects/molekular/ , https://www.modwiggler.com/forum/viewtopic.php?t=191207 . Reaktor library: https://docs.native-instruments.com/pdf-guides/REAKTOR_Factory_Library_Manual_English_2015_11.pdf
- **S11** The Finger: https://www.musicradar.com/reviews/tech/native-instruments-the-finger-227155 , https://cdm.link/the-finger-reaktorkore-sampling-madness-from-tim-exile-but-more-than-that/ , https://forum.loopypro.com/discussion/41258/any-ios-apps-like-tim-exile-s-the-finger-or-sugar-bytes-artillery-2-kb-playable-fx . The Mouth: https://www.soundonsound.com/reviews/native-instruments-mouth
- **S12** Brainworx: https://www.mixonline.com/technology/brainworx-bx_enhancer-a-mix-real-world-review , https://www.plugin-alliance.com/products/bx_glue , https://www.pluginboutique.com/products/13281-bx-clipper , https://magneticmag.com/2023/12/brainworx-bx-console-amek-200-review/ . Nothing found on bx_XL V3 and bx_masterdesk PRO
- **S13** Trash: https://www.musicradar.com/reviews/izotope-trash-review , https://www.soundonsound.com/reviews/izotope-trash-2024 , https://www.kvraudio.com/forum/viewtopic.php?t=607926&start=135 , https://musictech.com/reviews/plug-ins/izotope-trash-3-review/ . Trash 2: https://www.musicradar.com/reviews/tech/izotope-trash-2-570299 , https://help.izotope.com/docs/izotope-trash2-help.pdf
- **S14** Discontinued: https://www.musicradar.com/news/izotope-plugins-discontinued , https://support.izotope.com/hc/en-us/articles/47669652368653
- **S15** Stutter Edit 2: https://www.musicradar.com/reviews/izotope-stutter-edit-2 , https://musictech.com/reviews/plug-ins/izotope-stutter-edit-2-review/ , https://vi-control.net/community/threads/any-thoughts-on-stutter-edit-2.96005/ . BreakTweaker: https://www.kvraudio.com/forum/viewtopic.php?t=630208 , https://www.synthtopia.com/content/2024/12/04/breaktweaker-lives/
- **S16** Iris 2: https://soundforgepro.com/izotope-iris-2-review/ . New rival at 60 dollars, Iota II, September 2026: https://synthanatomy.com/2026/09/dillon-bastan-iota-ii-if-you-miss-izotope-iris-2-you-will-love-this-visual-multi-sampler-workstation.html , https://www.kvraudio.com/forum/viewtopic.php?t=633229&start=15
- **S17** VocalSynth 2: https://soundforgepro.com/izotope-vocalsynth-2-review/ , https://sonicscoop.com/new-software-review-izotope-vocalsynth-2/ . DDLY: https://musictech.com/reviews/izotope-ddly-review/ . Mobius: https://www.soundonsound.com/reviews/izotope-mobius-filter . Vinyl: https://musicradar.com/news/izotopes-free-vinyl-plugin-returns-with-a-new-gui-and-a-lo-fi-80s-hip-hop-effect
- **S18** Catalyst series: https://soundforgepro.com/izotope-catalyst-series/ , https://magneticmag.com/2024/09/izotope-plasma-review-a-tool-for-detailed-audio-shaping-but-how-noticable-is-it/ , https://soundforgepro.com/izotope-aurora-review/ , https://www.soundonsound.com/reviews/izotope-cascadia , https://www.soundonsound.com/reviews/izotope-velvet , https://www.musicradar.com/music-tech/fx/izotope-fxeq-review , https://musictech.com/reviews/plug-ins/izotope-fxeq-review/
- **S19** Reverbs: https://www.izotope.com/en/learn/introducing-equinox-reverb , https://www.soundonsound.com/reviews/izotope-neoverb , https://www.musicradar.com/reviews/tech/exponential-audio-nimbus-645372 , https://vi-control.net/community/threads/great-info-on-exponential-audio-reverbs-r2-r4-symphony-phoenixverb-nimbus-stratus-from-the-developer.139608/
- **S20** Gesture patents: https://patents.google.com/patent/US20090281793 , https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/8145496 , https://patents.google.com/patent/US8452432 . Forum on prior art: https://forum.renoise.com/t/bts-questionable-patent/31990
- Added by the check of 28 December 2026: names and rights for all five reports are in 18, section 9.1.
- **S21** Masking patents: https://patents.google.com/patent/US11469731B2/en , https://patents.justia.com/patent/10972065 . Spectrogram: https://patents.google.com/patent/US7978862B2/en
- **S22** Notes into effects, yes: https://forum.ableton.com/viewtopic.php?t=242714 , https://forum.ableton.com/viewtopic.php?t=200667
- **S23** Notes into effects, no: https://forum.ableton.com/viewtopic.php?f=1&t=158883&view=next
- **S24** Free iZotope tools: https://www.izotope.com/en/products/vocal-doubler.html , https://www.izotope.com/en/products/ozone-imager.html , https://forums.steinberg.net/t/free-izotope-ozone-imager-vst/97427.md
- **S25** Excalibur: https://www.musicradar.com/reviews/tech/exponential-audio-excalibur-624340 , https://www.barryrudolph.com/mix/exponential_audio_excalibur.html . Spectron: https://www.sweetwater.com/store/detail/Spectron-e--izotope-spectron , https://www.kvraudio.com/forum/viewtopic.php?t=414667
- **S30** Shape, Spread, Spin, Wander: https://www2.spsc.tugraz.at/add_material/audiotechnik/manuals/10_RP1/Lexicon/lexicon_480l_manual.pdf , https://adn.harmanpro.com/product_documents/documents/995_1335994438/PCM_Native_Random_Hall_Manual_original.pdf

(S26 to S29 are not used.)
