# Proposal 1: the suite as the player with a Push would build it

28 December 2026. Written from one seat: a Push every day, with and without the computer, for chords, finger drumming, steps and effects.

**Marks.** [measured] = rendered here on our own library with a small test host. [read] = our reports or files. [snippet], [memory], [estimate] as usual. A design decision has no mark; it is a proposal. Nobody has heard any of this in Live or on a Push.

**Work.** Small (S) = tables, files, texts, start values. Medium (M) = one new shared part or one new part inside an engine. Large (L) = a new engine or a change that touches many tools. These are sizes, not days.

**Tests without Live** have letters:

| Letter | Test | Passes when |
|---|---|---|
| N | Null test | Every old preset gives the same samples as the old plugin |
| K | Knob test | Each of the first eight knobs is audible with the start sound: 2 dB of change, or 2 LU, or 0.3 octaves, or 8 points of width. No knob but a level jumps by more than 12 LU |
| G | Gesture test | Press, Slide and Side are each audible. Full press never makes the note quieter. Other notes change by less than -60 dB |
| C | Chord test | 10, 16, 24 and 32 moving notes: load limits of report 36, lowest note always there, peak at most 0 dBFS |
| P | Page test | In every mode at least 6 of 8 first knobs keep their meaning in tools you play, 5 of 8 in tools you mix with |
| D | Drum test | The Rack file holds one copy per pad, notes and choke groups are right |
| L | Listening | People compare sounds blind. Needs ears, not Live |

---

## 0. Ten decisions

1. **52 tools: 26 instruments and 26 effects.** A tool of its own when its knobs or its fingers do something else. 30 modes in 14 tools stay, plus the two of Sampler (47 today without Sampler [read]).
2. **Two FM tools.** FM Synth for chords, FM Bass & Drums for one low or struck sound. With a stop rule.
3. **Step Synth** is the old Groovebox, renamed. It does not grow.
4. **One new large instrument, Layer Synth:** four layers, eight pages of eight, one finger from quiet to loud.
5. **Same places, own words.** Left four knobs: how it sounds. Right four: how long, how it moves, how far away. Report 33 showed that shared *names* mislead. Shared *places* do not.
6. **The Sound knob.** Hold a chord, turn knob 9, hear the next preset, read its name on the Push. No window, no mouse.
7. **Chords live inside the instruments.** One pad can play a chord, and the finger still steers every note of it.
8. **The ghost hand.** Movement for each note works by moving a virtual finger. Nearly every engine understands fingers already, so hardly any engine needs new code.
9. **Twelve effect chains as Racks now, one tool "Multi FX" with the same twelve second.**
10. **No start value may put a chord out of tune or make it quieter.** Today a full press makes 8 of 27 engines quieter, two of them by more than 1 LU [measured].

---

## 1. How I judge

**The first minute.** Load a tool. Hit one pad. Lean on it. Turn four knobs. If one of these does nothing, the tool has lost.

**The hundredth hour.** My hands know where things are. No sound is much louder than the last one. Holding a loud chord for a minute does not hurt. My own twenty favourites are three turns away.

I ran the first minute on 27 engines with their start sounds: 216 knob places, a chord of four or one low note, each knob at bottom, middle and top [measured, section 9].

| What | Found |
|---|---|
| Knobs that do nothing audible | 18 of 216: Env amount and Decay in Bass, Snap in Lead, Harmonics and Release in FM, Bits and Sweep in Chip, Percussion, Key click and Vibrato in Organ, and eight more. The measure is weak for clicks and vibrato, so the ear must confirm the organ |
| Full press, loudness | From -9.8 to +13.5 LU, half of the engines below +2.2 LU |
| Same chord, start sounds of 21 chord engines | From -14.1 to -24.9 LUFS. The next tool can be 10.8 LU louder than the last |

**What follows, for all instruments:**

| # | Proposal | Work | Test without Live |
|---|---|---|---|
| 1.1 | Choose start sounds in which all eight knobs speak. An organ with percussion on, a bass with an open envelope | S | K, by script in every build |
| 1.2 | Set start sounds to one loudness: held -18 LUFS, struck -21 LUFS, both ±2 | S | Loudness script, one table |
| 1.3 | Press adds at least 4 LU or half an octave everywhere | M | G |

---

## 2. The tools

### 2.1 The rules

1. **Own tool** when fewer than 6 of the first 8 knobs would keep their meaning, or when the finger does another job. For tools you only mix with, 5 of 8 is enough, because there I look at the window anyway.
2. **On a Push the sound is what I load, not the mode.** Nobody opens "Texture Synth" and then looks for rain. So modes stay only where I want to compare two kinds while music plays: Reverb, Drive, Compressor.
3. **Places.** Instruments: 1 to 4 colour, 5 to 7 time and movement, 8 the way out (Space, Room, Level, Width). Effects: 1 the main thing, 8 Mix, in 19 of 26 tools [counted].
4. **Pages.** 1 = the eight. 9 = Sound (with modes: 9 = Mode, 10 = Sound). Then the tool's own. Then **Touch** (Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers [read, report 34]). Last **Play** (section 4). Touch and Play are never cut in two. One exception: page 2 of Organ is eight drawbars, so its Sound knob waits on page 3.

Fifty-two engine pages below were checked by script against the controls those engines really have; none is missing [measured]. The second modes keep 7 or 8 knobs, except Clipper, Leveler and Tremolo with 5 (my own count). The pages of Guitar FX, Ducker, Gate, Reverb, Stutter, Utility and Meter are taken over from `tools.json`. Layer Synth, FM Bass & Drums and Sampler have no engine to check yet. The controls fit: with Touch, Play, Sound and Mode the fullest of today's engines, Vector Synth, needs 55 of 64 places; the points of a drawn path stay in the window. Only Step Synth does not fit [counted].

What the new order does **not** do: page 1 holds 49 % of the settings that presets change, 48 % before [measured]. The gain is in the hands, not in this number.

### 2.2 Instruments

Press / Slide / Side: the start value. Side shows the tool's own choice; it starts as pitch unless marked.

