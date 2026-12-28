# 11. Legends: electromechanical and acoustic keyboards

Research date 2026-12-28. Field: tonewheel organ and rotating speaker, tine and reed electric pianos, Clavinet, Pianet, CP-70, tape-replay keyboards, string machines, combo organs, acoustic pianos, harpsichord, celesta, toy piano, pipe organ, accordion, harmonium. Builds on 03 and 04, and fits in with 08, 09, 12 and 13 of this series.

## 0. How to read this

| Mark | Meaning |
|---|---|
| [read] | I opened the source and read the passage |
| [read, second hand] | I read a permissively licensed project that quotes the original paper, patent or manual. Check the original before calling a number final |
| [snippet] | I only saw a search engine's summary |
| [measured] | I analysed openly licensed recordings myself. Method in section 9 |
| [calc] | My own calculation from the facts next to it |
| [repo] | Read in our own code or notes |
| [memory] | My background knowledge, no source opened |
| [judgement] | My opinion |

Legends are named here so that we know what we are talking about. None of these names belongs in a plugin, preset, picture or tag that we ship.

**Access.** The session's network refused most sites with papers and manuals (list in section 11). Many numbers below therefore come from my own measurements of free recordings. Nothing here was built or judged by ear.

---

## 1. Conclusions

1. **The biggest hole in the suite is the acoustic piano.** We have none, and reports 09 and 13 say the same. It can be modelled without samples: two MIT-licensed projects do it, and one reports how far it is from a recorded Steinway: 0.31 on seven notes, where a second real piano scores 0.29 on the same scale (0.32 to 0.34 over its ten test notes) [read, K2; its own test, not checked by me]. The risks are the attack and the top two octaves. Start with a felt upright, the most forgiving kind and the one people ask for in quiet music [judgement].
2. **The cheapest big win is Tine.** Its overtones, decay and pickup were set without recordings. Measured against real ones, the bell sits at the wrong pitch (6.27 times the note, real instruments 7.2 to 7.4), notes in the lower half ring only a third to a half as long as they should, and the reed type lacks its strongest trait, a third harmonic as loud as the second. These are mostly tables, not new code.
3. **One missing family deserves its own plugin: keys that touch strings directly.** The Clavinet (a rubber tip hits the string and stays there) and the harpsichord (a quill plucks it) share a string, a damper and a register switch. Nothing we have covers either.
4. **Drawbar's Vibrato is too clean, and its middle setting is probably too deep.** With the published coil values, the real line gives delays of 0.36, 0.54 and 0.80 ms [calc; CORRECTED 28 Dec 2026: the middle one was given as 0.48 ms]. Ours uses 0.35, 0.7 and 1.1 ms [repo]. The real line also stops everything above about 7.1 kHz and has moving peaks and dips of up to 6 dB, which a plain delay cannot give. This is the part players know best.
5. **A combo organ is Drawbar with another generator.** Twelve oscillators divided down, the same nine bars, a different wave, vibrato on the oscillators. That is one new choice in Drawbar, not a plugin.
6. **Pipe organ, accordion and harmonium are one plugin.** All three are rows of steady sources on a shared wind supply. The wind is what pressure should play.
7. **A tape-replay keyboard is possible without anybody's recordings,** because its charm is a rule, not a recording: every key always plays *the same* performance from the start, runs out after eight seconds, and has its own small speed fault. We can compute a fixed performance for each key. The original recordings are claimed by their owners; ship none.
8. **String machines are done.** Hearth has them. Presets only.
9. **Open recordings exist for almost everything in this field, but we should use them to measure, not to ship.** Exceptions with no open set found: Clavinet, Mellotron, harmonium. A correction to common lists: a CC0 accordion does exist (5.2 MB) [read].

### 1.1 Ranked build list

Value is what working musicians gain, effort is for this code base, both 1 to 10. [judgement]

| # | Build | Kind | Legends | Value | Effort |
|---|---|---|---|---|---|
| 1 | **Tine**: measured tables, overtones that differ from key to key, third type "Pluck" | extend | Rhodes, Wurlitzer, Pianet | 9 | 3 |
| 2 | **Parlour** (working name): piano with felt, upright, grand and stringed-harp bodies | new | acoustic pianos, felt piano, CP-70, honky-tonk | 10 | 9 |
| 3 | **Drawbar**: real vibrato line, percussion that takes its share | extend | tonewheel organ | 7 | 3 |
| 4 | **Quill** (working name): struck and plucked keyed strings | new | Clavinet, clavichord, harpsichord, lute stop | 9 | 6 |
| 5 | **Bellows** (working name): ranks on a shared wind | new | pipe organ, accordion, harmonium, harmonica | 8 | 6 |
| 6 | **Spool** (working name; taken by a free sampler plugin, choose another, see report 15, section 9.7): one tape for each key | new | Mellotron, Chamberlin | 8 | 6 |
| 7 | **Drawbar**: transistor generator | extend | Vox, Farfisa | 6 | 3 |
| 8 | **Anvil**: clamped rod, celesta bar with box | extend | toy piano, celesta | 5 | 2 |
| 9 | **Whirl** and Drawbar: rotor weight | extend | Leslie | 5 | 2 |
| 10 | **Hearth**: six presets | presets | Solina, Eminent and others | 4 | 1 |
| 11 | **Zither**, Partials: stopgap presets until 4 and 5 exist | presets | harpsichord, chamber organ | 3 | 1 |

**Skip:** a second string machine; a separate Pianet, CP-70 or combo organ plugin; a rotor effect beside Whirl; bundling sampled pianos in the installer; any set of tape recordings from the originals.

**Order.** 1, 3 and 9 first: a few days of table work, with checks. Then 4, because its string is needed again in 2. Then 2. Items 5 and 6 are independent. Item 1 and item 7 add entries to a choice parameter, which shifts existing automation of that parameter (report 09, conclusion 7), so do both before the first public release.

**Overlap with other reports.** Report 09's Snapshot needs a house piano. If Parlour exists, render its recordings from Parlour's engine and drop the separate piano recipe. Report 12 already gives Anvil new object tables: add the two tables of section 3.4 there, in the same change.

---

## 2. What can be modelled without samples, and what cannot

