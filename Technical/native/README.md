# Openata native preview

This development package contains 26 instruments and 28 effects in **one VST3 bundle and one CLAP file**. Both formats use the same 54 tool names. Keep Common Tone installed for old sessions. The new tools have separate identities and do not replace the old ones automatically.

## Try it

1. Check which VST3 folders your DAW scans. In Live, look under **Settings > Plug-Ins**. On Windows the default folder below may be outside the scan. To use an existing scanned folder, add `--vst3-dir "path to your folder"` to `install`, `verify` and `remove`. Keep one copy of each bundle across scanned folders.
2. Close your DAW and extract the archive. With Python 3.10 or newer, run `python install.py install` from the extracted folder. Use `python3` on Linux or macOS and `py` on Windows if necessary. The installer keeps a receipt next to each plugin.
3. Run `python install.py verify` to check the installed files. By default the script manages both VST3 and CLAP. For manual installation of just one format, copy the complete `Openata.vst3` folder or the `Openata.clap` file into a folder your DAW scans. On Windows the file inside the VST3 folder has the same extension.
4. Reopen your DAW, rescan plugins and look for **Openata Synth**. Use the VST3 version with the Openata Racks. Hosts with CLAP support can use either format.
5. Start with a blank project at a low monitor volume. Load **Openata Synth**, hold two notes, and try pressing one harder. The top panel shows the incoming pressure, slide and bend by MIDI channel. A shared channel can carry more than one held note. Compare Analogue and Phase, then save and reopen a copy of the project.
6. To remove an installation made by the script, close the DAW and run `python install.py remove` with the same folder options. This removes both managed formats by default. Back up edited files separately. Leave the receipt files in place until removal.

| Platform | Per-user plugin folders |
|---|---|
| Windows | `%LOCALAPPDATA%\Programs\Common\VST3` and `%LOCALAPPDATA%\Programs\Common\CLAP` |
| Linux | `~/.vst3` and `~/.clap` |
| macOS builds | `~/Library/Audio/Plug-Ins/VST3` and `~/Library/Audio/Plug-Ins/CLAP` |

## Host audio and clock

Installation leaves your DAW and interface settings alone. Use the DAW’s audio preferences to change sample rate or hardware buffer size. All instances take the audio format from the host on activation, including after the DAW restarts its audio engine. During playback or export the host can send shorter or unequal blocks.

Click **Clock** (or the tempo readout) at the lower right of the editor. **Host audio** shows the sample rate, maximum block length and last block processed. The last block can differ from your hardware buffer.

**Follow host tempo and meter** starts on. Synced controls follow the host’s musical position, tempo and time signature. One bar in 7/8 lasts 3½ quarter notes. Free rates in hertz and times in milliseconds stay absolute. If timing information is incomplete, Openata keeps the last valid values. Before any arrive, it uses 120 BPM and 4/4.

To run one device independently, clear **Follow host tempo and meter**. Drag or click the BPM and meter values. Local timing starts with the host settings and advances independently of tempo changes and timeline jumps, while playback remains under host control. Recheck the box to rejoin the current host clock. Overrides travel with each instance when you save the project. Changing sounds leaves that choice alone. Older projects start in Follow mode.

## Sounds and controls

- The preset browser includes 2,277 converted sounds, 60 new candidates and 15 starting settings for the new engines. Try **Felt to Foil** in Electric Piano and **Glass Bellows** in Synth. The new sounds still need listening and loudness review.
- The first eight controls are macros. Where present, Mode is control nine. Changing modes recalls knob positions. Reverb shares Mix across modes. A greyed-out control is inactive in the current mode.
- **Layer Synth** stacks two pairs of synthesis engines with independent registers, entrances and levels. **FM Bass & Drums** has six voice types. **Multi FX** offers twelve performance effects. **Guitar FX** starts with the original amp settings and optional pedals.
- **Sampler** starts with ten built-in tones. You can also embed your own recording in each instance. See the steps below.
- **Large chords** get extra headroom in Synth, Vector Synth, FM Synth, Chip Synth, Drone Synth and Organ. The gain eases down over 30 ms from the fifth sounding note. A stereo-linked soft knee above 0.90 limits sample peaks. True peaks and the final mix can still go higher.
- Turn on MPE in Live for independent finger gestures. On Push standalone, freeze or render computer-plugin tracks before unplugging. The Max devices are a separate build.

## Keep a WAV with the project

1. Load **Openata Sampler**. In Explorer, right-click a WAV file and choose **Copy as path**. On macOS, hold Option in Finder and copy the pathname. On Linux copy the full local path.
2. Paste the path in Sampler and click **Embed**. The waveform and duration confirm the import. Recording switches to **Own sound** for Keys. Slices reads the embedded sound directly. For a host that intercepts keyboard shortcuts, the separate offline **Openata Sample Import.html** in the Studio download can build a Live Rack from a file.
3. Save a copy of your project. Close and reopen it. Audio and cue points travel with the device, increasing project size. Treat any Set or Rack saved with this recording as a copy of the audio. The ordinary Openata knob presets contain settings only.
4. To replace the recording, embed another file. To remove it, click **Clear** then **Confirm**. Changing the recording fades out held notes. This action is outside knob undo and A/B. Use project copies for recovery.

Use mono or stereo PCM WAV at 8, 16, 24 or 32 bits, or 32-bit float. Maximum input is 32 MiB and 3,750,000 sample frames. Load while stopped because reading and preparing the WAV can take time. Invalid files leave the previous sound in place. The host state uses hexadecimal audio data and may take about twice the source size. Each DAW can impose its own limit.

The older `OPENATA_SAMPLER_WAV` setting still provides a fallback when a project has no embedded sound. Set it before launching the host. An invalid assigned file produces silence. With no assignment, Own sound uses the house piano in Keys. Embedding the file explicitly makes the project portable.

## Scope of this preview

The new library is still undergoing host and performance tests. Save new projects separately. It preallocates processors for all modes. A mode switch can need extra CPU or a host restart for latency compensation. Some original effects can exceed full scale. The sample-peak repairs do not guarantee a true-peak ceiling. Chord expansion follows each underlying instrument's voice limit. In-key chord choices currently use C major in the shared player. The shared movement settings travel with the tool. Host automation of a mode switch is disabled for Compressor, Gate, Ducker and Chorus & Phaser.

Live, Push, hardware audio latency, long tails, system accessibility and listening remain acceptance work. The Windows build is unsigned. The included branch contains no model service. Keep audio and projects local and back up work before testing.