| Tool | What it is for | Inside | First eight knobs | Press / Slide / Side | Against tools.json | Work | Tests |
|---|---|---|---|---|---|---|---|
| **Synth** | Chords, pads, stabs, supersaws | Analogue (vesper), Phase (bend). 2 modes | Cutoff · Resonance · Filter env · Drive **\|** Attack · Release · Detune · Width | Brightness / Resonance / Detune | Bass and Lead leave, Phase comes in from Digital Synth | S | N K G P |
| **Bass Synth** | Bass lines, acid, slides | nettle. Single | Cutoff · Resonance · Env amount · Wave **\|** Decay · Accent · Slide time · Drive | Open / Decay / Cutoff | New name, was a mode of Synth. Plays one line, or up to 8 notes when Play says Chords | M | N K G C |
| **Lead Synth** | One singing line, theremin | wand. Single | Voice · Vowel · Tone · Air **\|** Glide · Snap · Vibrato · Room | Volume / Vowel / Vibrato | New name, was a mode of Synth. Glide and Air replace Hand and Lift, which do nothing or little while a key is held | S | N K G |
| **Wavetable Synth** | Modern leads, growls, wide pads | loom. Single | Table · Position · Warp · Cutoff **\|** Filter env · Release · Motion · Space | Position / Warp / Detune | Out of Digital Synth. Table comes to page 1 | S | N K G C |
| **FM Synth** | Keys, bells, mallets, plucks, pads, in chords | sextet. Single | Voice · Brightness · Harmonics · Dynamics **\|** Fade · Length · Release · Chorus | Brightness / Harmonics / Detune | Out of Digital Synth, section 2.4 | M | N K G C L |
| **FM Bass & Drums** | Growl and wobble bass, kicks, snares, hats, metal, zaps | New engine with 4 operators. Single | Ratio · Bite · Feedback · Body **\|** Fade · Sweep · Length · Drive | Growl / Vowel (bass) or Ratio (drum) / Wobble depth | New, section 2.4 | L | K G C L |
| **Vector Synth** | One finger moves the sound over a map | Corners (compass), Terrain (orbit). 2 modes | Map · West to east · South to north · Brightness **\|** Path size · Path time · Release · Space | Path size / South to north / **West to east is the start value** | Out of Digital Synth and Texture Synth. The only tool whose Side is not pitch at the start; pitch stays on the strip | M | N K G C P |
| **Additive Synth** | Glass, organ-like and vocal tones | partials. Single | Tilt · Odd and even · Blur · Formant **\|** Fade · Attack · Release · Width | Brightness / Formant / Stretch | Out of Digital Synth. Attack and Width come to page 1 | S | N K G C |
| **Chip Synth** | 8-bit leads, arps, game sounds | pixel. Single | Voice · Shape · Bits · Arp **\|** Sweep · Decay · Vibrato · Echo | Vibrato / Shape / Crush | Out of Digital Synth | S | N K G C |
| **Granular Synth** | Clouds and moving pads | mist. Single | Source · Position · Grain size · Tone **\|** Density · Sparkle · Release · Space | Bloom / Position / Pan | Out of Texture Synth | S | N K G C |
| **Drone Synth** | Long living tones, feedback, growl | Drone (hollow), Chaos (thicket). 2 modes | Voicing · Wildness · Feedback · Tone **\|** Drift · Spread · Release · Space | Push or Edge / Tone / Pan | Out of Texture Synth | M | N K G C P |
| **Wind & Rain** | Weather that plays notes | weather. Single | Wind · Rain · Focus · Colour **\|** Drops · Ring · Gusts · Space | Storm / Colour / Pan | Out of Texture Synth | S | N K G C |
| **Layer Synth** | Film and orchestral colours, four sounds under one finger | **New.** 16 light sources in 4 layers | Dynamics · Blend · Brightness · Weight **\|** Attack · Release · Motion · Space | Dynamics / Blend / Vibrato near the start, bend further out | New, section 3 | L | K G C L |
| **Sampler** | Own sounds, slices, later the packs | New, as planned: Keys, Slices | Start · Length · Pitch · Stretch **\|** Cutoff · Character · Release · Space | Swell from soft to hard / Start / Pan | No change. Must record and slice from Push, without a mouse | L | K G C |
| **Electric Piano** | Keys with a hammer, a tine, a small amp | tine; Clavichord later. Single | Type · Hardness · Pickup · Tone **\|** Decay · Bell · Drive · Tremolo | Growl / Bell / Tremolo depth | No change | S | N K G C |
| **Organ** | Drawbars and a rotor | drawbar. Single | Rotor · Percussion · Key click · Drive **\|** Vibrato · Mic distance · Release · Level | Open bars / Rotor / none | Page 1: Release instead of 16 foot. Page 2: eight drawbars side by side | S | N K G C |
| **String Machine** | Ensemble chords of the seventies | hearth. Single | Cello 16' · Strings 8' · Violin 4' · Tone **\|** Attack · Release · Ensemble · Space | Brightness / Octave / Vibrato | Space instead of Age on page 1: 27 of 27 presets set Space, 11 set Age | S | N K G C |
| **Strings** | Bowed solo and section | rosin. Single | Players · Bow force · Position · Bite **\|** Vibrato · Attack · Release · Room | Lean / Position / Vibrato | Plucked leaves. Players and Attack come to page 1 | M | N K G C L |
| **Plucked Strings** | Harp, guitar, sitar, koto, mandolin | zither. Single | Pick · Pluck place · Tone · Buzz **\|** Decay · Sympathy · Box · Room | **Shimmer** / Pluck place / Bend | Out of Strings. Press no longer bends at the start, section 4.1 | S | N K G C |
| **Winds & Brass** | Reeds, flutes, horns, sections | reed. Single | Instrument · Breath · Lip · Bell **\|** Growl · Vibrato · Air · Room | Blow / Lip / Growl | No change | M | N K G C L |
| **Voice Synth** | Choir and solo voice | vowel. Single | Tongue · Mouth · Throat · Tension **\|** Breath · Vibrato · Singers · Room | Sing out / Tongue / Vibrato | No change; the Rack Choir stays | M | N K G C L |
| **Bells & Mallets** | Struck and rubbed things with a pitch | Struck (anvil), Bowls (bowl). 2 modes | Material · Hardness · Brightness · Character **\|** Hit · Rub · Ring · Space | Bow or rub / Strike place / Bend | Order only | S | N K G C P |
| **Drum Kit** | A kit, or one sound per pad | rudiment. Single | Tune · Material · Snap · Tone **\|** Length · Drive · Room · Level | **Longer** / Place / Pitch | New control Pad: All, Kick, Rim, Snare, Clap, Tom, Closed, Open, Cymbal. Section 2.5 | M | N K G D |
| **Kick** | One good kick | thud. Single | Tune · Punch · Click · Tone **\|** Decay · Drive · Sweep · Level | **Longer** / Click / Pitch | Press start value changes from Roll | S | N K G D |
| **Hand Drums** | Congas, frame drums, tabla-like | palm. Single | Tune · Overtones · Slap · Hand **\|** Ring · Body · Room · Level | Palm / Place / Bend | No change | S | N K G D |
| **Step Synth** | One sound with its own pattern | satchel. Single | Engine · Tone · Shape · Motion **\|** Tail · Swing · Space · Level | Stutter / Tone / Half speed | New name for Groovebox, section 2.6 | S | N K G |

### 2.3 Effects

"Pad" says what a finger does through the new device Effect Pads (section 5.4).