| Instrument | Convincing without samples? | Why, and what stays weak |
|---|---|---|
| Tonewheel organ, scanner, rotor | **Yes** | Fully described by gears, coils and rotors. The wooden cabinet is the vaguest part |
| Rhodes type | **Yes** | One rod, one pickup. Needs real tables and small faults from key to key |
| Wurlitzer type | **Yes** | One reed, one electric field. Same condition |
| Pianet | **Yes, easily** | Measured: one mode and a curved pickup, nothing inharmonic |
| Clavinet, clavichord | **Yes** | One string, one contact. A published model exists |
| Combo organ, string machine | **Yes** | They are electronic. Filters of the tabs have to be guessed |
| Harpsichord | **Yes** | Loudness hardly depends on touch, so one good table per key is enough. Soundboard and mechanical noise carry the realism |
| CP-70 type | **Mostly** | No soundboard, which removes the hardest part of a piano |
| Felt upright | **Mostly** | Dull attack hides weaknesses. Mechanical sounds need care |
| Grand piano, close and exposed | **Partly** | Attack and octaves 6 and 7 are the weak spots of the best open model [read, K2]. Not a rival to a 1 GB recording in a solo |
| Celesta, toy piano | **Yes** | Bars and rods. Every real toy piano is out of tune in its own way: seed it |
| Pipe organ, single stops | **Yes** | Steady sounds, additive. The room does half the work: use Places |
| Accordion, harmonium | **Mostly** | Steady tone easy. Slow start and pitch behaviour under low wind are poorly documented |
| Tape strings, flutes, choir | **The behaviour yes, the players no** | We can make our own ensemble with the same rules. It will not sound like the famous recordings, and no text should suggest it |

---

## 3. Extensions

### 3.1 Tine (23 parameters now, 24 after)

Everything in this table is a change to constants in `Technical/plugins/tine/src/voice.rs`. "Now" is [repo], "Real" is [measured] from sets R9 and R10 in section 7.

| What | Now | Real | Do |
|---|---|---|---|
| Second mode, tine | 6.267 | 7.30 7.26 7.38 7.35 7.41 7.16 7.38 (D3 G3 B3 D4 F4 B4 E5), 6.52 at D6 | 7.3, spread ±0.12 per key, falling to 6.5 at the top |
| Third mode, tine | 17.55 | 20.6 20.6 20.3 19.9 (F1 B1 D3 G3) | 20.3, spread ±0.4 |
| Extra short mode, tine | none | 1.72 at B1 falling to 1.43 at E5; T60 0.2 to 1.4 s; 29 to 65 dB down | add. Cause unknown to me |
| Second mode, reed | 5.4 | 4.50 4.70 4.37 4.38 (Ab3 Db4 Gb4 Ab4), T60 1.5 to 7 s, 39 to 56 dB down | 4.5, spread ±0.17 per key |
| Decay to -60 dB, tine, soft | 9 s at 131 Hz, slope -0.42 | 35 s F1 to A2, 25 s D3 to G3, 19 s B3 to D4, 14 s B4, 6 to 10 s E5 to D6, 4 s G6, 1.7 s C7 | table with those points; Decay scales it |
| Decay, reed | same | 19 s Ab2, 11 s Ab3, 8 s Db4 and Ab4, 4.5 s Db5, 2.6 s Ab6 | second table |
| Harmonics, reed, medium | second loudest | third as loud as second or louder (E2: -2 +2 -29 dB for 2, 3, 4), fourth about 20 dB below the third | re-fit the field curve until this pattern appears |
| Hard notes, reed | | start 5 to 6 cents flat and rise | pitch falls with swing: 6 cents at full level |

**Why the ratios are higher.** A rod clamped at one end has 1 : 6.27 : 17.55. The tuning spring adds weight near its tip. My calculation for a point weight of 20 to 30 % of the rod's own at the very tip gives 1 : 7.0 to 7.4 : 20.5 to 22.3 [calc]. The patent text says the spring's place moves the ratio from note to note [read, second hand, K4], which explains the scatter. Report 03 and most open code use the bare rod.

**Type "Pluck" (Pianet).** A sticky pad lifts the reed and lets go [snippet, S1]. Measured: partials exactly harmonic, no bell at all, so no second mode. Harmonics 2 to 6 against the first, hard touch: F1 +1 -5 -4 -13 -8; A2 -3 -12 -13 -23 -23; A3 -8 -24 -30 -46 -51; A4 -14 -53 -56. Softest to hardest changes harmonic 2 by only 3 to 8 dB, so shrink the velocity range. Decay: 64 to 85 s F1, 40 s A1, 24 s C#2, 14 s A2, 10 s A3 to C#4, 5 s A4 to C#5, 3.5 s F5 to C#6. Harmonic 2 dies about twice as fast. Key up: the pad falls back on the reed, a short soft stop.

**Wear** already gives each key its own pickup distance, offset, bell level, ring and loudness [repo]. What it does not change is the *pitch* of the overtones, which differs clearly between real keys. Let Wear scale the spreads in the table, with the full measured spread at 50 %. **One new parameter:** Sympathy (open rods that ring along a little, off by default). Hardness, Key noise and the rest stay.

**Existing presets will sound different.** Longer decay fills up mixes, so set Decay in each preset again and listen to all eight.

**Accept when:** ratios within 1 % of the table at eight keys; decay within 15 %; at Wear 50 % the bell pitch of neighbouring keys scatters by about 1 to 2 %; at 0 % it follows a smooth line; load under 6 % for eight notes.

**Presets:** round ballad tine; hard bark in the low middle; dirty reed through a small amp; soft reed with slow tremolo; sticky-pad comping, dry; the same with rotor; worn school instrument; tines with pedal down.

### 3.2 Drawbar and its vibrato (22 parameters now, 25 with Ping share, Generator and Weight)

**The line** [read, second hand, K4; the original is a DAFx-16 paper I could not open]. 18 coils of 500 mH, 17 capacitors of 4 nF and a last one of 1 nF, 15 kΩ at the end. Vibrato drives it directly, chorus through 22 kΩ. A rotor at 412 turns a minute (6.87 Hz) sweeps over nine of 19 taps and back:

| Mode | Taps | Total delay [calc] | Ours now [repo] |
|---|---|---|---|
| 1 | 1 2 3 4 5 6 7 8 9 | 0.36 ms | 0.35 ms |
| 2 | 1 2 3 5 7 9 11 12 13 | **0.54 ms** [CORRECTED 28 Dec 2026: was 0.48. Tap 13 lies 12 sections of 44.7 µs down the line] | 0.7 ms |
| 3 | 1 2 4 7 10 13 16 18 19 | **0.80 ms** | 1.1 ms |

- The rotor fades between neighbouring taps in a straight line. Do not use a smooth delay reader: the small notches in between are part of the sound [read, second hand].
- Taps are uneven, so the pitch moves unevenly: in mode 3 about ±0.5 % at the ends and ±1.5 % in the middle, ±1.1 % on average, about 19 cents [calc; CORRECTED 28 Dec 2026: was ±0.4 % and ±2.2 %. One to three sections of 44.7 µs per step of 9.1 ms cannot give more than 1.5 %]. The patent speaks of about 1.5 %, and the MIT project measures ±1.5 % in its own circuit model, because reflections in the line add to the sweep [read, second hand]. Our mode 3 averages 1.5 % [calc], so its depth may be right for the wrong reason. Build the circuit and let the depth follow; do not tune it by the delay times alone.
- Above 7.1 kHz the line is closed: -34 dB at tap 5 for 8 kHz. Below it, level differs by up to 6 dB from tap to tap and moves with the sweep [calc].
- The first six taps are 2.9, 2.8, 2.0, 1.5, 0.8 and 0.6 dB quieter: a slight tremolo [read, second hand].
- Fundamentals under about 80 Hz go round the line [read, second hand].
- **Code.** Solve the ladder as one tridiagonal system per sample with fixed factors. About 300 operations, once for the whole organ, not per note [read, second hand]. Without correction for the sample rate the upper edge lands about 6 % low at 48 kHz: accept it, or correct at 6 kHz.

