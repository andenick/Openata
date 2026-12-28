# Building a Common Tone plugin

One plugin is one crate in `Technical/plugins/<slug>/` with three files you write:

| File | Holds |
|---|---|
| `src/lib.rs` | Parameters, DSP, picture, `pub static PLUGIN: Plugin`. Split into modules past ~500 lines |
| `tests/<slug>.rs` | `ct_test::standard(&PLUGIN)` plus tests that **measure** what the plugin claims |
| `NOTES.md` | Method, sources, measured numbers, known limits (template at the end) |

`Technical/plugins/keel` (effect) and `Technical/plugins/thud` (instrument, with draggable handles and NOTES.md) are the references. Read the one nearest to yours first, then `ct-core/src/{param,engine,def}.rs`, `ct-ui/src/hero.rs` and `ct-dsp/API.md`. The host wrapper, window, presets, undo, A/B, agent access and file formats are done for you: a plugin contains only what makes it itself.

## Running

```sh
Technical/scripts/ct.sh ct-<slug>                 # build and test, prints only what matters
Technical/scripts/ct.sh ct-<slug> -- name_of_test # one test
```

The battery writes `Outputs/screenshots/<slug>_dark.png` (defaults) and `<slug>_light.png` (first preset). For more views call `ct_test::screenshot(&PLUGIN, Some("Preset"), true, "file.png")` with `CT_SCREENSHOTS` pointing somewhere temporary. `Outputs/` keeps only the two standard ones.

## Parameters

- 64 at most, including step lanes. The **first eight are the macros**: big knobs in the window and the eight encoders on Push. Put them in the order a musician would reach for them. A complete, good-sounding result must be possible with these eight alone. By convention an effect's output trim is 7 and Mix is 8, if it has them.
- Everything after the eighth needs `.group("Filter")`. Groups become labelled sections. Keep each group together, two to eight controls per group. Most plugins want 8 to 24 parameters in total. More knobs is not better.
- `name` is what is printed: 16 characters at most, sentence case, plain words ("Mono below", not "LF X-OVER"). `desc` is one or two sentences saying what you will *hear* and when to use it. It is the help line for people and the manual for agents.
- Real units everywhere (`P::hz`, `P::db`, `P::ms`, `.unit(Unit::...)`). Choices are words, not codes.
- Ids are permanent, snake_case, and never reordered once released.
- Defaults: a correction tool (EQ, gate, utility) starts transparent. Everything else starts at a moderate setting that already sounds good and shows what it is for.
- No bypass parameter; hosts have one.

## Sound

- `process` gets at most 32 samples. Notes always land on sample 0 of a chunk. It must not allocate, lock, print or panic. Allocate in `prepare`.
- Never click: use `c.ramp(I)` or `c.ramp_db(I)` per sample for gains and mixes. Recompute filter coefficients per chunk when `c.changed(I)` or while modulated. Crossfade when switching modes, algorithms or delay times that would jump.
- Any nonlinearity that can alias is oversampled or antialiased, and a test states the measured alias floor.
- If wet audio is delayed, delay the dry path to match and report it with `latency()` or `latency_for()`. A test must null at Mix 0.
- Feedback stays bounded at every setting. The battery fuzzes the corners.
- Level-match: turning up a character control should change tone, not mostly loudness.
- Random generators have a fixed seed. Two instances must render the same.
- Work at any sample rate from 44.1 to 192 kHz with the same tuning and times.
- Tempo sync reads `c.transport`; lock phase to `beat` while playing so loops repeat exactly, and keep running when stopped.
- Instruments: handle velocity, sustain pedal (CC 64), pitch bend (`Bend` with and without key), pressure and timbre where they make sense, voice stealing without clicks, and `AllOff` (CC 123), which is a normal release. CC 120 and a reset by the host are done by the engine through `reset`, which has to silence tails too and must not allocate. Default level: one note at velocity 0.8 peaks between -18 and -9 dBFS, and a four-note chord does not clip.
- CPU budget in the battery's printout (optimised test build): under 5 % of a core for simple effects, 15 % for heavy ones and for eight-voice instruments. Explain anything above that in NOTES.

### Touch: pressure, slide and bend (instruments)

The main player uses Ableton Push, whose pads sense pressure continuously. Every instrument must be **played**, not only triggered. Use `ct_core::{Touch, Finger}`: feed `Touch::note` every event, keep one `Finger` per voice, call `start` when the voice starts and `follow` once per chunk. That covers Push in polyphonic and MPE mode, channel aftertouch and hosts with per-note expression.

- Bend applies per voice, always, in semitones.
- Every instrument has a group named exactly `Touch` with these four parameters, in this order, with these ids:
  - `press_to` "Press to": `P::choice`, three to five destinations **chosen for this instrument** (a bowed string: bow force, vibrato, swell; a drum: roll, pitch, damp; a filter synth: brightness, vibrato, swell, detune). First is the best one and the default.
  - `press` "Press depth": `P::lin(-1, 1)` in percent, default around 0.5, so pressure does something good out of the box.
  - `slide_to` "Slide to" and `slide` "Slide depth": the same for finger position, default depth around 0.4.
- A "Swell" destination makes notes start quiet and lets pressure bring them in. At least one preset must be playable by pressure alone.
- Drums: "Roll" repeats the hit while the pad is held, in time with the song (1/16 by default), with pressure as velocity.
- Pressure must be continuous in sound: no zipper, no jump at the first pressure message, no change of the release after the finger leaves.
- Test it: two held notes, pressure on one, measure that only that one changes and by how much; the largest sample step during a pressure sweep; pitch in cents after a per-note bend.