| Tool | What it is for | Inside | First eight knobs | Pad: press / slide | Against tools.json | Work | Tests |
|---|---|---|---|---|---|---|---|
| **Drive** | Warm to broken | Saturation (ember), Clipper (shear). 2 modes | Drive · Character · Tone · Bias **\|** Dynamics · Focus · Output · Mix | Drive / Tone | Tape and Lo-fi leave | S | N K P |
| **Tape & Lo-fi** | Old machines | Tape (reel), Lo-fi (keepsake). 2 modes | Drive · Quality · Tone · Age **\|** Wobble · Noise · Output · Mix | Wobble / Tone | Own tool, was two modes of Drive | S | N K P |
| **Guitar FX** | Pedal, amp, echo, room | Chain (backline and parts) | Amp · Gain · Pedal drive · Bass **\|** Middle · Treble · Delay · Reverb | Gain / Tone | No change | M | K |
| **EQ** | Bands and resonances | Chain (contour, balm) | Low freq · Low gain · Low mid freq · Low mid gain **\|** High mid freq · High mid gain · High freq · High gain | none | No change | S | N K |
| **Filter** | Sweeps, wah | sluice. Single | Cutoff · Resonance · Morph · Drive **\|** Envelope · LFO rate · LFO depth · Mix | Cutoff / Resonance | No change. First tool to get Effect Pads | S | N K |
| **Compressor** | Level and punch | Single (squeeze), Leveler (ride). 2 modes | Threshold · Amount · Attack · Release **\|** Character · Range · Output · Mix | none | Multiband leaves | S | N K P |
| **Multiband Compressor** | Dense and bright with one knob | press. Single | Depth · Push up · Push down · Time **\|** High tame · Noise guard · Output · Mix | Depth | Own tool. In Compressor only 4 of 8 knobs kept their meaning | S | N K |
| **Ducker** | Room for the kick or the voice | Volume (pump), Spectral (berth). 2 modes | Amount · Attack · Hold · Release **\|** Shape · Threshold · Trigger · Output | none | No change | S | N K P |
| **Gate** | Silence between hits, noise away | Volume (latch), Spectral (sieve). 2 modes | Threshold · Range · Ratio · Attack **\|** Hold · Release · Smooth · Low limit | none | No change | S | N K P |
| **De-Esser** | Sharp s sounds | hush. Single | Amount · Threshold · Frequency · Width **\|** Release · Turns down · Listen · Mix | none | No change | S | N K |
| **Limiter** | Ceiling | ceiling. Single | Drive · Ceiling · Release · Smooth **\|** Clipping · Link · Target · Match level | none | No change | S | N K |
| **Transient Shaper** | Attack and tail | snap. Single | Attack · Sustain · Hit length · Hit tone **\|** Band split · Clip · Output · Mix | none | No change | S | N K |
| **Reverb** | Space | Smooth (clearing), Rooms (places), Shimmer (lantern). 3 modes | Decay · Size · Type · Character **\|** Tone · Low cut · Duck · Mix | Mix / Tone, hold = freeze | Freeze leaves. The quick freeze inside Smooth stays | M | N K P |
| **Freeze** | Hold this moment for ever | stillness. Single | Freeze · Blur · Smear · Drift **\|** Low · High · Spread · Mix | Freeze on and off / High | Own tool. 4,096 samples of delay in one mode would make every Reverb change jump | S | N K |
| **Delay** | Echo | orchard; Tape heads later. Single | Time · Feedback · Character · Tone **\|** Diffuse · Wobble · Duck · Mix | Feedback / Tone, hold = loop | No change | S | N K |
| **Chorus & Phaser** | Width and swirl | Chorus (sway), Phaser (spiral), Doubler (twin). 3 modes | Type · Rate · Depth · Delay **\|** Feedback · Tone · Width · Mix | Depth / Rate | Out of Modulation; Doubler comes from Pitch | M | N K P |
| **Rotary Speaker** | Horn and drum | whirl. Single | Speed · Drive · Tone · Balance **\|** Distance · Spread · Ramp · Mix | Speed | Out of Modulation | S | N K |
| **Volume Shaper** | Gates, pumps, tremolo, pan | Draw (tracer), Tremolo (tide). 2 modes | Shape · Length · Depth · Filter **\|** Pan · Drive · Smooth · Mix | Depth / Length | Out of Modulation | M | N K P |
| **Stutter** | Repeats, half time, tape stop | Repeats (scatter), Half-time (slowtime). 2 modes | Division · Pitch · Chance · Length **\|** Fade · Low bypass · Tone · Mix | Division, harder = shorter / Pitch, hold = latch | No change | S | N K P |
| **Harmonizer** | Three more voices in key | chorale. Single | Voice 1 · Voice 2 · Voice 3 · Key **\|** Formant · Humanise · Spread · Mix | Mix / Formant | New name, was a mode of Pitch. Three voice knobs and Key on page 1 | S | N K |
| **Frequency Shifter** | Metal, ring, endless slides | skew. Single | Shift · Direction · Feedback · Delay **\|** Motion · Tone · Width · Mix | Shift / Feedback | New name, was a mode of Pitch | S | N K |
| **Vocoder** | Talk through a synth | graft. Single | Carrier · Chord · Bands · Formant **\|** Attack · Release · Noise · Mix | Level of the note / Noise, hold = chord | Carrier and Chord first | S | N K |
| **Resonator** | Strings that ring along | sympathy. Single | Root · Scale · Voices · Brightness **\|** Decay · Spread · Exciter · Mix | Level of the string / Brightness | Order only | S | N K |
| **Granular FX** | Input into clouds | cloudbank. Single | Position · Size · Density · Pitch **\|** Texture · Spread · Freeze · Mix | Density / Position, hold = freeze | No change | S | N K |
| **Utility** | Level, width, low end | Chain (footing, breadth, keel) | Gain · Width · Balance · Mono below **\|** Tighten · Sub · Harmonics · Listen | none | No change | S | N K |
| **Meter** | Loudness and comparison | Loudness (plumb), Reference (yardstick). 2 modes | Listen · Compare with · Averaging · Spectrum **\|** Time span · Band · Capture · Trim | none | No change | S | N P |

### 2.4 FM: two tools

The owner's condition was other knobs, other purpose, other presets. Report 30 wanted one tool with Play and Build. Report 33 wanted two. **Two, by hand and not by engine:** one is held in chords, the other is hit or slid.

| | FM Synth | FM Bass & Drums |
|---|---|---|
| In my hands | Both hands, chords, pedal | One finger or one pad |
| Notes | 24, goal 32 | 6 as a bass and stab tool, 1 per pad |
| Engine | Six operators, exists | Four operators with feedback, clean sine below, filter, vowel, drive. New |
| Shared knobs on page 1 | Fade, Length; depth is called Brightness here and Bite there | the same three |
| Presets | 48: keys 10, bells and mallets 8, pads 8, plucks 6, choirs and strings 4, brass and winds 4, bass 4, leads 4 | 48 and 4 Drum Racks |
| Load | 32 notes at most 10 % after report 36 | Below 1 % per pad [estimate] |

- **Stop rule.** Engine and 12 sounds first. If people cannot tell its basses from FM Synth with Drive behind it, the tool dies and its sounds become Racks.
- **No Build page** with a matrix. It would be a third tool for people who like diagrams. Ratios and operators are on pages 3 and 4 of FM Synth.
- Work: FM Synth M, FM Bass & Drums L. Test: K, G, C, then L with 12 pairs.

### 2.5 Finger drumming: one pad, one copy

When I hit a pad in a Drum Rack, the Push shows the knobs of that pad [memory]. Today's Drum Kit is one plugin with 48 controls: I hit the snare and still see the knobs of the whole kit.

- **Drum Kit gets a control "Pad"**: All, Kick, Rim, Snare, Clap, Tom, Closed, Open, Cymbal. With "Snare", the eight knobs act on the snare only. The Drum Rack holds one copy per sound, set to its sound.
- Silent copies must cost nothing: rest after the tail (report 36, step 2).
- **Same places in all drum tools:** 1 pitch, 2 material, 3 attack, 4 tone, 5 length, 8 level. FM Bass & Drums has Ratio on 1, because as a bass the keys give the pitch.
- **Press = Longer, not Roll.** After a hard hit the finger is still pressing. With Roll the pad then plays extra hits: a held press adds 12.9 LU in the kit and 7.8 LU in the kick [measured]. With Longer, the hat opens and the snare rings: more, and never wrong. Roll stays as a choice, starts only above 35 % and after 120 ms, and gets its own Rack. The Push has its own Repeat button for steady rolls.
- Work: M (Pad), S (Longer needs a decay that can change after the hit). Test: K for each Pad value, D, G, load of 16 copies.

