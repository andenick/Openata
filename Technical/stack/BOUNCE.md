# Check an FX Stack bounce in Live

**Mute speakers and headphones at the interface before playing or exporting.** The one-second test includes high frequencies, a short DC step and sharp changes. Leave clip, track and master gains at unity for the measurement. The input peaks at −8.18 dBFS. Lower listening volume with the hardware monitor control.

## Make a clean export

1. Start a disposable Live Set at **48 kHz, 120 BPM, 4/4**. Use an empty stereo track. Leave pan centered, sends down and the master chain empty.
2. Put **Sweep.wav** in Arrangement at **1.1.1**. Disable Warp, loop and all clip fades. Check the start marker and 0 dB clip gain. The other two WAVs are comparison files. Do not feed them through the effect.
3. Insert a fresh **Openata FX Stack**. Try **Blank canvas** first. Then try **Two clocks** with a fresh instance. Select the preset before playback. Leave clock following on, avoid automation and reset any earlier audio tails. Keep only the test track audible.
4. Export the stereo track from **1.1.1 to 1.3.1**, exactly two quarter notes or 48,000 frames. Choose WAV, 48 kHz, 32-bit float if available. Turn off normalization, dither, mono, render as loop and inclusion of return or master effects. Do not add a tail. The Two clocks reference ends with an audible signal by design. Save each bounce under a new name.

## Compare

Use Python 3.10 or newer. No packages are needed. Run from the directory containing the script, with paths to your files. On Windows replace `python3` with `py -3`.

```sh
python3 bounce_check.py compare "Blank canvas.wav" "My blank.wav" --kit
python3 bounce_check.py compare "Two clocks.wav" "My echoes.wav" --kit
```

The default is **exact sample equality**. A pass for Blank canvas checks the dry signal path. If it fails, fix the export setup before testing echoes. A mismatch on frame zero often points to a fade, offset, a different starting state or a gain change. The first frame is numbered zero.

For a separate check of small numeric differences between processors, keep the original result and repeat with an explicit peak error bound. This example allows at most 0.000001 full scale (−120 dBFS) in either channel on any frame. Choose a bound appropriate to the processors under test.

```sh
python3 bounce_check.py compare "Two clocks.wav" "My echoes.wav" --kit --atol 0.000001
```

You can also compare two of your own exports. Omit `--kit` to accept any matching sample rate and length. The tool does no alignment, trimming, gain adjustment or resampling. It reports per-channel sample peaks, largest absolute error, stereo RMS error in dBFS and the first mismatch. Exact silence in the difference reads −inf dBFS. A tolerance never permits a missing channel, missing frames or invalid samples.

- Exit **0** means both channels passed the requested bound.
- Exit **1** means at least one sample differed beyond the bound.
- Exit **2** means an invalid comparison, including missing files, a silent reference, unequal length or sample rate, a lost channel, damaged WAV data or a non-finite sample.

Stereo little-endian RIFF/WAVE PCM16, PCM24, PCM32 and IEEE float32 are supported, including standard stereo WAVE_FORMAT_EXTENSIBLE with matching valid and stored bit widths. Bit-depth reduction can introduce quantization error. RF64, compressed files and multiple data chunks are unsupported. This checks the selected time window only. A clean file comparison cannot establish real-time stability or confirm a physical Push setup.

## Regenerate the comparison files

The kit already includes the WAV files. To recreate them from the source repository, use new output folders and the matching native engine version.

```sh
cargo run --locked -p openata-stack --example stack_reference -- target/stack-reference
python3 Technical/stack/bounce_check.py make target/stack-reference target/stack-waves
python3 -B Technical/stack/test_bounce_check.py
```

The builder wraps the original stereo float32 bytes from `source.f32`, `tone-1.f32` and `tone-2.f32` without scaling them. The native reference used a fresh engine at beat zero for each factory preset. It provides an offline comparison for a host test. The Max DSP can differ slightly from the native reference. Record the exact Live and plug-in versions, preset, export settings, command and output when reporting a mismatch.