**Percussion.** Slow and fast differ by a factor of 4.1, from the resistor values [read, second hand]. Players time them at about 4 to 5 s and 1 s until inaudible [snippet, S2]. In normal volume the borrowed bar drops by about 1.8 dB, and the 1 foot bar is silent while percussion is on [read, second hand]. **Add** `Ping share` (off, or as on the originals). Our default of 420 ms is a fast setting; name two presets fast and slow.

**Contacts.** One idea from the same project fits Push very well: pressing a key *partly* closes only some of its nine contacts, bar after bar. We have "Open bars" already; offer "Contacts" as a fifth Press choice.

**Second generator, for combo organs.** Choice `Generator`: Wheels, Round, Reedy.
- 12 oscillators at equal temperament, divided by 2 for the lower octaves, so octaves are locked and fifths beat [snippet, S3].
- *Round*: triangle-like wave. *Reedy*: narrow pulse through a high-pass [judgement]. The well known British type has 16', 8', 4' and mixture bars plus two tone bars that blend the two waves; vibrato has one speed and one depth [snippet, S3]. The Italian type has tabs instead of bars, light or heavy and slow or fast vibrato, and a booster [snippet, S4].
- Vibrato on the 12 oscillators, not the coil line: 5.5 and 7 Hz, ±10 and ±25 cents. These four numbers are my starting guess: I found no measurement.
- Rotor to Brake by default, percussion off, key click shorter and harder.
- Accept when: all octaves of a note keep a fixed phase for 10 minutes; loudest alias of C8 below -80 dB; load under Drawbar's present figure.

**Rights.** The organ patents date from 1934 to 1945 and are long expired. One newer patent, US 10199024 B1, covers turning *any audio input* into tonewheel-like tones with modal filters [snippet, S5]. We synthesise from keys, so stay with that, and do not build such an effect. [CORRECTED 28 Dec 2026, added: it was granted on 5 February 2019 with a priority date of 1 June 2016, so it could run until about June 2037 [snippet; calc]. Its abstract also names vibrato and chorus processing and pickup distortion. The circuits of the 1930s and 1940s are older and free, but somebody should read the claims before we release a new vibrato line in Drawbar.]

### 3.3 Rotor weight, for Whirl and Drawbar

| Source | Horn slow, fast | Horn up, down | Drum slow, fast | Drum up, down |
|---|---|---|---|---|
| Ours [repo] | 48, 405 rpm | 0.9, 1.0 s | 40, 342 rpm | 5.5, 4.8 s |
| Maker's current manual [snippet, S6] | 44, 402 | 1.8, 2.4 s | 42, 372 | 7, 5.5 s |
| Maker's old service manual [read, second hand] | none given | none given | none given | down 5 to 8 s, else tighten the belt |

Speeds are right. Belts and grease vary, so add one knob, `Weight`, 50 to 250 %, default 100 %, that scales all four times. At 200 % the horn matches the maker's current figures. Also: below 200 Hz the drum hardly modulates, because the wave is much longer than the drum [read, second hand]. Check that ours does not wobble the bass.

### 3.4 Anvil: two more bodies

| Body | Mode ratios | Decay [judgement] | Notes |
|---|---|---|---|
| Clamped rod (toy piano) | 1 : 6.27 : 17.55 : 34.4 [memory, confirmed by calc for the first three] | first mode 1 to 3 s, others under 0.3 s | hard plastic hammer, rods screwed into one block: seed each key ±15 cents and ±4 % on the ratios. No measured toy piano found |
| Celesta bar over a box | 1 : 2.76 : 5.40 [memory] | first mode 2 to 4 s | felt hammer. The wooden box lifts the fundamental, bigger bars sound less pure [snippet, S7]: one resonator per key at the fundamental, +8 dB |

Anvil's Shape is a continuous knob from string to bell, so new entries cannot be inserted. Use the object tables that report 12 proposes. Presets: toy piano, toy piano with felt, celesta, celesta with long pedal, music box, glass keys.

### 3.5 Hearth, Zither, Partials: presets only

- **Hearth** has 12 divided oscillators, registers, the three-delay ensemble and a phaser [repo]. The Dutch original has no dry signal, a crescendo and a sustain control [snippet, S8]. Six presets: slow strings, all ensemble; thin violin with phaser; low cello with fast attack; brass and strings; strings with an octave under pressure; dark strings for a filter sweep (chain with Sluice).
- **Zither**: harpsichord stopgap with velocity to level near zero, place 0.1, bright pick, no buzz. **Partials**: 8 foot flute (odd harmonics, section 4.3). Delete both when 4 and 5 ship.

---

## 4. New plugin briefs

House rules apply to all: at most 64 parameters, the first eight are the macros, chunks of at most 32 samples, nothing allocated on the audio thread, load for a normal chord under 15 %, one flat colour with ink drawing, plain words.

### 4.1 Parlour: a piano (row 2)

**Why loved.** The first instrument most people learn, the bed of most ballads, film cues and house records. Felt pianos have become a genre of their own. The electric grand with a harp instead of a soundboard is the bright, slightly wild sound of late 1970s and 1980s stages.

**Bodies.** Felt upright, Upright, Grand, Harp (no soundboard, one pickup per string), Tack (worn hammers, wider unison).

**Signal path**

```
key speed -> hammer (mass, felt F = K x^p, slightly lossy)
          <-> two strings per note, each: delay + tuning + 4 stiffness filters + loss
              strings meet at the bridge and exchange energy
          -> soundboard: 72 to 200 shared modes, stereo -> room
          +  two length-wise modes per bass note (metallic growl)
          +  shared open-string ringing with pedal, damper noise, key thump
Harp body: strings -> pickup curve -> gentle preamp, soundboard skipped
```

- **Strings.** Model two strings for every note even where the piano has three: enough for the two-part decay. Mistune 0.3 to 1.5 cents by key.
- **Stiffness.** B = e^(-0.1193 m - 6.012) + e^(0.0926 m - 13.64), m = MIDI note. The second term is nearly the same for all pianos [read, K1]. Below about 160 Hz use four second-order allpass filters fitted per key: they place partials 1 to 20 within a few cents [read, K3]. Fitting takes 2 to 14 ms per key [read, K1], so do all 88 on the loader thread or ship a table.
- **Hammer.** Exponent p from 2.3 in the bass to 3.0 at the top; contact about 4 ms in the bass, under 1 ms at the top, shorter when played hard; hits at about 1/8 of the string; 0.5 to 5 m/s [read, K1, K2].
- **Soundboard.** First body tones near 90, 200, 450, 1000, 2200 Hz [read, K1]. High-pass around 140 Hz, second order: real pianos hardly radiate the lowest fundamentals [read, K3].
- **Do not let it sound like an electric piano.** A bare string loop has too strong a second harmonic. The MIT felt piano dips it by 4 dB [read, K3].

