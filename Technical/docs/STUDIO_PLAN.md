# Openata development plan

## Where to resume

**Fix the first playback fault before converting presets.** Render Slowtime through changes of speed that finish one and two samples away from normal. After the transition, compare with the latency-aligned dry input. Check both channels, random block boundaries and the next loop. Preserve the failing case as a regression. The rest of [Wrong results](KNOWN_FAULTS.md) and the engine risks below are next.

The [owner’s decisions](REBUILD.md) and [control map](tools.json) govern the rebuild. The target is **54 native tools** from 70 sources, with **51** in the first release. FM Bass & Drums, Multi FX and Sampler follow. The [longer plan](HYPERPLAN.md) covers later waves. The current Max build has 48 devices. The proposed 45-device roster belongs to a later consolidation.

The review covered the tracked inventory, 14 shared crates, every plugin’s catalogue entry, Max sources and generated devices, host checks, packaging, workflows, measurements and research. The Rust and host findings combine source inspection with earlier measurements. The [migration backlog](MIGRATION_BACKLOG.md) has one row per plugin plus the shared engine. Regenerate it with `python3 Technical/tools/studio/audit.py`.

### Try the work available now

1. Open [Openata Studio](../../Outputs/Openata%20Studio.html) locally in a current desktop browser. Use **Presets** to find a source recipe and its future tool. The browser shows literal values it can read from the source. A receiving synth may use different units.
2. In **Rhythms**, search by place, instrument or grouping. Read the provenance. Transfer group starts to **Dynamics**, set the cycle in quarter notes and choose a MIDI track or pitch. Compare the velocity bars and save a new Standard MIDI File. Set Mix to zero for an unchanged copy. Only attack velocities change.
3. Expand **Check a step layout for Live 13**. It estimates row size, off-grid attacks and collisions. It pools channels within one track and pitch. It makes no changes in Live.
4. Use [the Live checklist](../m4l/LIVE_TEST_CHECKLIST.md) on disposable Sets. Start with Electric Piano Lite, Drum Kit Lite, Synth Lite, one MIDI Tool, an audio effect and Bridge. Record exact host version, Push mode, sample rate, buffer, CPU, console and reopening result.

## Sequence and acceptance tests

| Order | Work | What allows the next step |
|---|---|---|
| 0A · Playback | Slowtime, Scatter fades, Snap and Shear headroom, Freeze recall, sidechain and remaining wrong results. Start from [the recorded cases](KNOWN_FAULTS.md). | Each case has a reproducer, a before and after number and a test that fails when the fault returns. |
| 0B · Event safety | Stress the 1,024-event boundary with sustained notes, pressure floods and reused IDs. The wrapper can update the held list before dropping an event. Reserve room for releases or split blocks in a bounded way. | At 1,023, 1,024 and 1,025 events, engine and host agree on active IDs, releases arrive, output falls silent, and the audio thread allocates nothing. |
| 0C · Host truth | Run the VST3 probe against the patched binary the installer ships. Make a missing expected gesture fail. Allow explicit exceptions for silent or gesture-independent sounds. | An intentionally disconnected slide fails CI. Distinguish shared output saturation and MPE channel reuse from misrouting. |
| 1–2 · Expression and voices | Introduce a shared expression model, reliable releases, chord ownership and consistent state snapshots before making reference renders. Check the 28 overlapping control-click cases first. | Measure direct changes and movement steps at identical positions and depths. No stuck notes or unexplained cross-note changes. |
| 3 · First conversions | Synth exercises polyphony and mode changes. Ducker exercises sidechains and latency. Reverb exercises state and tails. Generate IDs, Push banks, units, menus and automation tests from one table. | Round-trip state, undo and automation by permanent ID. Cover ID 990 and noncontiguous keys. Exercise menu lengths and interval counts separately. Stop bulk migration on any unexplained null-test miss. |
| 4–6 · Move the rest | Migrate by script, then revisit by ear. Check the 169 chain presets separately, including the polarity of Breadth’s “Only the edges”. Preserve old polarity for conversion or record a deliberate exception first. | Every source and preset has old and new IDs. Load each conversion twice. Include old Set and plugin rollback instructions. |
| 7–8 · Distribution | Test Windows, macOS and Linux installers in occupied libraries. Verify packaged artifacts, upgrade, signing, screen scale, keyboard access and removal. | User edits survive, receipts agree, no outside files change, and a host can find and restore the installed version. |
| After release | Revisit [waves 9–12](HYPERPLAN.md) after listening and player trials. | New devices meet a named gap and win a comparison with extending an existing device. |

The [native review](evidence/native-review.md) gives code locations and experiments. Of 2,732 historical scored checks, 664 missed target. Some measurements predate repairs. Start with the 50 plugins flagged for potentially inaudible controls and the 44 flagged for preset loudness. Test inactive modes and intentional silence before changing any knob. Compare a pluck and a pad by ear at matched loudness.

## Sequencers, instruments and useful new tools