### 2.6 Step Synth

- Rename, page order, Touch as today. No Mode, no Sound knob, no Play page: all 64 places are full [read].
- **It does not take over the engines of Multi.** With a Push I have a better step sequencer for every tool already. Its reason to exist is a pattern that travels inside one plugin, in any program.
- Press starts as Stutter, which makes the sound 9.8 LU quieter [measured]. Its level must be kept.
- First job: rest when silent. It costs 1.3 % of a core for nothing [read, report 36].
- Work: S. Test: N, silence test.

### 2.7 Which hidden modes come out

| Comes out | Becomes |
|---|---|
| Synth: Bass, Lead | Bass Synth, Lead Synth |
| Digital Synth: all seven, the name goes | Wavetable Synth, FM Synth, Additive Synth, Chip Synth; Phase into Synth; Vector into Vector Synth; Multi see below |
| Texture Synth: all six, the name goes | Granular Synth, Wind & Rain; Drone and Chaos into Drone Synth; Terrain into Vector Synth; Moving string see below |
| Strings: Plucked | Plucked Strings |
| Drive: Tape, Lo-fi | Tape & Lo-fi |
| Compressor: Multiband | Multiband Compressor |
| Reverb: Freeze | Freeze |
| Modulation: all five, the name goes | Chorus & Phaser, Rotary Speaker, Volume Shaper (Draw, Tremolo) |
| Pitch: all three, the name goes | Harmonizer, Frequency Shifter; Doubler into Chorus & Phaser |

**No tool of their own:** *Multi* and *Moving string*. Nobody searches for them. Their engines become sources in Layer Synth ("Clock" and "Slow string"). Their 60 presets are kept in the repository; the best 20 come back as layered sounds after a listening round.

**Is that not against "fewer, bigger tools"?** The recorded decision was about 35 [read, DECISIONS]. The owner then asked to think more openly. Count what a player reads: today 35 tools and 75 Racks, because hidden modes needed Racks to be found, 110 names. Here 52 tools and 29 Racks, 81 names [counted]. The list gets shorter although the tools get more.

Work: S to M. A tool with one engine needs no mode table and no mode test, so 17 of today's 47 modes save that work; each new tool needs a window and a guide page instead. Tests: N, K, P, and 12 search tasks with five people.

**If 52 is still too many: hold back, do not merge.** A tool can be added after a release. A mode can never be taken out again without breaking songs [read, REBUILD]. First to wait: Additive Synth, Chip Synth, Vector Synth, Lead Synth, Frequency Shifter, Rotary Speaker, Freeze, FM Bass & Drums. That leaves 44.

Racks that stay (29): 17 for second and third modes (Phase, Terrain, Chaos, Singing Bowls, Sample Slicer, Clipper, Lo-fi, Vocal Leveler, Spectral Ducker, Spectral Gate, Room Reverb, Shimmer Reverb, Phaser, Doubler, Tremolo, Half Time, Reference) and 12 for words people type (Mallets, Choir, Guitar Amp, Stereo Width, Acid Bass, Flanger, Auto Pan, Tape Stop, Dub Delay, Auto Wah, Sidechain Ducker, Noise Gate).

### 2.8 Push without the computer

Only the Max devices play there. The new split makes this easier: **one Lite device per tool, no merging.** Four planned merges fall away.

| Lite device | From | | Lite device | From |
|---|---|---|---|---|
| **Synth Lite** | **new: chords, 12 to 16 notes, all gestures** | | Delay Lite | ebb |
| Bass Synth Lite | nettle_m | | Frequency Shifter Lite | skew_m |
| Phase Synth Lite | bend_m | | Reverb Lite | clearing_m |
| Drone Synth Lite | hollow_m | | Ducker Lite | pump_m |
| Wind & Rain Lite | weather_m | | Drive Lite | ember_m |
| Bells & Mallets Lite | anvil_m | | Lo-fi Lite | keepsake_m |
| String Machine Lite | hearth_m | | Granular FX Lite | cloud_m |
| Electric Piano Lite | tine_m | | Phaser Lite | spiral_m |
| Drum Kit Lite | rudiment_m | | Volume Shaper Lite | steps_m |
| Kick Lite | thud_m | | Resonator Lite | sympathy_m |
| | | | Transient Shaper Lite | snap_m |

- 21 devices instead of 16. Phase, Lo-fi and Phaser Lite carry the name of the half that exists. Same first eight names and places as the large tool.
- Build order for one player on a sofa: Synth Lite, then gestures for the six instruments that ignore them, then chorus.
- Work: Synth Lite M, gestures M, renames S. Test: the simulator we have; gen~ code against reference renders; nothing proves the real load on a Push.

---

## 3. Layer Synth, the large film instrument

### 3.1 What it is

One key plays up to four complete sounds. Each has a fixed job, so I always know where to look:

| Layer | Job | Lives | Rule |
|---|---|---|---|
| **Ground** | Weight | below 150 Hz | Mono, dry, one source of sub per note, lowest note only on request |
| **Body** | The instrument you name | 150 Hz to 2 kHz | The one layer that may run a live model |
| **Air** | Shine, breath, voices | above 1 kHz | Enters later |
| **Motion** | Pulse, grain, weather | anywhere | Moves in time with the song |

"Orchestra" is a group of sounds, not a second tool. Name: **Layer Synth**. Search words: film, cinematic, orchestra, orchestral, hybrid, score, pad, trailer, epic.

### 3.2 Eight pages of eight

| Page | Controls |
|---|---|
| 1 | **Dynamics, Blend, Brightness, Weight, Attack, Release, Motion, Space** |
| 2 | Sound, Body, Air, Hit, Box, Dirt, Echo, Level |
| 3 Ground | Source, Octave, Brightness, Attack, Enters at, Lowest only, two free |
| 4 Body | Source, Octave, Brightness, Attack, Enters at, Movement, Place, Trim |
| 5 Air | the same eight |
| 6 Motion | the same eight |
| 7 Touch | Press to, Press, Slide to, Slide, Side to, Side, Curve, Fingers |
| 8 Play | Play, Glide, Quality, Chord, Spread, Voicing, Strum, Press adds |

62 used, 2 free. Everything else (reverb kind, echo time, duck, voice count) is in the window only.

- **Dynamics:** quiet to loud, the same thing the finger does. Also controller 1.
- **Blend:** every preset holds two states, A and B. Blend walks between them. This replaces "Morph": the word is plainer.
- **Weight** and **Motion** are the levels of the Ground and Motion layers. With Body and Air on page 2, all four layers are two pages apart at most.
- **Hit:** a short start sound. First from our engines, later the first 0.2 to 0.4 s of a real recording.
- **Box:** 6 to 12 resonances per note that print a cello box, a horn, a tube or a bell on any source.
- **Movement** is a list: Still, Breathing, 1/4, 1/8, 1/8 dotted, 1/16, 3 against 4, Rise once.

### 3.3 One finger from quiet to loud

Three things add up, and each has a clear job:

1. **Strike** sets the starting point: a soft hit at 20 % of Dynamics, a hard one at 55 %. So the sound is complete without any pressure, on Push 1, Push 2 and plain keys.
2. **Press** goes on from there to 100 %, for this note alone.
3. **The knob** and controller 1 lift all notes.

Four things happen on the way, for each note:

| Way | What comes in |
|---|---|
| 0 % | Body, dark, softly bowed. Ground very low |
| 25 % | Air enters, 45 points until it is fully there |
| 50 % | Motion enters |
| 75 % | Box and Dirt open, Weight reaches its full level |
| all the way | One level curve of 15 dB and one tone curve from 1.2 to 16 kHz for all layers |

Entering has 5 points of play, so a trembling finger does not switch a layer on and off.

**Tried on our own engines** [measured]: Ground and Body from the start, Air from 25 %, Motion from 50 %, no Box, Dirt or room. Press from 0 to full in 8.5 s. The table compares the first second with the last.

| Stack | Notes | Engines alone | With layers, tone and a 9 dB curve | With 15 dB | Brightness | Peak |
|---|---:|---:|---:|---:|---:|---:|
| Low sub, bowed, voices, weather | 4 | 3.2 LU | 12.7 | **17.4** | +1.6 oct | -10.7 dBFS |
| | 10 | 4.5 | 14.5 | **19.2** | +0.6 | -9.9 |
| Low sub, brass, partials, phase | 4 | -0.9 | 8.2 | **12.9** | +2.3 | -12.1 |
| | 10 | 1.7 | 12.9 | **17.6** | +0.7 | -11.4 |

So pressure on the engines alone is far too weak, and entering layers alone are not enough. The common level curve carries most of it. Goal: 15 to 20 LU. Three of four stacks reach it.

**Two curves for tired hands** (shared by all instruments, menu Curve):
- **Slow:** up in 120 ms, down in 400 ms. A section does not collapse because one finger relaxes.
- **Stay:** the level climbs with the press and stays there when the finger gets lighter. It falls when the finger lifts. A loud chord can be held for a minute without pushing.

### 3.4 Sources

Sixteen in the first version. All are engines we have.

| Layer | Sources |
|---|---|
| Ground | Sub (vesper), Low strings (rosin), Low brass (reed) |
| Body | Strings (rosin), Brass (reed), String machine (hearth), Analogue (vesper), Felt keys (tine) |
| Air | Choir (vowel), High strings (rosin), Rubbed glass (bowl), Flutes (reed) |
| Motion | Wind (weather), Grains (mist), Slow string (tether), Clock (mosaic) |

Any layer can use any source. The list shows the layer's own ones first. Later: organ, partials, drone, terrain, FM, and recordings from packs.

### 3.5 How it stays light

Four live models at once are too much. Mean load of one core, press moving slowly, this shared machine [measured]:

| Stack | 4 notes | 10 notes | Dearest layers at 10 notes |
|---|---:|---:|---|
| Bowed, voices, weather, sub | 10.2 % | 18.1 % | voices 8.4, bowed 5.8 |
| Brass, partials, phase, sub | 8.2 % | 16.0 % | brass 7.4, partials 4.5 |

These are too kind: four of the engines (bowed, voices, weather, brass) stop at 8 notes today, and the fingers moved only five times a second.

**Therefore:**
- **One live layer, three loop layers.** When a preset loads, the heavy engines play their notes once into memory: 16 pitches, soft and loud, 3 s with a loop. A loop voice costs about as much as a String Machine or Organ voice, 0.07 to 0.13 % [estimate from report 36].
- Size: 16 x 2 x 3 s, stereo, 16 bit = 18.4 MB for a source [calculated]. Shared by all copies of the tool. At most three = 55 MB.
- Time: about 160 s of sound per source at roughly 1 % of a core per note = 1 to 2 s of one core [estimate from the table]. Five coarse pitches first, so that the preset plays after 0.3 s and gets better while I play.
- **Quality:** Light = loops only. Automatic = Body live up to 10 notes, then fewer players, then loops. Best = two live layers.
- Goals: 10 notes in Automatic at most 15 % mean and 25 % worst block. Report 30 hoped for 12 %; one live layer with ten notes alone takes 6 to 8 %. 32 notes in Light at most 20 %. This tool needs its own line in the load table; the usual 10 % is for one sound, not four.
- **Loudness guard** at the end. Ten full presses must stay below 0 dBFS.
- **Delay:** one fixed value, at most 82 samples (1.7 ms), which Dirt needs. Echo and Space add none.

### 3.6 About 150 sounds in ten groups

**First version: the first six of each group, 60 sounds.** The rest follows with later sources. (pack) = needs recordings. The words after the name say what is in it.

**1. Whole orchestra** (use: Strings)

First version:
- **Slow sunrise:** low strings, strings, choir at 35 %, grains at 60 %
- **Everyone stands up:** low brass, strings, high strings at 30 %, wind at 70 %
- **Held breath:** still strings, flutes; brightens late
- **Lean in, light up:** strings and rubbed glass; Slide goes to choir
- **Wide valley:** low strings, string machine, brass far away at 40 %
- **The big chord:** all four at once, full weight only at the end

Later:
- **Procession:** low brass, deep choir, strings; starts in 900 ms
- **Small orchestra:** three players each, dry room
- **Old film:** strings, narrow, worn
- **Strings then brass:** Blend from one to the other
- **Winds in the morning:** clarinets, flutes
- **After the storm:** choir sinks into wind
- **Bow and bell:** strings with a tuned bell as Hit
- **Organ below:** organ 16 foot, strings
- **Timpani under strings (pack)**

**2. Low and wide** (use: Strings)

First version:
- **Low strings, leaning:** low strings, a little sub
- **Cellos and sub:** strings an octave down, pure sub
- **Deep bow:** one bow, long start, dry
- **Black water:** low strings, slow string
- **Low octaves:** two octaves in one hand
- **Slow weight:** swells over 4 bars

Later:
- **Rough edge:** beats at half the pitch when pressed
- **Short low strokes:** 250 ms, tight
- **Low tremolo:** fast bow, quiet
- **Ground only:** made to sit under others
- **Two basses, two walls:** left and right apart, sub in the middle
- **Bass and breath:** low string, air noise
- **Low fifths:** one finger, two notes
- **Growing floor:** 8 bars without a repeat
- **Short and plucked, low (pack)**

**3. High and quiet** (use: Strings)

First version:
- **High and still:** high strings without vibrato
- **Glass harmonics:** bow near the bridge, rubbed glass
- **Thin light:** high strings, no low end
- **Solo over pad:** one player, string machine far behind
- **Muted section:** dark, close
- **Swell and stop:** press to swell, lift to end at once

Later:
- **Near the bridge:** thin and nervous
- **Soft tremolo:** quiet shaking
- **High cluster:** neighbours close together, slow
- **Four players, close:** a small room
- **Warm middle:** the middle strings only
- **Silver octave:** an octave above comes with press
- **Sighing bows:** each note sinks a little
- **Strings to glass:** Blend
- **Plucked section (pack)**

**4. Choirs and breath** (use: Voices)

First version:
- **Soft oo, open ah:** press opens the mouth
- **Men below:** low choir, a little sub
- **High voices, far:** women, large room
- **Choir by finger:** silent layers until you press
- **Whisper choir:** air before tone
- **Choir into strings:** Blend

Later:
- **Humming:** mouth closed, warm
- **Chapel:** small choir, long room
- **Breath and bowl:** air, rubbed bowl
- **Vowels in time:** the mouth moves in quarters
- **One voice, four echoes:** solo, Echo
- **Cold choir:** tense, no vibrato
- **Choir on glass:** choir, glass
- **Throat drone:** one low voice, strong overtones
- **Sung starts:** needs our own recording