**Targets, from CC0 recordings [measured]**

| Steinway B, top layer | C1 | C2 | C3 | C4 | C5 | C6 | C7 |
|---|---|---|---|---|---|---|---|
| Stiffness B | 2.4e-4 | 1.4e-4 | 1.2e-4 | 3.6e-4 | 1.2e-3 | 3.7e-3 | 9.7e-3 |
| First harmonic, decay early (s) | 17 | 7.6 | 9.4 | 2.5 | 0.8 | 1.2 | 1.1 |
| First harmonic, decay late (s) | 22 | 7 | 9 | 23 | 13 | 8 | 2.3 |
| First harmonic against the loudest (dB) | -41 | -3 | 0 | 0 | 0 | 0 | 0 |

| Knight upright | C#1 | B1 | A2 | D#3 | G3 | C#4 | B4 | A5 | C#6 |
|---|---|---|---|---|---|---|---|---|---|
| Stiffness B | 3.7e-4 | 2.4e-4 | 2.1e-4 | 1.9e-4 | 3.4e-4 | 4.0e-4 | 7.5e-4 | 2.0e-3 | 2.7e-3 |
| First harmonic against the loudest (dB) | -30 | -30 | 0 | -20 | 0 | -2 | 0 | 0 | 0 |

| Harp body (CP80) | D#1 | B1 | F#2 | D3 | A3 | D#4 | C5 | E5 | E6 | C#7 |
|---|---|---|---|---|---|---|---|---|---|---|
| Stiffness B | 1.0e-3 | 3.7e-4 | 2.4e-4 | 3.0e-4 | 3.3e-4 | 4.3e-4 | 8.1e-4 | 1.25e-3 | 3e-3 | 1e-2 |

