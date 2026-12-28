# Openata native preview

This development package contains 26 instruments and 28 effects in **one VST3 bundle and one CLAP file**. Both formats use the same 54 tool names. Keep Common Tone installed for old sessions. The new tools have separate identities and do not replace the old ones automatically.

## Try it

1. Close your DAW and extract the archive. Keep the entire `Openata.vst3` folder together. On Windows the file inside it has the same extension.
2. With Python 3.10 or newer, run `python install.py install` from the extracted folder. Use `python3` on Linux or macOS and `py` on Windows if necessary. For a custom VST3 folder, add `--vst3-dir "path to your folder"` to each command. The installer runs for the current user and keeps a receipt next to each plugin.
3. Run `python install.py verify`. If you prefer manual installation, copy just the desired format into a folder your DAW scans, keeping the entire VST3 folder intact.
4. Rescan plugins. In Live, enable the VST3 user folder or point the custom VST3 folder at the directory printed by the installer. Use the VST3 version with the Openata Racks. Hosts with CLAP support can use either format.
5. Start with a blank project at a low monitor volume. Load **Openata Synth**, hold two notes, and try pressing one harder. The top panel shows the incoming pressure, slide and bend by MIDI channel. A shared channel can carry more than one held note. Compare Analogue and Phase, then save and reopen a copy of the project.
6. To remove an installation made by the script, close the DAW and run `python install.py remove` with the same folder options. Back up edited files separately. Leave the receipt files in place until removal.

| Platform | Per-user plugin folders |
|---|---|
| Windows | `%LOCALAPPDATA%\Programs\Common\VST3` and `%LOCALAPPDATA%\Programs\Common\CLAP` |
| Linux | `~/.vst3` and `~/.clap` |
| macOS builds | `~/Library/Audio/Plug-Ins/VST3` and `~/Library/Audio/Plug-Ins/CLAP` |

## Sounds and controls

- The preset browser includes 2,277 converted sounds, 60 new candidates and 15 starting settings for the new engines. Try **Felt to Foil** in Electric Piano and **Glass Bellows** in Synth. The new sounds still need listening and loudness review.
- The first eight controls are macros. Where present, Mode is control nine. Changing modes recalls knob positions. Reverb shares Mix across modes. A greyed-out control is inactive in the current mode.
- **Layer Synth** stacks two pairs of synthesis engines with independent registers, entrances and levels. **FM Bass & Drums** has six voice types. **Multi FX** offers twelve performance effects. **Guitar FX** starts with the original amp settings and optional pedals.
- **Sampler** starts with ten built-in tones. To use a recording, set the environment variable `OPENATA_SAMPLER_WAV` to the full path of a WAV file before launching the host, then select **Own sound**. The file must be a supported PCM or floating-point WAV up to 32 MiB. The variable applies to new instances in that process. Keep a copy of your recording and its path with the project. A missing or unreadable selected file is silent. Without an assigned path, Own sound uses the house piano. Drag-and-drop and per-project sample storage are pending.
- Turn on MPE in Live for independent finger gestures. On Push standalone, freeze or render computer-plugin tracks before unplugging. The Max devices are a separate build.

## Scope of this preview

The new library is still undergoing host and performance tests. Save new projects separately. It preallocates processors for all modes. A mode switch can need extra CPU or a host restart for latency compensation. Some original effects can exceed full scale. The sample-peak repairs do not guarantee a true-peak ceiling. Chord expansion follows each underlying instrument's voice limit. In-key chord choices currently use C major in the shared player. The shared movement settings travel with the tool. Host automation of a mode switch is disabled for Compressor, Gate, Ducker and Chorus & Phaser.

Live, Push, hardware audio latency, long tails, system accessibility and listening remain acceptance work. The Windows build is unsigned. The included branch contains no model service. Keep audio and projects local and back up work before testing.
