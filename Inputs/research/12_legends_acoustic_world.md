# 12. Legends: acoustic, world and early electronic instruments

Research date 2026-12-28. Field: theremin to choir. Builds on 01 (platform), 03 (instruments) and 04 (DSP); does not repeat them.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I read the source itself |
| [snippet] | I only saw a search engine's summary of the page. Re-read the page before coding a number from it |
| [memory] | My background knowledge, no source opened |
| [repo] | Read in our own code or documents |
| [calc] | My own calculation from the facts next to it |
| [judgement] | My opinion |

**Access.** The session's network refused `physicstoday.aip.org`, `etheses.whiterose.ac.uk`, `hal.archives-ouvertes.fr`, `physics.byu.edu` and `doepfer.de`; I then stopped fetching pages. Scholar Gateway denied access. So web pages are [snippet] and papers in the alphaXiv collection are [read]. Three PDFs on other hosts (`pureadmin.qub.ac.uk`, `perso.ensta-paris.fr`, `ondes.net`) were read through alphaXiv's own reader, before I knew that the session blocks most hosts. I had not tried those three directly.

Nothing here was built, heard or measured.

---

## 1. Conclusions first

1. **Fix one thing before any new instrument: per-note bend and slide may not reach our VST3 instruments in Live.** Ableton's developer page says MPE slide and bend arrive on the *note channels*, that Live signals MPE mode with RPN 6, and that VST3 plugins are only recognised automatically if they are on Ableton's list, which developers can ask to join [snippet, S1]. Our VST3 build declares **one** MIDI channel [repo, `crates/ct-plugin/src/main_thread.rs`, `num_midi_channels`]. Report 01 already called this "the most important Live test for instruments". If Live does not use VST3 note expressions, then meend, slides, Push slide and **all of Live's tuning systems** are lost in every instrument. That is an inference, not a test. Item 5 of LIVE_CHECKLIST decides it.
2. **Tuning is the biggest musical gap in this field.** Live 12 retunes VST2, VST3 and AU plugins [CORRECTED 28 Dec 2026: VST2 was missing] only if they are in MPE mode with a per-note range of ±48 semitones [snippet, S2]. Our decoder already uses 48 [repo]. What does not follow a tuning is everything we derive from a scale inside the plugin: Zither's sympathetic strings, Wand's Snap and Harmony, the Sympathy effect [repo].
3. **Most legends here need an extension, not a plugin.** Anvil, Zither, Palm, Vowel, Wand, Bowl, Reed and Hearth have 23 to 28 parameters each [repo], so there is room below 64.
4. **Four gaps deserve new plugins,** in this order: *Dimple* (steelpan, handpan, gongs), *Undertow* (Trautonium), *Fret* (guitar, bass, slide, oud), *Crank* (hurdy-gurdy).
5. **The three best effects per hour of work:** real mode tables plus paired tuning in Anvil; a colliding bridge with a movable thread in Zither; a second head, sticks and a resting finger in Palm.
6. **One solver serves three instruments.** The published tanpura bridge is a one-sided spring solved in closed form, without iteration [read, S3]. The same few lines give the sitar, the shamisen's sawari and the hurdy-gurdy's buzzing bridge. Put it in `ct-dsp`.
7. **Do not draw a handpan.** Swiss and French courts have treated the shape of the Hang as a protected work, according to its maker and, for the Bern decision of July 2024, also to a Swiss law firm [snippet, S4]. Our picture must be something else, and the name must not appear.

### 1.1 Ranked build list

Value and effort run from 1 to 10. Order is value against effort, my judgement.

| # | Build | Kind | Legends | Value | Effort |
|---|---|---|---|---|---|
| 1 | Per-note bend path in Live, tuning everywhere | framework | gamelan, mbira, oud, sitar, every tradition below | 10 | 3 |
| 2 | **Anvil**: object tables, Pair, Fan, Rattle, Tube | extend | marimba, vibraphone, tubular bells, mbira, gamelan metallophones, waterphone rods | 9 | 4 |
| 3 | **Palm**: two heads, sticks, resting finger | extend | taiko, tabla | 8 | 4 |
| 4 | **Zither**: colliding bridge, thread, drone cycle, deep bend | extend | sitar, tanpura, shamisen | 9 | 5 |
| 5 | **Dimple** | new | steelpan, handpan, gongs | 9 | 6 |
| 6 | **Bowl**: real Water range, metal cone, long rods | extend | glass harmonica, cristal Baschet, waterphone | 5 | 2 |
| 7 | **Hearth**: a Fall time and slow independent vibratos | extend | Novachord | 5 | 2 |
| 8 | Voices for Vowel, Rosin, Reed, Zither, Wand | presets | choir, violin family, winds, brass, koto, kora, theremin | 6 | 2 |
| 9 | **Vowel**: overtone singing and a deep register | extend | sygyt, khoomei, kargyraa | 7 | 4 |
| 10 | **Wand**: ondes tone, key curve, three speakers | extend | ondes Martenot, theremin | 7 | 4 |
| 11 | **Undertow** | new | Trautonium | 8 | 5 |
| 12 | **Fret** | new | guitars, slide guitar, bass, oud | 9 | 8 |
| 13 | **Crank** | new | hurdy-gurdy | 6 | 5 |
| 14 | **Reed**: long tube with a singing mouth | extend | didjeridu | 6 | 5 |

**Skip:** separate plugins for glass harmonica, waterphone, Novachord, mbira, koto or kora; a full von Kármán plate per voice; sampled orchestras; more than one brass model.

---

## 2. Briefs

### 2.1 Framework: bend and tuning (do first)

1. In Live, put our VST3 on a track, switch on **Enable MPE Mode**, play two pads and bend one. Read which event arrives.
2. If nothing arrives per note, set `num_midi_channels` to 16. Cost: the wrapper adds 1,965 more parameters [repo comment]. Check that Live still opens the panel. Then try offering 16 channels only in instruments.
3. Load a Live tuning, play C to C, compare the recording with the file. **Target: within 1 cent.**
4. Pass the played notes' pitch (key plus bend at note-on) to everything scale-based. Zither's fourteen strings should tune themselves to the pitches the player has used last. That works in every host and every tuning, with no file format to parse.
5. Ship `.ascl` files with each world kit, with the source of the cents in the file (section 3.5). Live reads `.scl` and `.ascl` [snippet, S2]. A loader inside our plugins is second priority; the permissive reference is `surge-synthesizer/tuning-library`, MIT (report 03).
6. Ask Ableton to add the instruments to its list of recognised MPE plugins [snippet, S1]. This is a step for the owner.