- The Harp body differs in the bass only: several times stiffer there, because its lowest string is 68 cm against about 2.1 m in a concert grand [snippet, S9]. Its fundamentals ring long (25 s at D#1, 80 s at B1), and hard low notes have harmonics 2 to 4 up to 13 dB above the first. Tuning is stretched from -17 cents at D#1 to +43 at B7.
- Partials 1 to 20 within 3 cents of the formula. Early and late decay within 25 %. Decay "knee" visible in at least C4 to C6.
- Key up: 8 dB down after 0.1 s, 15 to 25 dB after 0.4 s [read, K2]. No dampers from about MIDI 89 upward [read, K3].
- Velocity 0.2 to 1.0: level 25 to 35 dB, centre of the spectrum up by at least an octave for the Grand and at most a third of an octave for Felt [judgement].
- Load: 32 sounding keys with pedal under 15 % of a core. One open model needs 19 % for pedalled chords, with peaks of 50 % of the buffer time [read, K2], so load is a real risk. Fix a limit on ringing keys and steal the quietest.
- **Release gate:** blind test against two CC0 pianos in a mix (drums, bass) and alone. In a mix it must pass; alone, Felt must pass and Grand may fail. Say so honestly in the guide.

**Eight macros.** Body (five steps) · Felt (distance and softness of hammer) · Brightness · Decay · Sympathy (open strings) · Noise (keys, dampers, pedal) · Age (tuning, uneven hammers, seeded) · Room.

**Pressure.** Default *Ring*: while pressed, damping lifts on the other open strings, so the chord blooms. Others: Bow (a soft feed that holds the note, which no piano can do), Mute (hand on the string), Brightness, Swell. **Slide.** Default *Place*: moves where the hammer hits on the next note and the listening point now. Others: Mute, Brightness. Per-note bend: up to ±2 semitones by changing the delay length.

**Picture.** The harp from the front: strings as ink lines whose thickness is their weight. Struck strings swing with their real level, the two strings of one note drift apart and together, and the felt strip slides in from below as Felt goes up.

**Coordinate.** Reuse the string of 4.2. Give the engine an offline render call so that Snapshot (report 09) can print its house piano with it.

**Rights.** Study K1 to K3 (all MIT) and credit them. Do not open phyano (GPL-3). Physical piano modelling is well published; I could not search patent registers.

### 4.2 Quill: struck and plucked keyed strings (row 4)

**Why loved.** The Clavinet *is* funk rhythm: short, bright, percussive, and it answers to damping with the left hand. The harpsichord gives instant period colour, and its precise attack cuts through any mix.

**Mechanisms.** *Tangent* (key presses a tip onto the string, which sounds as long as the key is down), *Quill* (plucks and passes), both playable together as layers.

**Signal path**

```
Tangent: key speed -> short soft blow that also becomes the string's end
         -> string (delay, stiffness, loss) -> two pickups, each a comb by position
         -> pickup combination -> four tone switches -> preamp
         key up: the far part joins in, pitch falls about 3 semitones, wool stops it
Quill:   key speed (hardly any effect) -> plucks up to three sets: 8', 8' nasal, 4'
         -> strings -> soundboard (30 to 60 modes) -> room
         key up: quill brushes the string again, felt damper, wooden click
```

- **Clavinet facts** [snippet, S10; one paper, not opened]: pitch falls about three semitones on release over the whole keyboard; string stiffness jumps between keys 23 and 24, near 150 Hz; two pickups in four combinations; switches named Brilliant, Treble, Medium, Soft; long decay, higher partials shorter and irregular; the paper judges bass stiffness audible. Its numbers are the first thing to fetch.
- **Clavichord** is the same mechanism, very quiet, on a soundboard, with pitch rising under finger pressure [memory].
- **Harpsichord, measured** (CC0 sets R1; keys by sounding pitch):

| | C2 | C3 | C4 | A#4 | C5 | C6 |
|---|---|---|---|---|---|---|
| Stiffness B, French | 0.9e-5 | 1.0e-5 | 3.1e-5 | 6.9e-5 | 7.3e-5 | |
| Stiffness B, unknown maker | 2.1e-5 | 2.2e-5 | 2.7e-5 | | 7.8e-5 | 1.9e-4 |
| Late decay of harmonic 1 or 2 (s) | 9 to 22 | 3 to 21 | 2 to 8 | 6 to 8 | 2 to 4 | 2 to 5 |

  About ten times less stiff than a piano, so two stiffness filters are enough. In the bass, harmonics 1 to 8 mostly lie within about 25 dB and the loudest is number 2 to 7, not 1. The pattern differs a lot from key to key: seed it.
- **Loudness.** The harpsichord cannot really play dynamics [snippet, S11]. Default: velocity changes level by 2 dB and moves the gap between the sets by a few ms. A knob opens it up to 20 dB.

**Targets.** Tangent: release drop 2.5 to 3.5 semitones within 15 to 60 ms, silent after 120 ms with the wool on, longer with it off. Swapping pickup phase must move the notches as computed. Attack from key to 90 % under 3 ms. Quill: pluck starts of three sets spread over 5 to 25 ms by key speed; release noise 25 to 40 dB below the note; stiffness within 30 % of the table. Eight notes under 6 %.

**Eight macros.** Touch (Tangent to Quill blend) · Pickup (or register) · Place (pluck or pickup position) · Brightness · Mute (slider damper) · Decay · Click (key and release noise) · Drive.

**Pressure.** Default *Bend* for Tangent, as on a clavichord: up to 60 cents sharp at full pressure, start above 20 % so that normal playing stays in tune. For Quill: *Second set* joins in. Others: Mute, Wah (a band-pass from 400 Hz to 2 kHz), Swell. **Slide.** Default *Place*: moves the pickup comb along the string, a sweep that no original can do. Others: Mute, Wah.

**Picture.** A view along the strings. The tip rises and pins the string or the quill flicks past it; the sounding part swings, the wool strip lies over the far part, two small bars show the pickups and can be dragged.

**Presets.** Funk rhythm, hard switches; octave bass line; slider muted sixteenths; wah under the finger; phased ballad clav; French two sets; nasal lute stop; 4 foot sparkle; bedroom clavichord with vibrato; quill and tangent stacked.

**Rights.** The Clavinet paper and its synthesis approach are published [snippet, S10]. Names stay out. STK and Faust give permissive string code (report 03).

### 4.3 Bellows: ranks on a shared wind (row 5)

**Why loved.** Pipe organ: endless notes, size, awe. Musette accordion: a shimmer that says Paris in one note. Harmonium: breath and warmth in folk, devotional and film music.

**Signal path**

```
keys -> valve per key (opens in 5 to 30 ms) ----------------+
wind: bellows pressure (slow), regulator, dips when many -> +-> up to 5 ranks
rank: 16 to 48 harmonics, each with its own start time and level,
      follow wind pressure in level, tone and a few cents of pitch
free reeds: 1 to 3 per key, tuned apart -> box or swell shutter -> room
```

- **Families.** Principal, stopped flute, string, reed pipe, free reed. Pitches 16, 8, 4, 2⅔, 2, mixture.
- **Free reed tone.** Sharp pressure pulses with many harmonics close to whole-number ratios [snippet, S12]. One harmonica measured at four notes (CC0): harmonics 1 to 12 all within about 20 to 33 dB, centre of the spectrum 1.5 to 2.7 kHz.
- **Wind and pitch.** More pressure lowers a free reed slightly; players reach 15 to 25 cents down only by half closing the valve [snippet, S12].
- **Tremolo tuning, measured** on a CC0 accordion, two reeds per key: beats 3.4 Hz at B3, 6.4 at A4, 6.6 at C5, 10 at E5, 13 at B5, 17 at G6. In cents 15 to 30, on average 22, with visible scatter. So: *cents nearly constant, beats rise with pitch*. Tuners quote 20 cents and 5 beats at A4 for modern French, 23 cents and 6 beats for old French, 10 for American, 15 for Italian taste [snippet, S13]. Offer Tremolo 0 to 30 cents plus seeded scatter of ±4.
- **Pipes, measured** (CC0). A stopped stop has odd harmonics: number 3 lies 6 to 23 dB down, number 2 lies 23 to 59 dB down. In most cases upper harmonics speak first and the fundamental last:

| Time from the start to 3 dB below full level | harmonic 1 | harmonic 2 | harmonic 3 |
|---|---|---|---|
| Quiet stop C3 | 259 ms | 101 | 84 |
| Quiet stop A2 | 227 ms | 195 | 120 |
| Renaissance organ 8', C3 | 101 ms | 47 | 117 |
| Renaissance organ 8', C4 | 54 ms | 11 | 1 |
| Renaissance organ 8', C5 | 10 ms | 4 | 8 |

  This order is the "chiff". An open-source organ (GPL, idea only, code not opened) also stores a start time and detuning for each harmonic [snippet, S14].
- **Velocity** does nothing to pipes. For reeds it sets the valve speed only.

**Targets.** Table above within 30 %. Eight harmonics per rank correct within 2 dB on five test keys. Ten notes with all ranks on: wind dip 3 to 8 % and pitch down 2 to 6 cents, recovery within 0.5 s, no wind effect when Regulator is at 100 %. Notes hold their level within 0.5 dB for a minute. Ten notes with five ranks under 12 %: share one table of harmonics per rank and drop harmonics above 16 kHz.

**Eight macros.** Instrument (pipes to accordion to harmonium) · Stops (adds ranks in a sensible order) · Wind (pressure) · Tremolo (reeds apart) · Chiff (speech) · Box (swell shutter or cassotto) · Unsteady (wind dips, leaks, key noise) · Room.

**Pressure.** Default *Bellows*: finger pressure is wind, so chords swell and brighten like an accordion, on each note alone. Others: Stops, Tremolo, Half valve (pitch down to -25 cents and darker), Swell box. **Slide.** Default *Stops*: adds the octave, then the fifth, for that note. Others: Tremolo, Box. An audio-thread rule: pressure at rest must still sound, so the floor of the wind is 40 % when no pressure arrives for a note.

**Picture.** A folding bellows in the middle that really opens and closes with the wind used. Above it one short line per rank, whose reeds or pipe mouths light up per key, two reeds drifting in their real beat.

**Presets.** Small chapel flute; full organ in a big room; positive with chiff; musette waltz; dry tango reeds, one row; folk squeeze with key clicks; devotional drone with pressure; tired harmonium; harmonica lead; slow film swell.

**Rights.** An accordion patent, US 6946594, dates from 2005 and concerns samples and bellows data ([snippet](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6946594); probably expired [memory]). [CORRECTED 28 Dec 2026: a second search could not find this patent, so neither the subject nor the expiry is confirmed. Look it up before Bellows is released.] Do not open Aeolus code.

### 4.4 Spool: one tape for each key (row 6)

**Why loved.** Flutes, strings and choirs that sound like a memory. Each key starts a real performance from its beginning, a little wrong each time in the same way.

**The rules that make the sound** (machine facts [snippet, S15])

| Rule | Original | In Spool |
|---|---|---|
| One tape per key | 35 keys, no transposing | a fixed seed for each key and tape: *the same* attack, vibrato and wrong notes on every press |
| It ends | about 8 s, then silence until the key comes up | same; `Length` 2 to 16 s, or endless |
| It starts late and soft | the tape has to get up to speed | speed from 0 to full in 15 to 60 ms, seeded per key |
| It must rewind | a spring pulls the tape back | fast repeats start later in the tape |
| Three tracks | the head slides between them, positions in between give two at once | `Track` blends A, B, C |
| Speed | 7.5 inches a second, ±15 % by knob, 50 Hz to 12 kHz | same range and band |
| Shared motor, own rollers | many keys at once slow the motor | shared slow drift, and a small own fault per key |

**Sources, all our own.** Compute each tape live from its seed: no memory, no loading. An ensemble is three to five players, each with its own start, pitch path and vibrato: *Flute* (few harmonics, breath noise, tremolo from the lungs), *Strings* (bowed saw through body resonances), *Choir* (glottal pulse through vowels), *Brass*, *Reeds*, *Low strings*. Vowel, Rosin and Reed in our suite have the needed parts [repo]. Render each player simply: the band limit and the noise hide a lot. An alternative is the shared bank `ct-bank` of report 09, but 35 tapes of 8 s at 32 kHz and 16 bits take 18 MB per track [calc], against a limit of 30 MB for everything.

**Signal path.** key → tape position and speed (start, wow, motor load) → players from the seed → track blend → record and replay curve, gentle saturation, 50 Hz to 12 kHz, hiss → mono amp → room.

**Targets.** Two presses of one key at the same settings are identical in every sample when wow is off. Neighbouring keys differ in vibrato phase, start and level (±2 dB). Silence at 8.0 s ±1 %. Press again after 100 ms: starts 0.3 to 1.5 s into the tape. Wow 0.15 to 0.4 % at 0.5 to 2 Hz, flutter 0.05 to 0.15 % at 6 to 12 Hz: my starting guess, no figures found. Ten held keys lower the pitch by 5 to 15 cents. Eight notes with two tracks under 12 %.

**Eight macros.** Track (A to B to C) · Tape set (Orchestra, Voices, Winds, Low) · Speed (±15 %, wide mode ±12 semitones) · Wear (wow, hiss, dropouts) · Attack (from the first moment of the tape, or later) · Length · Tone · Room.

**Pressure.** Default *Finger on the tape*: more pressure presses the tape harder to the head, so louder and brighter; light keys sound thin and unsteady, as on the original [memory]. Others: Slow the tape, Swell, Vibrato. **Slide.** Default *Track*: each note slides between two instruments. Others: Speed, Tone.

**Picture.** A row of vertical tapes, one per key. Played tapes run down with their own waveform printed on them and visibly run out; on release they snap back.

**Rights: be strict.** Known sets of original tapes are marked with a copyright line or forbid commercial use, and the only "public domain" claim I found is a forum post [snippet, S16]. Ship none, fit nothing to them by ear inside the repository, and say in the guide that the players are computed.

---

## 5. Evidence: the instruments

### 5.1 Electric pianos

| Fact | Evidence |
|---|---|
| Sets analysed: 1977 stage piano with 73 tines, EP200 type reed piano, Pianet T, CP80 | [measured], R9, R10 |
| Harmonics 2 to 6 at D3, tine, hard: +11 +5 +6 +4 -4 dB; soft: -7 -16 -52 -39 -55 | [measured]; that set was recorded with a treble boost, so trust pitches and decays more than levels |
| In hard notes the first harmonic *rises* while the others fall | [measured]. Likely because the swing leaves the curved part of the magnetic field as it shrinks [judgement] |
| Hammer tips get harder in five zones: 30, 50, 70, 90 durometer, then wrapped | [read, second hand, K4, from the maker's 1979 manual] |
| Tuned to equal temperament, not stretched | [read, second hand, K4] |
| Founding patent: low notes dwell about 17 s, high notes 3 to 5 s | [read, second hand, K4]. My measured figures are longer in the bass (35 s to -60 dB). Different definitions or a different instrument |
| Overtones clearly inharmonic, tone bar stores energy | [snippet](https://www.nime.org/proceedings/2011/nime2011_014.pdf) |
| Reed pickup works with 170 V between reed and plate | [snippet](https://en.wikipedia.org/wiki/Wurlitzer_electronic_piano) |
| Best paper on the overtones: JASA 148(5), 2020 | [snippet](https://iris.univpm.it/handle/11566/286030), not opened |

### 5.2 Organ

| Fact | Evidence |
|---|---|
| Gear pairs, 91 wheels, fold-back | same table as ours [repo] and [read, second hand, K4] |
| Same wheel used by two keys adds up less than double: 1.0, 1.6, 2.0, 2.3 for 1, 2, 3, 4 keys | [read, second hand, K4, from the patent]. Ours adds fully (+6 dB, a stated target in NOTES.md). Worth a listening test: it is a natural compressor for big chords |
| Keys are not equal: resistance wires tilt each bar over the keyboard by up to 17 dB | [read, second hand, K4, one chart by an enthusiast] |
| Leakage comes from wheels on the same axle, 48 numbers apart | [read, second hand, K4] |
| Wheels wobble: level changes at the wheel's own turning rate | [read, second hand, K4] |
| Speaker crossover 800 Hz, 12 dB per octave | [read, second hand, K4]; ours has 800 Hz [repo] |

### 5.3 Pianos

| Fact | Evidence |
|---|---|
| Distance to a recorded Steinway by a hearing model: open model 0.305 (seven notes, latest), a real Yamaha 0.294 on the same notes | [read](https://github.com/jeffbaumes/pianny), `docs/FIDELITY.md`; the project's own test |
| Fundamentals of the lowest octave in four real pianos: A0 24 to 52 dB below harmonics 2 to 6, E1 43 to 47 dB in two of them | [read, same]; my C1 figure (-41) agrees |
| Trap: strings that only ring along were computed every fourth sample; the steps made false tones at 6, 12 and 18 kHz. Smooth their output | [read, same] |
| Weak in that model: attack, C6 and C7 | [read, same] |
| Extra "phantom" partials from string length: C2 loud, 1249 Hz, 37 dB down | [read, same] |
| Double decay is there in recordings: C4 2.5 s then 23 s, C5 0.8 then 13 | [measured], R1 |
| Practice felt makes it warmer and darker | [snippet], link not kept |
| Commercial modelled pianos exist and sell, so players accept models | [snippet](https://blackoutaudio.com/blogs/comparisons/pianoteq-vs-arturia-piano-v3-best-piano-plugin) |

### 5.4 Tape, combo, harpsichord

| Fact | Evidence |
|---|---|
| Tape machine M400: 7.5 inches a second, ±15 %, 50 Hz to 12 kHz | [snippet, S15] |
| One article gives 42 feet for each tape, at 7.5 inches a second | [snippet](https://www.muzines.co.uk/articles/the-rime-of-the-ancient-sampler/10620) |
| Italian combo organ: 12 generator boards, divided down | [snippet](https://en.wikipedia.org/wiki/Farfisa) |
| No vibrato rate in Hz found for either combo organ | searched twice |
| A computationally cheap harpsichord model has been published: string, a second resonator for beating, a release thump, a soundboard filter | [snippet](https://doaj.org/article/8724dc0c97f64d13ac03db29cfccb353) |

### 5.5 Winds

Accordion tuning, pipe speech and free reed spectra are in section 4.3. A loud organ manual measured at C4 shows harmonics 1 to 8 within 17 dB, so a "full" registration needs many ranks or a bright one.

---

## 6. Does something of ours already do it?

| Legend | Ours | Honest state |
|---|---|---|
| Hammond | Drawbar | strong; vibrato weak, big chords grow too much |
| Leslie | Whirl, Drawbar | good; add weight |
| Rhodes, Wurlitzer | Tine | right idea, wrong tables |
| Pianet | Tine | missing, cheap |
| CP-70 | none | comes with Parlour |
| Clavinet, clavichord | Anvil preset "Nervous clavichord" | a mallet sound, no release drop, no pickups |
| Harpsichord | Zither | plucks, but plays like a guitar |
| Solina, Eminent | Hearth, Sway | done |
| Vox, Farfisa | Drawbar, Hearth | close; wave and vibrato missing |
| Acoustic piano | Partials preset "Small upright" | not a piano |
| Mellotron | Keepsake, Reel, Hearth in a chain | worn tone yes; fixed performance, end of tape, tracks no |
| Celesta, toy piano | Anvil presets | near; wrong mode table for rods |
| Pipe organ | Partials presets | tone yes; speech and wind no |
| Accordion, harmonium | Hearth, Reed, Partials, Mist presets | imitations; no reeds, no bellows |

---

## 7. Openly licensed recordings

Use them to measure and to compare. CC BY needs a credit wherever audio is passed on. Do not put any in the repository.

| Nr | Set | Licence | Size | Evidence |
|---|---|---|---|---|
| R1 | [VCSL](https://github.com/sgossner/VCSL): harpsichords English, Flemish, French, Italian and one unknown (58 to 122 files each); grands Steinway B (352 files), Kawai; uprights Knight, Yamaha; pipe organ 66, Renaissance organ 81; harmonicas; glockenspiels, vibraphone, psaltery | CC0 1.0 | 4282 files, about 20 to 75 MB per instrument | [read] |
| R2 | [VSCO 2 CE](https://github.com/sgossner/VSCO-2-CE): orchestra, organ, two uprights | CC0 1.0 | 3187 files | [read] |
| R3 | [Meta Piano](https://github.com/facebookincubator/Meta-open-sound): upright, 88 keys, 4 velocities | CC0 1.0 | 352 samples; bytes not found | [read] |
| R4 | [Salamander Grand V3](https://github.com/sfzinstruments/SalamanderGrandPiano), Yamaha C5, 16 velocities | CC BY 3.0 in its licence file; one list says public domain | 1.18 GB, or 394 MB at 44.1 kHz 16 bit | [read] |
| R5 | [Splendid Grand](https://github.com/sfzinstruments/SplendidGrandPiano/), Steinway | "Public Domain" per index | 77 MB | [read, index only] |
| R6 | Headroom Piano, Yamaha C3 | CC BY 4.0 per index | 156 MB | [read, index only] |
| R7 | [FreePats upright KW](https://github.com/freepats/upright-piano-KW), [old piano FB](https://github.com/freepats/old-piano-FB) (player piano, honky-tonk) | CC0 | not found | [read] |
| R8 | Felt piano by T. Guder, as [SFZ set](https://huggingface.co/datasets/cueharbor/starter-instruments) | public domain samples, CC0 map, by its page | 603 MB, or 127 MB as FLAC | [snippet], package size [read](https://github.com/thwnet/sgtm-samples) |
| R9 | [Greg Sullivan E-Pianos](https://github.com/sfzinstruments/GregSullivan.E-Pianos): CP80, Pianet T, Wurlitzer EP200 | CC BY 3.0 | 21.5 MB | [read] |
| R10 | [jRhodes3d](https://github.com/sfzinstruments/jlearman.jRhodes3d), 1977 | licence file: CC BY 4.0; the index page still says non-commercial. Trust the file, ask the author before passing audio on | 90 MB, mono 22 MB | [read] |
| R11 | [FreePats button accordion HN](https://github.com/freepats/button-accordion-HN), Hohner, 17 notes plus releases | CC0 1.0 | 5.2 MB | [read] |
| R12 | FreePats drawbar organ emulations, church organ emulation, synth strings | CC0 | 2 to 7 MB each | [read](https://github.com/thwnet/sgtm-samples) |

**Avoid:** Living Room Upright (CC BY-SA, share-alike), Maestro Concert Grand ("custom" terms), Piano in 162 (no licence stated), Sonatina (CC Sampling Plus), Iowa Steinway (free use stated, no formal licence; fine for measuring), PianoBook sets (free of charge is not a licence).

**No open set found:** Clavinet, Mellotron or Chamberlin, harmonium or reed organ, toy piano. A celesta pack on [Freesound](https://freesound.org/people/Macsat-Rd/packs/23781/) is listed as CC0, unchecked. An open [audio database](https://github.com/hcsrtg/libre-instrument-audio-database) marks the same gaps. For the Clavinet and a harmonium, a friend with an instrument, a microphone and an hour would help more than any paper.

---

## 8. Code: what may be opened

| Nr | Project | Licence | Use |
|---|---|---|---|
| K1 | [seanwilliamcarroll/physics](https://github.com/seanwilliamcarroll/physics), Rust, `docs/14-piano.md` | MIT | string design, stiffness law, hammer figures |
| K2 | [jeffbaumes/pianny](https://github.com/jeffbaumes/pianny), C, `docs/FIDELITY.md` | MIT | modal grand, test method, honest list of faults |
| K3 | [SpacekidLabs/FakePiano](https://github.com/SpacekidLabs/FakePiano), `docs/TECHNICAL_DESIGN.md` | MIT (its JUCE dependency is not usable for us) | felt upright, soundboard return, bass filters |
| K4 | [orange-dot/tonewheel91](https://github.com/orange-dot/tonewheel91), C, `docs/constants.md`, `docs/ep-constants.md` | MIT | organ and electric piano constants with sources |
| K5 | [denizsincar29/organ-rs](https://github.com/denizsincar29/organ-rs), Rust | MIT, but it holds test files made from a GPL organ: do not open `tools/oracle_setbfree.c`, be careful with `assets/key_matrix.tsv` | second view on scanner and rotor |
| K6 | [jpcima/string-machine](https://github.com/jpcima/string-machine) | Boost | ensemble and bucket-brigade delay |

**Do not open:** setBfree (GPL), Wheelhouse and OpenB3 (AGPL), TonewheelOrgan by matthewjwolff (GPL-3), Aeolus (GPL), OpenWurli (GPL-3) and everything derived from it, phyano (GPL-3).

---

## 9. How I measured

ffmpeg to 48 kHz mono; Blackman window of 1.2 to 2.5 s; peaks refined by a parabola; B from a fit of f(n) = n f0 √(1 + B n²); decay from a straight line through the level of one demodulated harmonic (0.05 to 0.5 s "early", 1.5 to 5 s "late"); inharmonic modes after removing harmonics within 6 Hz; reed pairs from a window of up to 4 s.

**Limits.** One instrument of each kind. Decay lines through beating strings are rough: treat single values as ±30 %. The stiffness fit failed on a few piano notes; I repeated those with a second search over pitch and B, or left them out. Levels depend on microphones and equalisation; pitches and ratios do not. Vibrato line figures come from my own circuit calculation with an ideal source, without the small level dividers of the first six taps.

---

## 10. Sources seen as search results only

- **S1** Pianet: https://en.wikipedia.org/wiki/Hohner_Pianet, https://innodesigntech.co.uk/mech-engineering/restoring-the-hohner-pianet-t-part-1/
- **S2** Percussion times: https://organforum.com/forums/forum/electronic-organs-midi/hammond-organs/36949-percussion-decay-times-on-b3-c3. Vibrato line in general: http://jhaible.com/legacy/interpolating_scanner_and_scanv/jh_interpolating_scanner_and_scanvib.html, https://modularsynthesis.com/modules/DJB-scanner/scanner.htm, https://bentonelectronics.com/service-manual-the-hammond-vibrato/. The paper with the coil values: https://dafx.de/paper-archive/details/nd_rFZKONvryB6uA-7xKrg
- **S3** Vox: https://en.wikipedia.org/wiki/Vox_Continental, https://downloads.arturia.com/products/vox-continental-v/manual/Vox-Continental-V_Manual_1_1_0_EN.pdf, https://www.voxac30.org.uk/vox_continental_1963_electronics.html
- **S4** Farfisa: https://en.wikipedia.org/wiki/Farfisa, https://www.combo-organ.com/Farfisa/Compact, https://www.smemmusic.ch/index.php/fr/node/1235
- **S5** Patent: https://patents.google.com/patent/US10199024
- **S6** Rotor times: https://www.hammond.eu/download/om-142h-122h.pdf; old manual https://www.scribd.com/document/898337232/Manual-Leslie-147
- **S7** Celesta: https://www.vsl.co.at/academy/percussion/celesta. Toy piano: https://en.wikipedia.org/wiki/Toy_piano
- **S8** String machines: https://en.wikipedia.org/wiki/ARP_String_Ensemble, https://www.soundonsound.com/reviews/eminent-310-string-synthesizer, https://www.kvraudio.com/forum/viewtopic.php?t=184869
- **S9** Electric grand: https://en.wikipedia.org/wiki/Electric_grand_piano, https://hollowsun.com/hs2/products/cp70/index.htm
- **S10** Clavinet: https://asp-eurasipjournals.springeropen.com/articles/10.1186/1687-6180-2013-103, https://www.researchgate.net/publication/235410033_A_pickup_model_for_the_Clavinet
- **S11** Harpsichord: https://www.dafx.de/paper-archive/2010/DAFx10/PerngSmithRossing_DAFx10_P93.pdf, https://link.springer.com/article/10.1155/S111086570440211X, https://www.akustinenseura.fi/wp-content/uploads/2013/08/o02.pdf
- **S12** Free reeds: https://physicstoday.aip.org/features/acoustics-of-free-reed-instruments, https://www.euracoustics.org/documents/14/AiP_2021_02_Accordion_acoustics.pdf, https://wiki.ubc.ca/Course:PHYS341/Archive/2016wTerm2/HarmoniumPitchBending
- **S13** Accordion tuning: https://accordionrevival.pages.dev/accordion-repair3/, https://www.mymusette.ca/Beat%20Cents%20Chart.html, https://www.accordionists.info/threads/learning-to-tune.6469/, https://tonalics.com/blog/how-to-tune-an-accordion
- **S14** Organ synthesis: https://github.com/Archie3d/aeolus_plugin (GPL), https://www.organnery.com/blog/organnery-3/customize-your-aeolus-organ-11
- **S15** Tape machine: https://en.wikipedia.org/wiki/Mellotron, https://www.outofphase.fr/en/mellotron-m400-en/ (the summary did not say which page held the speed and band figures; this one is my best guess), https://tangiblemediacollection.com/artifacts/mellotron-tape-frame, https://reverb.com/news/how-to-repair-a-mellotron-m400-a-look-inside-the-early-sampler-keyboard
- **S16** Tape rights: http://www.mikedickson.org.uk/tron/notes.html, https://modwiggler.com/forum/viewtopic.php?t=25823, https://www.kvraudio.com/forum/viewtopic.php?t=304393

---

## 11. What I could not find out

1. **Papers and manuals.** The network refused dafx.de, asp-eurasipjournals.springeropen.com, link.springer.com, hal.science, core.ac.uk, mdpi.com, soundonsound.com, colinpykett.org.uk, outofphase.fr, euracoustics.org, projekter.aau.dk, aaltodoc.aalto.fi and others; Scholar Gateway denied access. If the owner allows a few, take these first: **asp-eurasipjournals.springeropen.com** (Clavinet and harpsichord papers), **dafx.de** (vibrato line, tine and reed models), **hammond.eu** (rotor times).
2. **Clavinet numbers**: stiffness per string, decay, pickup distances, switch filters. They are in the paper above.
3. **Vibrato rate and depth of the combo organs**, and the filters behind their tabs. Schematics exist at combo-organ.com, unread.
4. **Wow, flutter and start time** of a tape-replay keyboard. My figures in 4.4 are guesses.
5. **Toy piano and celesta spectra.** No open measurement found; the ratios are textbook values.
6. **Harmonium**: spectrum, pressure and pitch. The harmonica is a stand-in.
7. **The cause of the extra mode** near 1.5 times the note in the tine recordings. It could be the bar beside the tine, or that one instrument. Check a second open recording before making it loud.
8. **Patents.** I could not open a register. Everything about expiry is by age or memory.
9. **What players want.** I found no poll or sales figures. The value column is judgement.
10. **By ear.** Nothing was listened to. Each table above needs a listening check after it is built.

---

## 12. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Holds, opened | Coil and capacitor values, tap lists, 412 rpm, edge near 7.1 kHz, percussion ratios | tonewheel91 (MIT) |
| Corrected | Middle vibrato setting: 0.54 ms, not 0.48 ms | 12 sections of 44.7 µs, recalculated |
| Corrected | Speed error in mode 3: ±0.5 to ±1.5 %, not ±0.4 to ±2.2 %. The average of ±1.1 % was right | recalculated |
| Holds, opened | Piano score of 0.31 against 0.29 for a second real piano, as that project's own test | pianny (MIT) |
| Holds, opened | Licences: jRhodes3d CC BY 4.0, VCSL CC0, Greg Sullivan's pianos CC BY 3.0 | licence files |
| Added, searched | US 10199024 B1 may run until about June 2037 | Justia and Google Patents digests |
| Not found | US 6,946,594 (accordion) | search gave nothing |

The three nominal delays are sections times 44.7 µs. The full circuit, with its end resistors, averages 0.37, 0.55 and 0.81 ms. Build the line from the parts and let these numbers be the check.

**Still open:** the CC0 licence of the accordion set was not confirmed. Read its licence page before measuring from it, and do not ship from it.