| Candidate | First implementation | Portable form | Acceptance test |
|---|---|---|---|
| **Groove by drum** | Extend Pocket. Pin the kick, move one role, compare timing, drift and repetition. Add explicit cycle origin and beat unit. | Studio isolates velocity by pitch and track. Next, support independent offsets and compensated note-offs. | At zero, export identical bytes. Edit one role and compare every other note. Loop 128 times without accumulating drift. |
| **Phrase contour** | Route a curve to velocity, then pressure or brightness in expressive instruments. Let releases finish under the pedal. | Studio’s Swell, Rise and Mix operate on existing performances. A side file can later remember controls, origin and exclusions. | A non-MPE keyboard stays playable. Check slider endpoints, simultaneous chords, repeats and the last note across a loop. |
| **Rhythm comparison** | Show two possible meters for the same onsets with cyclic phase, density, rests, coincidence and call-and-response by role. | Store numbers and descriptions in versioned JSON. Export player-approved changes. | If a different downbeat changes the result, show both readings. Avoid inferring a tradition from a pattern alone. |
| **Expression monitor** | Add a diagnostic view to Bridge and the native instruments showing pressure, slide, channel reuse and signal before shared processing. | Compare recorded MIDI events in any supporting DAW. | One-pad pressure should change that voice. A reused MPE channel can legitimately affect more than one note. |
| **Sound finder** | Start with 12 cross-host recall cases. Include keyboard, bass, pad, lead, pluck and kit. Preserve stable aliases for favourites when names change. | Publish per-host metadata and plain control recipes. The browser already searches 2,277 presets. | Give a player a sound description and 60 seconds to locate, play, save and recall it. Check XML escaping, duplicate names and parameter recall. |
| **Preset experiments** | Prototype Felt to Foil for Electric Piano and Glass Bellows for Synth. See [settings and gestures](evidence/presets-web.md). | Describe oscillator or model, envelope, articulation, range and movement so players can translate the idea. | Compare keyboard, full pressure and ten hard notes at matched loudness. Drop a preset that duplicates an existing sound. |

### Style and rhythm research

Maintain parallel research tracks for [rhythm and meter](evidence/rhythm-web.md), [presets and host discovery](evidence/presets-web.md), [MIDI and per-note expression](evidence/midi-web.md), and the host changes below. Record URL, read status, exact claim, contradictory evidence and practical test. Independently review each source before promoting a candidate to a factory preset.

Use separate fields for musical role, articulation, density, metric grouping, phase, time feel, timbral character, register, expressive input and performance context. A sparse accompaniment may be dry, short and pressure-responsive in several styles. Keep names, communities, context, disputed readings and evidence with every rhythm. Search words are many-to-many.

The six rhythm files contain 324 IDs and 983 citation entries. **238 records rely exclusively on snippets, 21 are marked sacred and only 27 have timing data.** Studio exposes context for all of them. It offers group accents for 230 entries whose grouping and grid agree and whose metadata passes the filter. Sacred, disputed and reconstructed entries remain reference only. Even a usable grouping needs source review. Studio imports no transcriptions or recorded feel from these records.

Next, compare straight and swung electronic timing, laid-back hip-hop, alternating Balkan groups, asymmetric cycles, ensemble interlock and sustained keyboard phrasing. Measure position relative to an explicit beat unit. Store median offset, spread, velocity contrast, tempo window, player or source, sample count and confidence by role. Keep unknowns empty. Discuss sensitive contributions with the relevant players before publication.

## Live 13 and other hosts

Ableton’s [announcement](https://www.ableton.com/en/blog/live-13-is-coming/) and [beta notes through 13.0b32](https://www.ableton.com/en/release-notes/live-13-beta/) are the sources for these experiments. Repeat against the installed build.

- **Step Sequencer.** The beta supports sizes 8, 16, 32, 64 and 128, with independent row rates, active lengths and directions. Rows restart at loop boundaries. Test a 14-step cycle inside size 16 and different row lengths against a common loop. Compare the result when restarting halfway through.
- **Clip access.** The notes describe a new `midi_clip_type` property. They also say Max note functions are unavailable on Step Sequencer clips. Duplicate first, then use **Create → Convert to MIDI Notes** on the copy. Compare accents, offsets, repeats and chance. Conversion can lose detail. Confirm the property values on the installed Max before adding automatic detection.
- **Push.** The beta documents `live.push` custom displays. Test a stock bank and the custom display independently in controller and standalone modes. Keep ordinary labels usable when graphics are unavailable.
- **Presets and mapping.** Try the title-bar preset browser, Alt or Option plus the arrow keys, and a Rack mapped to one VST3 or AU parameter with meaningful units. Test the beta limitation on Max parameters under modulator macros. Avoid assigning a second owner to a remote-controlled parameter.
- **Portability.** Import type 0 and type 1 files in Live, Bitwig, Logic and REAPER. Compare ticks, order, track layout, bend and slide before and after host export. Live can change resolution on export. Keep the original project for note IDs, probabilities and other host data. Verify CLAP in a supporting host, VST3 in Live and AU on macOS. No DAW is certified by file tests alone.