### Movement

LFOs, steps, recorded moves, camera and touch can already turn any knob of any plugin (`ct_core::movement`). Do not add a general-purpose LFO of your own. Do add modulation that is part of the instrument's own character or needs to differ per voice (vibrato, pulse width drift, envelope to filter). Because knobs can now move all the time, every continuous parameter must be cheap and silent to move: no allocation, no table rebuild above 5 % of a block, no clicks.

### Speed

The player performs live at 64 to 128 samples per block. The **worst** block matters more than the average: spread FFT hops, table rebuilds and coefficient work over time instead of doing it all in one block. Do nothing for silent voices. No `sin`, `exp` or `powf` per sample per voice where a recurrence, a table or `ct_dsp::util` fast version does it.

### Honesty and licences

- Write code from papers, textbooks and the research notes in `Inputs/research` (04_dsp.md has methods, coefficients and test recipes). You may port MIT, BSD, Apache, Zlib or public-domain code if you put a notice in the file and an entry in NOTES. **Never open or copy GPL, LGPL, AGPL or unlicensed code**, not even to look something up.
- Do not claim to emulate a named product. Describe the method and the sound.
- Test names and NOTES state measured numbers. If a target is missed, write down the number you got.

## Picture

The upper field (`hero`) is 768 by 236 points in the family colour, drawn in dark ink. It must answer one question: *what is this doing to my sound right now?*

- Draw real state: the response the filter actually has, the gain reduction that happened, the voices that are sounding. Publish it with `c.viz.set(slot, v)` and `c.viz.push(hist, v)`. Never animate for decoration.
- Show the reference and the result together: input thin and light, output thick and dark. The eye should see the difference.
- It must be readable when silent. Draw the parameter-derived shape (curve, envelope, pattern) even with no audio.
- If a shape can be dragged, make it draggable with `h.handle(...)` or `h.steps(...)`, bound to the same parameters as the knobs.
- Label axes, sparingly. One number may be large if people read it while working.
- One idea per plugin, and it should be recognisable at thumbnail size. Do not copy another plugin's picture; the parallel meters and spectrum are shared vocabulary, the centrepiece is yours.
- Flat ink on flat colour. No gradients, glow, shadows, fake hardware or icons. Use `th.ink`, `th.ink_a(..)`, `th.field_hi`, `th.field_lo` only.
- Text never overlaps text or crosses a busy line. Nothing touches the edge of the field. Smallest text is 11 points.
- **Look at both screenshots with the Read tool, at full size, before you call it done**, and again after each change. Ask: could someone who has never seen it say what it does? What is the weakest thing in the picture? Fix that, then look again. Expect at least two rounds.
- The fonts lack →, µ, ♭ and ♯. Write "to", "us", "b", "#".

## Presets

Two places. In code (`presets: &[...]`): six to eight essentials. In `presets.json` next to `Cargo.toml`: the grouped collection, written later by sound designers, read by `bank: include_str!("../presets.json")` (put the line before `meters:`; the file may start as `{"presets": []}`).

Six or more in code. Each has a use ("Snare up front", "Vocal in a dense mix"), a `desc` an agent can match against a request, and only the values that differ from default. Cover the range: subtle, typical, extreme. The first one is used for the light screenshot. All must stay under +4 dBFS from the battery's -6 dBFS material and be audibly different from each other.

## For agents

An AI agent sees exactly what you write in `tagline` (60 characters, what it does, not marketing), `guide` (a paragraph: when to reach for it, the order to set things, what to watch for, typical starting values), `desc` and `meters`. Publish every number that would tell a listener whether a setting works (gain reduction, loudness, correlation, detected pitch) as a `MeterSpec`. Write as if explaining to a capable assistant who cannot hear.

## Tests worth writing

Beyond `standard`, prove the point of the plugin. Three to eight tests, each stating a number:

- Exactness: gains, cutoff frequencies, tuning in cents, delay times in samples, release times.
- Null at Mix 0 or at neutral settings.
- The claim itself: "removes 12 dB at the resonance and under 0.5 dB elsewhere", "holds loudness within 1 LU while drive goes from 0 to 24 dB".
- Artefacts: alias floor, clicks while a control moves (largest sample-to-sample jump against the same sound held still), noise floor.
- Edge cases special to this plugin.

A test that only checks "something came out" is not worth its line. Total test time for the crate stays under 30 seconds.

## NOTES.md

```markdown
# <Name>
<One paragraph: what it is and why someone would use it over what their DAW already has.>
## Method
<Signal flow and algorithms, with sources (paper, URL). Choices made and why.>
## Measured
| What | Target | Got |
## Limits
<What it does not do, does badly, or was not tested.>
## Borrowed code
<File, upstream, commit, licence. Or "None.">
```

## Sharing the machine

Several builders work here at once, on four cores. All share `target/`, so expect to wait for a lock now and then; do not change `CARGO_TARGET_DIR`. Build only your own crates (`ct.sh ct-<slug>`), never `--workspace`. Keep any single command under two minutes. If a *shared* crate fails to compile, someone is mid-edit: wait half a minute and try again.

## Do not touch

`ct-core`, `ct-ui`, `ct-dsp`, `ct-test`, `ct-plugin` and other plugins are shared. If something there is missing or wrong, work around it locally and report it. Do not run `git`, `cargo fmt` or `sync_registry.py`; the coordinator does.