**5. Brass and power** (use: Winds & Brass)

First version:
- **Far horns:** soft brass, large room
- **Horns come closer:** press takes the room away
- **Low brass wall:** low brass, sub, brass
- **Soft brass pad:** slow, round
- **Big low call:** low brass, dirt, long room
- **Three steps up:** a new layer at 25, 50 and 75 %

Later:
- **Broken metal:** brass through Dirt and Box
- **Brass and sub:** short brass, pure sub
- **Stabs, tight:** 180 ms, dry
- **Machine brass:** saws and brass
- **Rough fifths:** open fifths that beat
- **Open fifths, bright:** for slow themes
- **Muted, close:** small and nasal
- **Brass from an amp:** middle only
- **Real brass starts (pack)**

**6. Small and close** (use: Keys and Plucks)

First version:
- **Felt keys and air:** felt keys, breath
- **Felt keys and strings:** strings enter at 30 %
- **Music box, slow:** high clock, long room
- **One bow, one room:** solo string
- **Glass bowls, close:** rubbed bowls, dry
- **Clarinet and felt:** two small sounds

Later:
- **Harp and halo:** plucks, shimmer
- **Soft mallets:** wood, sub
- **Plucks with breath:** air follows each pluck
- **Wooden bars and bass:** two hands
- **Toy keys, wide sky:** tiny start, large tail
- **Kitchen organ:** reeds, dry, close
- **Worn tape keys:** slow wobble
- **Night guitar:** plucked, amp room
- **Piano and strings (pack)**

**7. Pads and skies** (use: Pads)

First version:
- **Morning haze:** string machine, air
- **Slow colours:** analogue, each voice opens at its own time
- **Analogue and choir:** saws, choir at 25 %
- **Machine strings, wide:** ensemble, wide
- **Grain clouds:** analogue, grains
- **Two skies:** Blend from dark to bright

Later:
- **Moving glass:** glass, slow place
- **Warm floor, cold top:** sub, high strings
- **Detuned sky:** six pairs of saws
- **Breathing saws:** swell in half notes
- **Bell dust:** bells in grains
- **Slow tide:** 8 bars up and down
- **Under water:** dark, chorus
- **Wide and thin:** no low end, for full mixes
- **Noise garden:** weather with a chord

**8. Pulses and clocks** (use: Textures)

First version:
- **Quiet clock:** clock in eighths, sub
- **Sixteenths in strings:** strings gated
- **Low engine:** low strings in eighths
- **Pulse that opens:** press lets the filter go
- **Bass steps:** sub and clock, one line
- **Offbeat breath:** air between the beats

Later:
- **Two against three:** two layers, two speeds
- **Mallet clock:** wood in eighths
- **Grain sixteenths:** grains in time
- **Heartbeat:** two low hits a bar
- **Pluck and sub:** short start, long floor
- **Slow gate:** one opening in 4 bars
- **Machine room:** clock, metal box
- **Ticking glass:** high, dry
- **Short strings in time (pack)**

**9. Dark and tense** (use: Textures)

First version:
- **Under the floor:** sub, slow string
- **Slow cluster:** strings a half step apart
- **Metal, bowed:** rubbed metal, long room
- **Long shadow:** starts bright, darkens for 12 s
- **Cold wind, low string:** wind, one bow
- **Rust:** low brass, worn, narrow

Later:
- **Rough breath:** throat noise under pressure
- **Wrong choir:** each voice drifts away
- **Before the howl:** feedback just below singing
- **Insects:** tiny grains, high
- **Bending room:** the room changes size
- **No centre:** only the sides
- **Far alarm:** two notes, very wet
- **Sleeping chaos:** wakes with press
- **Gong and rumble (pack)**

**10. Hits, rises, falls** (use: Hits & Risers)

First version:
- **Low boom:** sub drop, room
- **Metal hit:** struck plate, Dirt
- **Hit and tail in key:** hit, then the chord rings
- **Sub drop:** one octave in 2 s
- **Backwards swell:** grows, then stops
- **Rise, 4 bars:** noise and strings, once

Later:
- **Rise, 8 bars, a gap:** stops just before the beat
- **Noise rise:** wind only
- **Endless climb:** seems to rise for ever
- **Fall, 2 bars:** slows and darkens
- **Pass by, left to right:** air and doppler
- **Choir rise:** from oo to ah in 4 bars
- **Cluster slide:** many voices, one place
- **Drum room boom:** low drum, long room
- **Timpani roll to hit (pack)**

Every sound exists for pads (press starts at 20 %) and plays complete without pressure. No composer, film or product is named. Report 30 warns of one more thing: the gathering chord of a cinema trailer is a registered sound. Nothing here copies it.

### 3.7 First version, later, pack

| Ready in the first version | Later, no download | Sound pack (CC0, click to download) |
|---|---|---|
| 4 layers, 16 sources, loops, one live layer | Rises that land on the beat within 1 ms, with the gap before it | Percussion 200 MB: timpani, cymbals, gongs, bass drum |
| Dynamics with entering layers, both slow curves | Rough: a beat at half the pitch, under pressure | Strings 165 MB: short, plucked, tremolo, starts |
| Blend, Box with 4 bodies, Hit from our engines | More sources: FM, organ, terrain, partials | Harp and tuned percussion 180 MB |
| Chord page, 16 notes in Automatic, 32 in Light | Steps with their own row for each layer | Woodwinds 115, brass 130, grand piano 185 MB |
| 60 sounds | up to 150, then 300 | Small sketch pack 60 MB first |

The strongest later step is report 32's idea: a real start of 0.2 to 0.4 s, then our own sound that follows the finger.

### 3.8 Order, work, test

| Step | What | Work | Test without Live |
|---|---|---|---|
| 1 | A Rack of four tools with these eight names as macros. Plays on the first day with Live | S | Rack file is valid; macro test by script; levels |
| 2 | Tool with 4 layers and the light engines only (sub, string machine, analogue, felt keys, clock) | M | K, G, C; mute test: each layer alone is at least 3 dB strong in its band |
| 3 | Loops at load time, then the heavy engines | L | Loop against live engine: level within 1 dB per third of an octave; load; time to first sound below 0.5 s |
| 4 | Dynamics, curves, guard | M | Range 15 to 20 LU for all 60 sounds, peak below 0 dBFS, no step above 2 LU when a layer enters |
| 5 | Box, Hit, Blend | M | Loudness on the way from A to B within 3 dB |
| 6 | 60 sounds | M | Loudness, brightness and length measured; L: five people sort them into "I would use this" |

**Stop rule.** If the Rack of step 1 does not make the player want more, stop after step 2.

---

## 4. Chords

### 4.1 Rules for every instrument

1. **A chord is the normal case.** Start values are chosen for chords. So Plucked Strings starts with Shimmer, not Bend: leaning on a chord must not put it out of tune.
2. **32 notes** where the engine allows it, never below 16. Values per tool: report 36, column "Goal". Only Lead Synth and Kick have one voice, and their window says so.
3. **Bass Synth:** one line at first, the lowest finger wins. "Chords" gives 8 voices for stabs. Work M.
4. The lowest, the highest, the newest and the pressed note are never taken away. A note that had to go comes back when there is room.
5. Level from pressure shrinks with the chord: 6 dB divided by the root of the number of notes. Colour does not shrink.
6. **Fingers:** each finger moves its own note; what all notes share follows the strongest finger.
7. Beyond 15 notes two notes share one channel. The guide says so. We do not promise "any number"; we promise that nobody hears a note leave.