### 2.2 Anvil: objects

Today: 32 modes, five bodies from string to bell, one strike-weight formula `sin(pi (i+1) p)` for all of them [repo]. That is right for a string only.

**Add `Object`** (choice, default "Shape" so that old sets sound the same):

| Object | Mode ratios | Evidence |
|---|---|---|
| Marimba | 1 : 4 : 10, then a free bar's series | Yamaha gives 4 and 10 for the low range [snippet, S5] |
| Vibraphone | 1 : 4 : 10, metal losses, fan | 1:4:10 [memory]; discs turning in the tubes [snippet, S5] |
| Xylophone | 1 : 3 : 6 | [memory] |
| Palm-wood bar | 1 : 2.76 : 5.40, plus tube at 3 | overtones at 2.4 to 3.0 and 4.6 to 5.5 measured on traditional marimbas de chonta [read, S6]; free-bar values [calc] |
| Chime | 0.224, 0.617, 1.21, **2.00, 2.99, 4.17**, 5.56, 7.14 of the *played* note | free bar, played note one octave under mode 4 [calc]. The ear builds the note from modes 4, 5, 6 (81:121:169) [snippet, S7]; another study names mode 4 alone [snippet, S7] |
| Tongue | 1 : 5 : 14, and 1 : 6.27 : 17.5 at Stretch +100 % | about 5 and 14 measured on a mbira [snippet, S8]; ideal clamped tongue 6.27 and 17.55 [calc] |
| Gangsa key | not harmonic, different from bar to bar | builders do not tune the partials; trapezoid keys add more of them [read, S9]; they vary from bar to bar [snippet, S10]. Use the free-bar series with a fixed random offset of ±4 % for each key |
| Rods | 1 : 6.27 : 17.5 with a random length per key | waterphone; [calc] and [judgement] |

**Add** `Pair` (0 to 12 Hz, a second object tuned apart **in hertz**, so that the beat is the same on every key), `Fan` (0 to 8 Hz, with depth), `Tube` (closed pipe: odd harmonics only [read, S6]), `Rattle` (shells or bottle caps: noise grains fired when the body passes a threshold). Give each object its own strike weights from its real mode shapes.

**Targets:** partials within 3 cents of the table; the beat of Pair within 0.05 Hz from C1 to C6; the chime's *heard* pitch equals the key (check with a pitch detector at 0.3 s); CPU under 6 % for eight voices.
**Touch:** Press to **Damp** suits gamelan (the free hand grips the key); new Press target **Fan** for vibraphone.
**Note:** 7 Hz is 107 cents at A2 but 14 cents at A5 [calc]. Detuning in cents cannot sound like paired gamelan keys.

### 2.3 Palm: two heads, sticks, the resting finger

Today: 12 skin modes and one air mode at half the pitch; tabla tuning at exactly 1, 2, 3 and so on [repo].