### 4.2 The Play page

The same eight in every instrument except drums and Step Synth:

| Control | What it does |
|---|---|
| **Play** | Chords, One line, Legato |
| **Glide** | Time from note to note |
| **Quality** | Automatic, Best, Light |
| **Chord** | Off, Octaves, Fifths, Major, Minor, Sus, Seventh, Ninth, In key (3 notes), In key (4 notes), My chord |
| **Spread** | From one octave to four: closed, then every second note up, then wide |
| **Voicing** | As played, Low root, No root, Nearest (moves each voice as little as possible) |
| **Strum** | -250 to +250 ms, down to up. 0 is together. Slightly uneven by chance, up to 10 % |
| **Press adds** | 0 to 4 more notes: octave, fifth, ninth, high octave come in at 25, 50, 75 and 95 % |

- **My chord:** hold a chord, choose this entry, and one pad plays it everywhere.
- **Why inside the instrument?** The finger's press, slide and side go to all notes of its chord at once. One pad uses one channel, so ten pads with four notes each stay inside the 15 channels, and only the pool of 32 voices sets the limit. It works in every program, also without Max.
- **Why also the Max devices Chords and Strummer?** They write real notes into the clip, play other makers' instruments, and run on a Push alone. Both kinds use the same names and the same tables.
- **One key for the whole Set.** Key and scale are not set in 26 windows. One small shared value in our library; changing it in one tool changes it in all. Under Live our Max device can copy Live's own scale into it [memory: Live offers it to Max].
- Work: M once, in the shared part, then S per tool. Test: note lists in, note lists out; C with "Seventh", ten keys; Strum times within one sample block.

### 4.3 Movement for each finger: the ghost hand

Today movement is one set for all notes, so a chord wobbles as one block [read]. Giving every engine movement per note would be a change in 27 places.

**Trick:** let the movement move the *finger*, not the knob. Each new note gets its own slow wave, row or drift, with its own start point. It is added to the press, slide or side value of that note before the engine sees it. Nearly all engines already follow those three values per note. Drone and Step Synth share one sound among all notes, so there the strongest finger counts.

- New targets in Movement: "Press of each note", "Slide of each note", "Side of each note". New switch: "Same start" or "Each its own".
- What I get: a pad in which every voice opens at its own time. Slide colours on a Push 1 or 2, which cannot sense slide. Life in clips drawn with the mouse.
- Side is limited to 50 cents here.
- Work: S to M, in one shared file. Test: ten notes, one wave each: phases differ, other notes change by less than -60 dB; with depth 0 every sample is the same as before.

### 4.4 The shared repairs first

| # | What | Work | Test |
|---|---|---|---|
| 1 | Expression on the 32-sample grid: today a moving chord costs up to five times too much [read, report 36] | S | Load table, free and on the grid |
| 2 | One finger list and one voice pool instead of copies in 15 plugins | L | C, G, the steal tests of report 36 |
| 3 | Touch page of eight with one menu order; presets converted by name | M | N after conversion |
| 4 | Curves Soft, Normal, Firm, Slow, Stay | S | Step answer in ms |
| 5 | Racks with MPE switched on, and a line of help in the window when only pressure arrives | S | File check; Live must confirm |

---

## 5. Layered effects

### 5.1 Decision: both, Racks first

| | Rack | Tool "Multi FX" |
|---|---|---|
| For | I can open it, swap a part, learn from it. Costs no new code | One knob walks through all twelve while I play. Works in programs that have no Racks. Mix is clean |
| Against | Live only. Mix needs Live to line up the delays: unaligned, a drive beside its dry sound leaves holes of 44 dB [read, report 31] | One more window |
| When | First release | Second release, if three of the twelve are used in the first weeks |
| Work | S: settings and macro ranges exist | M: the chain and mode machinery is planned; needs macro tables and a dry path with the same delay |
| Test without Live | Macro test, 72 random positions, file check | Same samples as the separate tools; at 50 % Mix no hole deeper than 1 dB |

Modes work here as nowhere else: all twelve have the same eight names in the same places, so 8 of 8 knobs keep their meaning. **Knob 9 = Chain, knob 10 = Sound.** All chains are padded to one delay of about 5.5 ms, so changing the chain does not make the song jump.

The eight, from report 31, in the order of my two hands: **Push, Tone, Dirt, Weight | Length, Motion, Space, Mix.** Push is "more of what this chain is for". Push stands where Layer Synth has Dynamics, and Weight stands in the same place in both. Nothing has shipped, so the new order costs nothing.

### 5.2 The twelve

Settings, macro ranges and numbers come from report 31, where they were rendered [read]. Load is mean, one core.

| # | Chain | For | Inside, in order | Push does | Load |
|---:|---|---|---|---|---:|
| 1 | **Section** | One player becomes many | Saturation, Doubler, Chorus, Rooms, EQ, Level | More players | 8.6 % |
| 2 | **Halo** | A choir of light over chords | Saturation, Chorus, Smooth, Shimmer, Level | More octaves | 16.9 |
| 3 | **Held chord** | Freeze a chord, play on top | Freeze, Saturation, Chorus, Smooth, Level | More blur | 10.5 |
| 4 | **Grain cloud** | Plucks into a cloud | Granular FX, Saturation, Delay, Smooth, Level | Denser | 14.6 |
| 5 | **Big brass** | Low notes into a wall | Saturation, Doubler, Multiband, EQ, Tremolo, Rooms, Low end, Level | +7 LU, wider | 10.6 |
| 6 | **Big hit** | One hit fills the room | Transient, Saturation, Rooms, Low end, EQ, Clipper | +9 LU | 11.4 |
| 7 | **Rise** | Tension over bars | Filter, Frequency shift, Phaser, Smooth, EQ, Level | Up five octaves | 12.3 |
| 8 | **Fall** | The floor goes away | Half-time, Tape, Filter, Delay, Smooth, EQ, Level | Slower, darker | 15.4 |
| 9 | **Pulse** | A held chord gets rhythm | Shaper, Filter, Delay, Smooth, Ducker, Level | Deeper gate | 12.1 |
| 10 | **Metal** | Drums into struck iron | Resonator, Frequency shift, Saturation, Rooms, Level | More ringing | 14.0 |
| 11 | **Wall** | Reverb first, then dirt | Smooth, Saturation, Chorus, EQ, Rooms, Level | Louder, closer | 11.8 |
| 12 | **Old speaker** | A radio in a room | Lo-fi, Amp, EQ, Rooms, Level | Older | 14.6 |

Three changes to report 31's version:
- **Held chord** has 87 ms of delay. For playing live, take the freeze inside Smooth instead: 0 ms, less blur. The slow one stays as "Held chord, long".
- Where a chain needs only a room, use Rooms instead of Smooth: 1.5 instead of 4.5 % [read].
- Each chain gets one sentence: "Play this with ...".

### 5.3 Chains inside instruments

Only Layer Synth has Dirt, Echo and Space built in. The other 25 instruments do **not** get two general effect slots now. A Rack with an instrument and a chain does the same on a Push, and there each part keeps its own page. Report 30 wants the slots; I would come back to it when people use the suite outside Live.

### 5.4 Effect Pads: playing effects with fingers

Effects hear no notes today, so a finger cannot reach a filter [read]. A small Max device solves it without new plugin code:

- **Effect Pads** sits on its own MIDI track. 16 pads, each tied to one macro of a chosen Rack or one knob of a chosen tool.
- Press = how far. Release = back, in a time I choose. Double tap = stays. Slide = the second knob.
- It grows out of Pad Pressure, which already maps pressure to controls [read]. It also runs on a Push without the computer.
- Work: S to M. Test: the simulator: notes and pressure in, control values out; no value left hanging after release.
- Later, "notes into effects" in Filter, Stutter, Vocoder, Resonator and Multi FX (M).

---

## 6. Finding sounds

### 6.1 On the Push

1. **Folders by use, not by tool.** `Openata/Sounds/` with 13 folders: Bass, Keys, Pads, Leads, Plucks, Bells & Mallets, Strings, Winds & Brass, Voices, Drums, Percussion, Textures, Hits & Risers. `Openata/Effects/` with 8: Big sounds, Space, Echo, Dirt, Movement, Pitch, Dynamics, Clean & measure. Two levels, no more.
2. **Names start with the word that matters**, at most 22 letters. "Low strings, leaning", not "Leaning into low strings". How many letters a Push shows must be read off the device.
3. **The Sound knob** (knob 9). It lists the sounds of the tool, starred ones first. The held chord goes on; the old sound fades in 100 ms while the new one starts. The name is the value text, so the Push shows it. It acts only when the value changes, so an old song never loads a preset over my own settings.
4. **Start here:** 16 tools and 24 sounds, two for each of the first twelve uses.

### 6.2 In the window

The first screen of every instrument is one page with three parts:

```
 [ Uses ]        [ Sounds of this use, as a map or a list ]      [ star  back  forward ]
 Bass            dark ........................ bright            the last 20 sounds
 Keys            short                                           similar | opposite
 Pads  <         ...   o  Slow colours   o  Two skies            surprise (locks: notes, space)
 ...             long
 ------------------------------------------------------------------------------------
 the eight knobs, large, with words          a dot for every finger: where, how hard
```

One click opens "Everything". It is remembered per tool. A search field takes plain words.

### 6.3 Tags, words, favourites

- **One use and one to three adjectives** per sound, from the 67 fixed tags. Today 747 tags, 263 of them used once [read].
- **Four values are measured, not typed:** dark to bright, still to moving, short to long, soft to hard. Our render tool can do that for all sounds in one run. They place the sounds on the map, and they give "similar" and "opposite".
- **200 search words** with synonyms ("reese", "supersaw", "epic", "horn"). Every word leads to a sound or to an honest "we do not have this; try ...".
- **A star writes a file.** Starring a sound puts a preset file into `Openata/Favourites/`. So my favourites appear on the Push, sorted by use, and they survive a new version. Work S to M.
- **Never two sounds with one name.** Script.

| # | Proposal | Work | Test without Live |
|---|---|---|---|
| 6.1 | Folders and names | S | Script: length, first word, no doubles. 202 words: today 67 found; 99 with sound Racks [read, for report 33's list] |
| 6.2 | Sound knob | M | Test host: value changes, text is the name, state unchanged after loading a song, click below -45 dB |
| 6.3 | First screen | M | Picture tests; five people, 60 s for each of six sounds |
| 6.4 | Measured values, similar, opposite | S to M | People judge 30 pairs |
| 6.5 | Star to file | S to M | File appears, opens again with the same samples |

---

## 7. What I would not build

| Not this | Because |
|---|---|
| A separate "Orchestra" | Layer Synth, Strings, Winds & Brass, Voice Synth and the packs cover it. Never say "realistic" |
| An effects container with free wiring | Live has it. Twelve good chains beat it |
| An FM matrix, a patch-cord synth, a script language | No fingers in it |
| *Burnish*, two layers under each finger, now | Its best idea, lean in with the finger, goes into Synth and Layer Synth. First candidate after the release |
| *Stoke*, *Pleat*, *Handover* | One more bass, one more digital voice, one more step row. Growl Bass, FM Bass & Drums and Movement get close |
| New engines in Step Synth | It is full |
| Roll as the start value of drums | Section 2.5 |
| A piano without recordings | Felt keys first, the grand piano as a pack |
| 64 pads as a preset map | Needs its own Max device, and nobody knows whether it helps. The Sound knob costs less |
| Taking over the melodic pads by script | Not possible [read] |
| Two effect slots in all instruments | Section 5.3 |
| A Quality knob with ten choices | Three words are enough |
| More than 8 entries in a gesture menu | Nobody scrolls that far with a chord in the hand |

---

## 8. Order

| # | Step | Work | Why here |
|---:|---|---|---|
| 1 | Shared repairs 4.4, rest when silent | L | Everything else stands on it |
| 2 | Tool list, page 1, Touch and Play pages, start sounds, loudness | M | Names and places can never change after a release |
| 3 | Rack trial of Layer Synth and the twelve chains | S | The first evening with Live should be fun |
| 4 | Chord page and ghost hand | M | In every instrument at once |
| 5 | Sound knob, folders, star | M | The hundredth hour |
| 6 | Synth Lite, Effect Pads, Drum Kit "Pad" | M | Push alone, drums, effects |
| 7 | Layer Synth steps 2 to 6 | L | After the trial |
| 8 | FM Bass & Drums: 12 sounds, then decide | L | Can fail without harm |
| 9 | Multi FX, sketch pack, packs | M, L | Second release |

---

## 9. How the numbers were made

Scripts and results: `design2/p1/`. Library build of 28 December, 48 kHz, blocks of 256, one process, other teams on the same machine.

- `pages.py`: the 52 first pages against `params.json`, number of controls, share of preset settings on page 1 (touch and level left out).
- `knobs2.py`: 27 engines, start sound. A D minor chord (keys 50, 57, 62, 65) for 1.6 s, one low or middle note for bass, lead, kick and Step Synth, four hits for the kit, three for hand drums. Each knob at 0, 0.5 and 1. Change = mean difference of the spectrum in sixths of an octave, only in loud moments, minus the difference between two equal runs. Wobble faster than 85 ms and very short clicks are hardly seen.
- `stack2.py`: four engines rendered alone, mixed with the curves of 3.3. The mix is arithmetic in Python, not a plugin. Each layer was first set to the same loudness at full press.

## 10. Assumptions and doubts

**Assumed.** The owner uses Live with Max for Live, because he uses a Push alone as well. "Fewer tools" meant "easier to find", not a number. Mode and Sound may sit at places 9 and 10 in Live's list. The packs stay CC0 only. The owner's own collected sources are not used here; they come when he gives access.

**Unsure.**
1. Whether Live shows the text of the Sound knob on the Push, and whether it accepts that a plugin changes its own knobs after one of them moved. This is the largest risk of section 6. If it fails, folders and stars still work.
2. Whether each pad of a Drum Rack brings its own knobs to the display with our plugins, and whether choke groups stop them.
3. Whether 1 to 2 s of rendering at load time feels fast enough when I walk through sounds.
4. Whether loops of 3 s sound alive under a held chord. One live layer hides much, but only ears can tell.
5. Whether 52 tools and 29 Racks feel shorter than 35 and 75. Five people with 12 tasks decide.
6. Drone with Chaos and Vector with Terrain share their knobs on paper. Nobody has played them.
7. All percentages for finger positions (20, 25, 35, 55 %) are my guess and need a hand on a Push.