1. **Tabla ratios.** With a realistic paste patch the modes come out at **1.07** : 2 : 3 : 4 : 5, so the lowest one is about a semitone sharp [read, S11; 1.07 is that paper's smooth-paste model, its model of stepped rings gives 1.00, so make it a start value, not a law]. Set `TUNED[0]` to 1.07 and keep the *played note* at half the second mode.
2. **Resting finger.** Na/Ta: index finger strikes the rim while the ring finger rests on the skin [read, S12]. In the model: extra losses for the modes that move under that finger, which removes the fundamental. New stroke zone "Ringing rim".
3. **Second head.** Two heads joined by the air inside give two resonances from one: in phase, lower; out of phase, higher. The published example is 48 cm across and 50 cm long [snippet, S13]. Parameters: `Second skin` (0 to 100 %) and `Skin offset` (heads are mistuned on purpose [snippet, S13]).
4. **Sticks.** `Strike with`: Hand, Fingertip, Soft beater, Wooden stick, Thin switch. Stiffness and mass set the contact time.
5. **Bend of the low drum.** On the bayan the wrist slides on the skin [read, S12]. Press to Bend already does this. Make it the default in the tabla kit, 0 to +7 semitones [memory for the range].

**Targets:** ring-finger stroke has the first mode at least 25 dB below the second; two-head split of 5 to 20 % between the lowest pair; one hard stick stroke at velocity 1 rises to full level in under 1 ms.
**Names in the help text:** dayan and bayan; strokes na, tin, tun, te, ge (spellings differ by school).

### 2.4 Zither: a bridge that really buzzes

Today `Buzz` is a waveshaping stand-in, bend stops at 4 semitones, courses have two strings [repo].

**Method** [read, S3]: a string as a sum of stiff modes, each integrated exactly; the bridge as one averaged contact point with a one-sided spring; the cotton thread as a spring and damper a few millimetres on. The four contact cases have closed solutions. Unconditionally stable. The authors heard almost no difference between 44.1 kHz and twice that.

| Start values, C3 [read, S3] | |
|---|---|
| Length, mass, tension | 1.0 m, 4.83e-4 kg/m, 33.1 N |
| Stiffness EI | 6.03e-5 N m². Without stiffness the effect disappears |
| Losses | 0.6 1/s, 6.5e-3 m/s, 5.0e-6 m³/s |
| Bridge | at 10 mm, 2 mm wide, 4.39e8 N/m |
| Thread | at 4 to 8 mm, 1.2 mm wide, 1.2e5 N/m, 1.2 kg/s |
| Modes | 133 up to 20 kHz |

**Add:** `Bridge` (Straight, Curved, Curved with thread, Lute nut), `Thread` (4 to 8 mm: how fast the shimmer falls), `Drone` (Off, 4 or 5 strokes per round) with its tuning and speed, `Bend range` (2, 4, 7 semitones), `Body` (Box, Gourd, Skin).

- **Drone cycle:** G2, C3, C3, C2 at 0, 1.2, 1.8 and 2.4 s [read, S3]. Each string must keep ringing into the next round.
- **Sitar bend:** the first string is pulled sideways, up to a fifth [snippet, S14]. Seven semitones of pressure are too nervous for daily use; keep 2 as default.
- **Shamisen and biwa:** sawari strengthens partials 6 to 20 and lengthens them [snippet, S15]. Skin body, wide wooden pick, a little of the pick hitting the skin.

**CPU:** Anvil runs 256 modes at 3 % [repo]. Two bridge strings of 133 modes on 8 voices would be 2,128 modes, near 25 % by that measure [calc]. So: one colliding string per voice with at most 96 modes, the second string stays a cheap loop. That is 768 modes, about 9 %.
**Targets:** with Curved with thread, the spectral centroid falls steadily for at least 1 s; partials 6 to 20 last twice as long as with Straight; no energy growth in a 60 s test with all pads held; Straight sounds the same as today.

### 2.5 Dimple (new): pans and gongs

*Hammered metal that sings back.* Steel pans, hand-played shells and gongs share one trick that Anvil cannot do: **partials feed each other after the strike.**

**What the papers say.** A steelpan note (G3) has modes at 197.6, 390, 397.8, 789.5 and 799.3 Hz, that is 1 : 2 : 2 : 4 : 4. Coupling begins at a movement of 0.04 mm, so it is present in normal playing. Three to ten modes take part. The octave note next to it moves too [read, S16]. A 1:2:4 model matched a struck note's first four harmonics very well [snippet, S17]. Handpan notes are tuned 1 : 2 : 3, and the centre note couples to the air inside [snippet, S18]. Large flat gongs glide down by up to three semitones, small domed ones glide up by up to two [snippet, S19]. A Balinese gong beats 2 to 4 times a second [read, S9].

**Signal path**

```
pad -> contact (mass, stiffness: finger, hand, rubber stick, soft beater)
    -> note area: q1, q2a, q2b, q3 (coupled) + 3 linear modes
    -> neighbours: each area's 2f motion drives the areas an octave and a fifth away
    -> shell: 10 fixed modes + 1 air resonance
    -> pitch follows total energy (gongs), one sum over all modes
    -> small room -> level
```

Equations [read, S16]: `q1'' + w1² q1 = -2 m1 q1' - a1 q1 q2 - a2 q1 q3 + F`, `q2'' + w2² q2 = -2 m2 q2' - a3 q1²`, `q3'' + w3² q3 = -2 m3 q3' - a4 q1²`.

**Danger:** with quadratic coupling alone the energy has no lower limit, so hard strikes can run away. If all coupling comes from one potential `b q1² q2`, adding `b² q1⁴ / (2 w2²)` for each coupled mode makes the total energy a sum of squares, hence never negative [calc]. That also removes part of the softening. Use it as the safe start, then try an explicit energy-stable scheme as in the published real-time gong [snippet, S20]. A full plate model costs N·M² per sample and reaches about 100 modes in real time for one plate [read, S21], so it is not for eight voices. [CORRECTED 28 Dec 2026, added: its authors warn that a strong enough hit can make their explicit scheme unstable.]

**Eight macros:** Touch (finger to stick) · Bloom (coupling) · Place (middle to rim) · Decay · Neighbours · Air · Glide (down, none, up) · Room
**Groups:** Shell (Pan, Hand shell, Flat gong, Domed gong, Pot gong), third partial (3 or 4), Pair in hertz, Dirt (rattle), Tune, Touch, Output.

**Pressure:** Damp by default (a hand stays on the metal: high partials go first, then the note). Others: Bend, Bloom, Roll. **Slide:** Place. Low on the pad is the rim (thin, more upper partials), high is the middle. **Bend:** per note.
**Picture:** a large flat shape with hammered ovals, seen from above, *not* a dome with a ring of notes. A struck oval swells; rings for partials 1, 2, 3 light up one after the other as the energy moves. The player sees Bloom.

**Targets**

| Test | Target |
|---|---|
| Velocity 0.3 and 1.0, Bloom 70 % | second partial peaks 0 to 10 ms and 30 to 150 ms after the strike (my design values; check against S16) |
| Bloom 0 % | linear: spectrum shape does not change with velocity beyond the contact |
| Beat between the pair at 2f | present, 2 to 8 Hz at G3 |
| Glide | -3 to +2 semitones at velocity 1, under 5 cents at velocity 0.2 |
| All pads struck at velocity 1 for 60 s | finite, no growth, peak below 0 dBFS |
| CPU | under 10 %, 12 voices |

**First presets:** tenor pan, double second, cello pan, hand shell with a deep centre, gong ageng, kempul row, bonang pair, opera gongs up and down.

### 2.6 Undertow (new): the Trautonium's idea

*One line that sings chords underneath itself.* Loved for film sound and Sala's concert works [memory]. Bend or Vesper cannot do it: the lower voices are exact whole-number divisions of the melody and slide with it.

**Facts.** A string manual sets a master oscillator. Four subharmonics make a mixture; there are three mixtures per manual, so 12 dividers. Four parallel resonant filters, each low-pass, band-pass or off; the modern replica covers about 50 Hz to 5 kHz. Pushing the manual down sets the loudness through a liquid resistor designed by Sala. Noise with a percussion envelope exists as well [all snippet, S22].

**Signal path**

```
pitch (glide, vibrato, snap) -> master phase
  -> 4 dividers per mixture: phase / n, n = 1 to 24, band-limited saw or pulse
  -> crossfade between mixtures A, B, C
  -> 4 parallel formant filters, two sets with a morph
  -> loudness from pressure -> pulse of filtered noise (attack)
  -> soft drive -> room
```

Derive all dividers from one phase counter; never run separate oscillators. Semitones below the melody [calc]: 1/2 12.00, 1/3 19.02, 1/4 24.00, 1/5 27.86, 1/6 31.02, 1/7 33.69, 1/8 36.00. Divisions 4, 5 and 6 together are a minor chord.

**Eight macros:** Mixture (A to B to C) · Depth (level of the subharmonics) · Formant · Formant 2 · Resonance · Bite (saw to thin pulse) · Glide · Room
**Pressure:** Loudness from silence, as on the original; others Formant, Vibrato, Mixture. **Slide:** Mixture. **Bend:** continuous. Default is one line. A second line is optional (two manuals existed [snippet, S22]).
**Picture:** the melody as a bright line; under it the divided lines at their true distances, thickness is level; vertical bands show the four formants.

**Targets:** phase error between divider and master is zero after 10 minutes; ratios exact to 0.01 cent during a two-octave slide; aliases under -80 dB at C7; switching mixtures without a click (largest step below 1 % of peak); CPU under 5 %.
**Coordinate** with whoever covers modern subharmonic synthesisers: one plugin should serve both, with an optional sequencer for the divisors.

### 2.7 Fret (new): guitar, bass, slide, oud

Highest demand in this field, and the most work. Zither plucks open strings with a halo; it has no neck, no frets, no pickups and no muting hand [repo].

**Facts.** The most complete published bass model is a digital waveguide with eleven techniques: finger, pick, muted, slap with the thumb, slap with a pull; and normal, vibrato, bend, slide, harmonics, dead note [snippet, S23]. In listening tests **the way of plucking mattered more than vibrato, bend and slide** [snippet, S23]. A slide guitar model exists with a convincing contact sound for tube on string [snippet, S24]. Oud and lute were synthesised with physical models by the Helsinki group [snippet, S25]. The review of waveguides lists models for touch and collisions on the guitar, tension modulation and electric guitar [read, S26].

**Signal path**

```
string assigner (6, 4, or 6 double courses; one note per string, new note on the same string = hammer-on)
  -> pluck: position, hardness, angle, rest of the hand on the string
  -> string loop x 2 polarisations, stiffness, tension modulation
       + palm (losses near the bridge) + fret contact (one-sided, for slap and buzz)
       + slide contact (noise, speed and winding set its pitch)
  -> pickup A/B (position comb, resonance) or body (12 modes + short air)
  -> level   (amplifier: use Backline)
```

**Eight macros:** Pick (thumb, finger, pick) · Place · Palm · Tone · Decay · Dig (fret contact) · Slide noise · Body
**Groups:** Instrument (Nylon, Steel, Electric, Bass, Fretless bass, Oud, Lap steel), Strings, Pickup, Neck (frets on or off, glide), Touch, Output.
**Pressure:** Bend, 2 semitones, upward only, because a string can only be pulled tighter; others Palm, Vibrato, Tremolo, Feedback. **Slide:** Place. **Bend:** on a fretted neck the pad's glide goes through frets when `Frets` is on, freely when off.
**Picture:** the neck from above, six lines. Dots where the fingers are, a grey zone for the palm, the string's real motion at the pluck.

**Targets:** five pluck styles separable by their attack: rise time, centroid at 50 ms and decay of the first ten partials each differ by at least 20 %; palm at 60 % brings decay from over 4 s to under 0.4 s; slide noise follows hand speed and is silent at rest; a chord of six never exceeds 0 dBFS; CPU under 12 %.
**Order of work:** electric and bass first (no body needed, Backline exists), then slide, then oud, then steel and nylon body.

### 2.8 Crank (new): hurdy-gurdy

*A wheel that never needs a new bow, and a bridge that barks.* Rosin has the string but no endless wheel, no drones and no buzz [repo].

**Facts.** The drone called trompette sits on a small loose bridge, the *chien*. A push of the wrist lifts one foot, which then hammers the soundboard. A side string, the *tirant*, sets how easily it buzzes. Good players make 6, 8, even 12 buzzes per turn. Other drones: *mouche* a fourth or fifth below, *petit bourdon* an octave below [all snippet, S27].

**Signal path:** wheel speed (steady part, eccentricity, wrist pushes) -> friction on 2 melody strings (stopped by keys) and up to 3 drones -> trompette string -> loose bridge (one-sided spring from 2.4, with mass and preload) -> soundboard, 10 modes -> room.
**Eight macros:** Wheel · Drones · Buzz · Bridle (tirant) · Rosin · Melody strings · Body · Room
**Pressure:** the wrist: crosses the threshold and barks, then falls back. Others: Wheel speed, Vibrato. **Slide:** Drones. A `Coups` control gives 1 to 12 buzzes per turn, locked to the beat.
**Picture:** the wheel turning at its true speed; marks light up at each bark; the small bridge lifts its foot.
**Targets:** no buzz at steady speed below the threshold, a buzz within 10 ms above it; a barking drone's energy above 2 kHz rises by at least 15 dB; drones stay in tune within 2 cents while the melody plays.
**Cheaper first step:** Rosin preset with one held fifth, to see whether anyone wants it.

### 2.9 Smaller extensions

| Plugin | Add | Targets and start values |
|---|---|---|
| **Vowel** | `Overtone` (amount), `Which` (4 to 14), `Deep` (false folds). Press to Overtone, Slide to Which | Second and third formants merge at 1 to 2 kHz. Constriction at the gum ridge, 12.5 to 13.5 cm from the folds, area down to 0.09 cm²; a second one at 6 to 8.5 cm picks the overtone. Chosen overtone 15 to 35 dB above its neighbours. The jump from normal singing into the whistle takes 40 to 60 ms, moves between overtones are shorter still [CORRECTED 28 Dec 2026: the text gave 40 to 60 ms for the moves; read, S28]. Place 20 control points along the tract, since a two-knob tongue misses the peak by over 200 Hz [read, S29]. `Deep`: false folds close on every second cycle, one octave below [snippet, S30]; do not add it to sygyt, which has no such tone [read, S28] |
| **Wand** | Tone "Ondes"; Press target `Key`; `Speaker` (Plain, Springs, Gong, Strings) | The instrument mixes two radio tones and detects their envelope [read, S31]. Closed form: `sqrt(1 + a² + 2a cos x)`. Second harmonic -32 dB at a = 0.1, -20 at 0.4, -14 at 1.0 [calc]. Speakers: springs, a gong, or sympathetic strings [snippet, S32]. Run at 48 kHz without simulating radio frequencies; the authors' full circuit used 85 % of a processor core [read, S31] |
| **Bowl** | Water to 4.5 semitones; bodies `Rods and cone`, `Water pan`; `Spin` | Water lowered two real bowls by 3.9 and 4.5 semitones [read, S33, calc]; ours stops at 2 [repo]. A finger going round gives 4 to 8 beats a second [snippet, S34]. Cristal Baschet: finger speed and force are the two controls, friction drives rods, metal panels radiate [snippet, S35]. Waterphone: bow position on the rod picks the overtone, swirling water bends it [snippet, S36] |
| **Hearth** | `Fall` (each key dies away while held, 50 ms to 20 s, or never), three slightly different vibratos | Novachord: 12 oscillators, five dividers each, an envelope for all 72 keys, seven envelope shapes, three resonant filters, six vibrato channels near 7 Hz that differ slightly [snippet, S37]. Hearth has only attack and release [repo] |
| **Reed** | Body `Long tube`; `Mouth` (vowel filter), `Voice` (hum), `Breath cycle` | Strong mouth resonances between 1 and 3 kHz *remove* sound there; the formants are what is left between them [snippet, S38]. Lips stay near 60 to 100 Hz [memory]. The hum modulates the lips, it is not simply added [memory]. Pressure adds hum, slide moves the tongue |

### 2.10 Presets that are enough

| Legend | Plugin | How |
|---|---|---|
| Choir | Vowel | Four real singers differ by about 20 cents on average, 0 to 50 in all, and start and stop about 0.1 s apart. **Both are needed**; different voices matter less [read, S39]. Check Looseness against this. [CORRECTED 28 Dec 2026, limit added: the 20 cents are the *moment-to-moment* difference between two singers, vibrato and glides included. They are not a fixed detuning. The same paper quotes an older test in which listeners preferred a *steady* spread of 0 to 5 cents and accepted at most 5 to 14. The authors also used only 40 ms in their own synthesis, since more spoiled the sound. So: about 5 cents fixed, the rest as slow wandering, and 40 ms as a start] |
| Violin family | Rosin | Sections, spiccato, tremolo exist. Missing: natural harmonics and pizzicato; use Zither for the pluck |
| Winds and brass | Reed | 29 presets exist [repo]; add a horn section for the kits. A brass model with overblowing is a project of its own and serves few |
| Koto, guzheng | Zither | Tunings hirajoshi and kumoijoshi [snippet, S40]; pressure behind the bridge raises the note, as now |
| Kora | Zither | Thumbs and index fingers alternate [memory]; box with skin; long, clear strings. Ship no invented cents (3.5) |
| Theremin | Wand | "Theremin in the air" and Snap exist. Add slow vibrato that starts late |
| Marimba, vibraphone, chimes | Anvil | After 2.2 |

---

## 3. Evidence

### 3.1 Early electronic instruments

| Instrument | Physics that matters | Best model found | Gesture | On Push pads |
|---|---|---|---|---|
| Theremin | Difference of two radio tones; later versions distort it on purpose for colour [snippet, S41] | Wand's frames; a closed-form envelope shape | Pitch in the air, other hand is loudness; jumps with little glide [snippet, S41] | Velocity: attack; pressure: loudness; slide: vibrato; bend: pitch |
| Ondes Martenot | Oscillators nearly pure (0.03 % second harmonic); envelope detector and valve stages make the colour; the power amplifier can be left out of the model [read, S31] | Port-Hamiltonian circuit, 192 kHz [read, S31] | Ring on a wire, or keys that wiggle [memory]; left hand on a loudness key filled with conducting powder [read, S31] | Velocity off; pressure: loudness from silence; slide: speaker mix; bend: ribbon |
| Trautonium | Exact divisions plus fixed formants [snippet, S22] | None published in English that I found; the Deutsches Museum study in German has schematics [snippet, S22] | Finger on a string: place is pitch, push is loudness | As 2.6 |
| Novachord | Divide-down with an envelope for every key [snippet, S37] | Hearth is close | Keys and pedals | Velocity: Fall; pressure: swell |

### 3.2 Struck and rubbed

| Instrument | Physics that matters | Best model found | Gesture | On Push pads |
|---|---|---|---|---|
| Steelpan | 1:2:2:4:4, quadratic coupling, neighbours [read, S16] | Three coupled modes [read, S16; snippet, S17] | Rubber stick; rolls | Velocity: bloom; pressure: roll or damp; slide: place |
| Handpan | 1:2:3; air resonance; opening between the knees changes pitch [snippet, S18] | Few modes per note; a thesis on the minimum number exists, unread [snippet, S18] | Fingertips, flat-hand slaps, quiet taps between notes, hand mutes [snippet, S42] | Velocity: finger to slap; pressure: mute; slide: place |
| Gongs | Pitch glides with loudness; big flat down, small domed up [snippet, S19]; 1:2 resonances make a one-mode model fail [snippet, S19] | Real-time plate, DAFx 2023 [snippet, S20]; tension sum [read, S21] | Soft beater in the centre; damped by hand | Velocity: crash; pressure: damp; bend: small |
| Gamelan metallophones | Partials left inharmonic on purpose; pairs beat 2 to 4 Hz in gendèr wayang; bamboo tubes lift the fundamental; Java soft, Bali hard wooden hammer [read, S9] | Modal bars; no turnkey model found | Strike with one hand, damp the last key with the other | Velocity: hammer; pressure or release: grip; slide: hardness |
| Mbira | About 5 and 14 times the fundamental; neighbouring tongues ring [snippet, S8]; shells or bottle caps buzz on the gourd (deze) [snippet, S43] | Clamped beam; it misses the fast high partials [snippet, S8] | Two thumbs and the right index finger [snippet, S43] | Velocity: thumb; pressure: bend a little; slide: buzz |
| Marimba, vibraphone | Undercut bars 1:4:10, closed tube, fan [snippet, S5] | Modal, solved | Mallet hardness, two or four mallets, pedal | Velocity: mallet; pressure: fan or roll |
| Tubular bells | The heard note is not a mode [snippet, S7] | Modal, solved | Hammer at the cap | Velocity: hammer; pressure: damp |
| Taiko | Two heads and the air between [snippet, S13] | Two coupled membranes [snippet, S13] | Whole-arm stroke, rim, rolls | Velocity: weight; pressure: roll; slide: centre to rim |
| Tabla | Paste patch makes overtones whole numbers; first mode at 1.07 [read, S11] | Loaded membrane [read, S11] | Strokes with resting fingers; bayan bends under the wrist [read, S12] | Velocity and slide: stroke; pressure: bend |
| Glass harmonica, bowls | Rubbing excites the lowest mode and its exact harmonics; frequencies grow roughly with n² [read, S33] | Friction on mode pairs (Bowl has it) | Wet finger: light and slow. One study: about 0.15 N, and no tone above some 25 cm/s [snippet, S34] | Pressure: rub; slide: water |
| Cristal Baschet | Friction on glass rods, metal radiators; "whiskers" add highs [snippet, S35] | Minimal model with stability analysis, 2023 [snippet, S35] | Wet fingers, speed and force | Pressure: force; slide: cone |
| Waterphone | Rods round a pan with water; body mainly a resonator [snippet, S36] | None found | Bow, mallet, tilt | Pressure: bow; slide: bow position; bend: water |

### 3.3 Strings

| Instrument | Physics that matters | Best model found | Gesture | On Push pads |
|---|---|---|---|---|
| Sitar | Curved bridge, 11 to 13 sympathetic strings, side pull up to a fifth [snippet, S14] | Modal string and curved obstacle [snippet, S44] | Meend, chikari drone strokes | Pressure: meend; slide: thread; a drone lane |
| Tanpura | Thread makes a second contact; the sound grows for half a second [read, S3] | Closed-form modal model [read, S3] | Four strings, round and round, no accents | Hold one pad; pressure: speed or shimmer |
| Koto | Movable bridges; left hand presses behind them [snippet, S40] | None found in English | Bend after the pluck, release down to the note | Pressure: bend (exists) |
| Shamisen, biwa | Sawari strengthens and lengthens partials 6 to 20; tiny changes of the nut change the tone [snippet, S15] | One-sided string contact with a stick-slip pluck [snippet, S15] | Wide plectrum strikes string and skin | Velocity: pick and skin; slide: sawari |
| Oud | Double courses, no frets, soft plectrum | Waveguide by the Helsinki group [snippet, S25] | Slides, tremolo, quarter tones | Bend: slide; pressure: tremolo |
| Kora | Two rows of strings on a skin | None found; a study of the related Akan *seperewa* measures its pitches [read, S45] | Two thumbs and two index fingers [memory] | Velocity; slide: place; Rake for rolls |
| Guitars, bass | Pluck place and hardness, two polarisations, stiffness, body or pickups | Waveguide family [read, S26]; bass with 11 techniques [snippet, S23] | Palm, bend, hammer-on, slap | As 2.7 |
| Slide guitar | Continuous length, noise from the winding, string behind the tube | Real-time model [snippet, S24] | Glide and vibrato of the tube | Bend: tube; pressure: vibrato |
| Violin family | Stick-slip, one corner per period; bow force has a lower limit | Waveguide or finite differences; recent work on two minimum bow forces, unread (arXiv 2609.14990) | Speed, force, place of the bow | Rosin covers it |
| Hurdy-gurdy | Endless bow and a hammering loose bridge [snippet, S27] | No paper with wheel speeds found | Wrist pushes | As 2.8 |

### 3.4 Breath and voice

| Instrument | Physics that matters | Best model found | Gesture | On Push pads |
|---|---|---|---|---|
| Winds, brass | Nonlinear valve on a bore | Digital waveguides [read, S26]; Reed has it | Breath, tongue, lip | Reed covers it |
| Didjeridu | The mouth *subtracts*; bore resonances are not harmonic [snippet, S38] | Lips, bore and mouth, JASA 2006 [snippet, S38] | Circular breathing, vowels, voice | Pressure: hum; slide: tongue; velocity: accent |
| Sygyt, khoomei | One source, two merged formants [read, S28] | Two constrictions in a tube [read, S28]; 20-point spline [read, S29] | Tongue moves, drone stays | Slide: which overtone; pressure: how much |
| Kargyraa | False folds close every second cycle [snippet, S30]; one later study found them at the same rate as the true folds [snippet, S30], so the detail is open | Source model with period doubling | Deep register with vowels | Pressure: depth; slide: vowel |
| Choir | Scatter of pitch and time [read, S39] | Vowel has it | Vowel, swell | Pressure: swell; slide: vowel |

### 3.5 Tunings that have a source

| Tuning | Cents | Source |
|---|---|---|
| Balinese *tirus* | 0, 197, 377, 724, 828, 1200 | after Tenzer 2000 [read, S9] |
| Balinese *sedeng* | 0, 136, 291, 670, 804, 1200 | same |
| Balinese *begbeg* | 0, 120, 234, 666, 747, 1200 | same |
| Marimba de chonta, seven equal steps | 171.4 per step | seven of ten traditional instruments, 2015; the other three divide the octave into eight or nine [read, S6; calc] |
| Marimba de chonta, older instruments | 164 per step, octave 1147 | nine instruments made 1950 to 1986, mean ratio 1.94 [read, S6; calc] |
| Mbira dzavadzimu, Nyandoro area | steps 162, 181, 173, 168, 168, 178, 170 | African Music journal [snippet, S46]; the steps add up to 1200 [calc] |
| Slendro | about 240 per step, a rough idea, not a tuning | [snippet, S47] |

- Every gamelan has its own tuning, and forcing it into twelve notes loses it [read, S48]. Offer the three Balinese ones as *examples*, named with their source. Never label one "the gamelan scale".
- Reference data for Java: Surjodiningrat and others, 1972 and 1993, 76 gamelans. The book is protected; I did not find the numbers [snippet, S47].
- Kora tunings are named Tomora Ba or Silaba, Sauta, Hardino, Tomora Mesengo [snippet, S49]. I found no cents, so ship none.
- Handpan layouts: D Kurd is D3, A3, Bb3, C4, D4, E4, F4, G4, A4; D Celtic minor has C5 instead of Bb3 [snippet, S50]. Makers differ. These fit Live's own scale mode.

### 3.6 Names and respect

- Use the players' own words in help texts, spelled as the source spells them: dayan, bayan, meend, jvari, sawari, ombak, chien. Keep parameter names plain English.
- **Didjeridu, not yidaki.** Yidaki belongs to the Yolngu; other peoples have more than forty names of their own. Yolngu law regulates making and playing [snippet, S51]. Call our body "Long tube", use no Aboriginal designs, and claim nothing about ceremony.
- Mbira dzavadzimu is played in the bira, a ceremony for ancestors [snippet, S43]. Do not write "ritual" or "tribal" in preset names. The same goes for "exotic", "oriental" and "ethnic" anywhere.
- Khoomei, sygyt and kargyraa are three styles, from Tuva and Mongolia [memory]. Do not use one name for all.
- Write the origin in each kit's description: people, place, instrument, one recommended artist or archive. That costs nothing and tells the user where to listen [judgement].

### 3.7 Rights

| Subject | State |
|---|---|
| Hang and handpan shape | The maker reports: Bern, 2 July 2024, design protected; Swiss Federal Court dismissed an appeal, 27 Feb 2025; Colmar, France, 4 Dec 2024, confirmed; a further Bern decision on 16 June 2026 whose content I could not see [snippet, S4]. [CORRECTED 28 Dec 2026, added: by the maker's summary that decision confirms the protection again, after looking at newer European and German rulings, and could still be appealed until the end of August 2026. A critic's blog says that some shapes were called borderline. The first decision covered Swiss, German and Dutch law [snippet].] The other side disputes the scope. This concerns the *object's look*. I saw nothing about sound. Avoid name and shape |
| Digital waveguides | US 4,984,276 goes back to 1986 and was granted in 1991 [snippet, S52]; 17 years from grant ended in 2008 [calc]. A review says many early patents have expired [snippet, S52] |
| Commuted synthesis | US 5,500,486: number from memory, status **not verified**. Not needed; none of the briefs uses it |
| Waterphone | US 3,896,696 of 1975, listed as expired [snippet, S36]. The word was a US trademark, no. 965,592, also listed as expired [snippet, added 28 Dec 2026; https://trademark.justia.com/724/06/waterphone-72406941.html]. Newer rights were not ruled out, so describe it and do not use it as a name |
| Trautonium, ondes Martenot | Patents of the 1930s to 1950s, long over [memory]. Names may be in use by today's makers: do not use them as product names |
| Code | STK is MIT-style. The licence header of Faust's `physmodels.lib` was **not** confirmed [snippet, S53]. `nlm` and `jaxdiffmodal` are on GitHub; licences not checked, code not opened |
| Factory sounds | None used, none described |

---

## 4. Sources

S1 https://ableton.github.io/plugins/mpe-support-plugins · https://forum.juce.com/t/sending-mpe-messages-from-vst3/62771 · https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/About+MIDI/Index.html
S2 https://help.ableton.com/hc/en-us/articles/11535414344476 · https://www.ableton.com/en/live-manual/12/using-tuning-systems/ · https://help.ableton.com/hc/articles/10998372840220-ASCL-Specification
S3 van Walstijn, Bridges, Mehes, tanpura string synthesis, DAFx-16. https://pureadmin.qub.ac.uk/ws/files/94023894/25_DAFx_16_paper_08_PN.pdf
S4 https://panart.ch/en/copyright · https://panart.ch/en/copyright/swiss-federal-court-dismisses-appeal · https://www.mll-news.com/copyright-protection-on-the-design-of-a-music-instrument/?lang=en · other side: https://paniverse.org/hcu-vs-panart-a-profitable-long-running-saga/
S5 https://www.yamaha.com/en/musical_instrument_guide/marimba/mechanism/mechanism003.html · vibraphone discs: https://www.wikipedia.com/wiki/Vibist
S6 Useche, Hurtado, Demmer, marimba de chonta, 2018. https://arxiv.org/abs/1802.10162
S7 https://en.wikipedia.org/wiki/Strike_tone · https://hyperphysics.gsu.edu/hbase/Music/tbell.html · https://www.hibberts.co.uk/tubular-bells/
S8 McNeil, Mitran, mbira spectrum. https://core.ac.uk/download/482072956.pdf · kalimba tine video study: https://bvbvf1.bib-bvb.de/vufind/PrimoRecord/cdi_crossref_primary_10_1121_1_3654995 · https://en.wikipedia.org/wiki/Mbira
S9 Linke, Wendt, Bader, gamelan orchestras, 2024. https://arxiv.org/abs/2409.03713
S10 https://physics.byu.edu/faculty/gee/gamelan · https://physicstoday.aip.org/news/balis-beating-gong
S11 Malu, Siddharthan, Acoustics of the Indian Drum, 2000. https://arxiv.org/abs/math-ph/0001030
S12 Patranabis and others, tabla strokes, 2015. https://arxiv.org/abs/1510.04880
S13 Suzuki, Hwang, coupled drum heads, 2008. https://www.jstage.jst.go.jp/article/ast/29/3/29_3_215/_article · nagado-daiko: https://www.jstage.jst.go.jp/article/ast/30/5/30_5_348/_article
S14 https://en.wikipedia.org/wiki/Sitar · https://ragajunglism.org/ragas/instruments/sitar/
S15 Taguti and others. https://www.jstage.jst.go.jp/article/ast/22/3/22_3_199/_article · https://www.jstage.jst.go.jp/article/ast/29/3/29_3_203/_article · https://www.jstage.jst.go.jp/article/ast/38/5/38_E1633/_article/-char/en
S16 Monteil, Touzé, Thomas, steelpan, ICSV19, 2012. https://perso.ensta-paris.fr/~touze/PDF/ICSV2012Monteil.pdf
S17 https://hal.archives-ouvertes.fr/hal-01084240
S18 https://physicstoday.aip.org/quick-study/the-extraordinary-sound-of-the-hang · https://acoustics.org/pressroom/httpdocs/155th/wessel.htm · Alon's thesis https://etheses.whiterose.ac.uk/12260/
S19 https://www.phys.unsw.edu.au/music/people/publications/Rossingetal1983.pdf · https://sam.ensam.eu/bitstream/10985/15360/3/LISPEN_JASA_2018_THOMAS.pdf · Fletcher 1985: summary only
S20 Bilbao, Webb, Wang, Ducceschi, Real-time Gong Synthesis, DAFx 2023. https://www.dafx.de/paper-archive/2023/DAFx23_paper_19.pdf
S21 nlm, 2026. https://arxiv.org/abs/2603.10240 · also Diaz, Sandler, DAFx25 [read] https://arxiv.org/abs/2505.05940
S22 https://doepfer.de/traut/traut_e.htm · https://en.wikipedia.org/wiki/Trautonium · https://www.analoguehaven.com/doepfer/a-104/manual.pdf · Donhauser (German) https://www.deutsches-museum.de/assets/Verlag/Download/Studies/studies-11-download.pdf
S23 Kramer, Abeßer, Dittmar, Schuller, ICASSP 2012 https://publica.fraunhofer.de/handle/publica/378203 · DAFx 2013 https://dafx.de/paper-archive/details/DcaUkqnjQIElJEhslLZS_Q
S24 https://nime.org/proc/pakarinen2008 · Puputti's thesis https://core.ac.uk/download/80702264.pdf
S25 https://vbn.aau.dk/da/publications/2d8fb934-2c3c-4a0a-b0bd-7362504ad086 · Erkut's thesis: summary only
S26 Tablas de Paula, Smith, Välimäki, Reiss, Four Decades of Digital Waveguides, 2026. https://arxiv.org/abs/2604.12878
S27 https://waterpigs.co.uk/articles/chien/ · https://waterpigs.co.uk/articles/gurdy-playing/ · https://en.wikipedia.org/wiki/Hurdy-gurdy
S28 Bergevin and others, Tuvan throat singing. https://doi.org/10.1101/725267 , read via https://www.alphaxiv.org/abs/10.1101/725267 ; later in eLife 9:e50476
S29 Cámara and others, DAFx26. https://arxiv.org/abs/2606.04943
S30 https://acoustics.org/pressroom/httpdocs/144th/Sakakibara.htm · Lindestad 2001, doi 10.1016/S0892-1997(01)00008-X · https://pmc.ncbi.nlm.nih.gov/articles/PMC3663863
S31 Najnudel and others, IEEE/ACM TASLP 28, 2020. https://ondes.net/publications/Simulation%20of%20an%20Ondes%20Martenot%20Circuit.pdf
S32 https://en.wikipedia.org/wiki/Ondes_Martenot · https://www.perfectcircuit.com/signal/ondes-martenot-history · https://ondes.net/publications/memoire%20Ondes%20Martenot.pdf
S33 Terwagne, Bush, Tibetan singing bowls, 2011. https://arxiv.org/abs/1106.6348
S34 https://acoustics.org/pressroom/httpdocs/147th/Rossing_Harmonicas1.htm · https://osu.repo.nii.ac.jp/record/2425/files/001-018.pdf
S35 Couineaux, Ablitzer, Gautier, 2023. https://acta-acustica.edpsciences.org/10.1051/aacus/2023041 · whiskers, 2025: https://acta-acustica.edpsciences.org/10.1051/aacus/2025024
S36 https://en.wikipedia.org/wiki/Waterphone · Hopkin https://www.taylorfrancis.com/chapters/edit/10.4324/9781003003526-10/waterphone-bart-hopkin · https://blog.oup.com/2017/08/10-facts-waterphone/
S37 https://nmc.emuseum.com/objects/289/hammond-novachord · https://www.discretesynthesizers.com/nova/intro.htm · https://en.wikipedia.org/wiki/Novachord
S38 Tarnopolsky and others, Nature 436, 2005. https://www.phys.unsw.edu.au/jw/reprints/Tarnopolskyetal.pdf · Fletcher and others https://www.phys.unsw.edu.au/jw/reprints/Fletcheretal.pdf · https://newt.phys.unsw.edu.au/jw/yidakididjeridu.html
S39 Chandna, Cuesta, Gómez, unison singing, ISMIR 2020. https://arxiv.org/abs/2009.09875
S40 https://en.wikipedia.org/wiki/Hiraj%C5%8Dshi_scale · https://en.wikipedia.org/wiki/Koto_(instrument)
S41 https://physicstoday.aip.org/news/playing-with-electromagnetic-waves-the-science-of-the-theremin · https://www.soundonsound.com/reviews/moog-etherwave · https://web.physics.ucsb.edu/~lecturedemonstrations/Composer/Pages/60.17.html
S42 https://instruments-du-monde.com/en/blogs/handpan/how-to-play-handpan · https://masterthehandpan.com/masterclass/level-3-advanced
S43 https://uark.pressbooks.pub/musicinworldcultures/chapter/shona-bira/ · https://omeka-s.grinnell.edu/s/MusicalInstruments/item/1828 · https://www.wikipedia.org/wiki/Deze
S44 Siddiq 2012 https://journals.pan.pl//Content/101574/PDF/10_paper.pdf · https://link.springer.com/10.1007/s11071-023-09046-w · Valette's two-point bridge, reviewed in https://pureadmin.qub.ac.uk/ws/files/10528686/isma14a.pdf
S45 Walls and others, seperewa songs, 2024. https://arxiv.org/abs/2411.08234
S46 https://journal.ru.ac.za/index.php/africanmusic/article/view/828/484
S47 https://pages.hmc.edu/alves/laras.html · https://core.ac.uk/download/322381808.pdf
S48 Herho and others, 2026. https://arxiv.org/abs/2602.14560
S49 https://journal.ru.ac.za/index.php/africanmusic/article/view/1145/603 · https://folkways-media.si.edu/docs/folkways/artwork/FW08514.pdf
S50 https://tonefield.pages.dev/docs/instruments/scales/ · https://www.cosmoshandpan.com/blogs/news/what-is-d-kurd-handpan
S51 https://yidakistory.com/dhawu/introduction · https://theconversation.com/friday-essay-the-remarkable-yidaki-and-no-its-not-a-didge-74169
S52 https://uspto.report/patent/grant/4984276 · https://en.wikipedia.org/wiki/Digital_waveguide_synthesis
S53 https://faustlibraries.grame.fr/libs/physmodels · https://tracker.debian.org/media/packages/f/faust/copyright-2.77.3ds-2

---

## 5. What I could not find out

1. **Whether per-note bend reaches our VST3 in Live.** Needs Live. Everything in 2.1 hangs on it.
2. The text of Ableton's MPE page and of the tuning manual: only summaries seen.
3. Whether Push standalone shows and plays tuning systems; one beta-time forum post says that Push 3 follows a loaded tuning.
4. Numbers for: how fast a pan's second partial grows; handpan air resonance and decay; steelpan damping; taiko strokes and pitch fall; vibraphone fan speeds; kora, pelog and slendro cents from a primary source; hurdy-gurdy wheel speeds; anything measured on a waterphone.
5. The original Trautonium's formant range and divider limits. My numbers come from a modern replica.
6. Koto physics in English. No result.
7. Kargyraa: two studies disagree on the rate of the false folds.
8. Demand. I found no figures on what musicians want; the value column is my judgement.
9. Licences of `nlm`, `jaxdiffmodal` and Faust's `physmodels.lib`.
10. How any of this sounds. Players of each tradition should hear the kits before they are published.

**Hosts to allow** in the session's network settings if someone continues: `ableton.github.io`, `help.ableton.com`, `www.ableton.com`, `dafx.de`, `www.jstage.jst.go.jp`, `acta-acustica.edpsciences.org`, `www.phys.unsw.edu.au`, `core.ac.uk`, `www.deutsches-museum.de`, `physicstoday.aip.org`, `etheses.whiterose.ac.uk`, `hal.archives-ouvertes.fr`, `physics.byu.edu`, `doepfer.de`.

---

## 6. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | Balinese scales and beats of 2 to 4 Hz | arXiv 2409.03713 |
| Holds, opened | Singing bowls: water lowers the pitch by about 4 semitones; rubbing gives the lowest mode and exact harmonics | arXiv 1106.6348 |
| Holds, opened | Gong plate: about 100 modes in real time | arXiv 2603.10240. Its warning about strong hits was added |
| Holds, opened | Marimba scales by Miñana: mean octave about 1147 cents | arXiv 1802.10162 |
| Limited | Tabla first mode at 1.07: one of two models in the paper | math-ph/0001030 |
| Corrected | 40 to 60 ms is the jump *into* overtone singing, not the move between overtones | bioRxiv 725267 |
| Limited | Choir spread of 20 cents is moment to moment, not a fixed detuning | arXiv 2009.09875 |
| Updated, searched | Hang cases; tuning applies to VST2 as well | maker's site, one law firm, Ableton digest |

**Still open:** whether per-note bend reaches our VST3 in Live. This decides brief 2.1, and only a test in Live can answer it.
