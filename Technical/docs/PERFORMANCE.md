# Performance

How much of the processor every plugin takes, how long it delays the sound, and which ones suit playing live. Measured on 28 December 2026. Numbers: `Outputs/performance/load.csv` (now) and `load_before.csv` (27 December, one run, before this round).

What ruins a performance is the slowest block, not the average: one block that is not ready in time is a click. At 48 kHz a block of 64 samples lasts 1.33 ms, one of 128 lasts 2.67 ms.

**All of this was measured on Linux, on a shared server processor at 2.1 GHz. Nothing has been measured on Windows, with ASIO, with an Apollo or in Live.**

## In short

- The 41 effects and Thud, one copy each, went from 104 to 74 % of a core on average, and the sum of their slowest 64-sample blocks from 188 to 115 %.
- No plugin became slower beyond the noise of the measurement.
- For playing live, leave out Balm, Berth, Sieve, Stillness, Chorale and Ceiling: they delay the whole Set by 10 to 85 ms. Use few copies of Backline, Lantern and Reel.
- A typical live Set of 121 light and medium plugins fits on one core: 70 % on average, 76 % in the slowest block.
- A Set of all 42 at once does not fit on one core at 64 samples (slowest block 114 %) and barely at 128 (97 %). Before it was 163 and 138 %.

## All effects and Thud

Per cent of one core at 48 kHz, one copy, playing music. 100 % means the block takes as long to compute as to play.

- **Mean** and **Worst**: default sound, blocks of 64 samples. **Before**: the old version's worst block, measured side by side with the new one.
- **Heaviest**: the worst block of the heaviest preset, or of the default sound with sixteen knobs moving, whichever is higher.
- **Delay**: in ms at 48 kHz, as reported to the host. In brackets the range over the presets.
- **Copies**: how many of the default sound fit on one core with the slowest block at 70 %. Thud was not counted, because this test plays no notes.
- **Use**: *Live* means under 4 ms of delay. *Live, few* also has a heavy worst block. *Mixing* means 10 ms of delay or more.

| Plugin | Mean % | Worst % | Before % | Heaviest % | Delay ms | Copies | Use |
|---|---|---|---|---|---|---|---|
| Backline | 8.0 | 9.1 | 9.6 | 14.0 | 1.6 | 7 | Live, few |
| Balm | 0.9 | 3.5 | 4.4 | 6.0 | 42.7 (21.3 to 85.3) | 54 | Mixing |
| Berth | 1.2 | 4.9 | 6.0 | 8.6 | 42.7 (21.3 to 85.3) | 35 | Mixing |
| Breadth | 1.3 | 1.3 | 1.4 | 1.5 | 0 | 45 | Live |
| Ceiling | 3.0 | 4.8 | 5.2 | 6.5 | 10.1 | 15 | Mixing |
| Chorale | 1.1 | 3.2 | 3.6 | 4.9 | 26.7 (15.4 to 44.5) | 29 | Mixing |
| Clearing | 4.0 | 4.8 | 10.2 | 6.8 | 0 | 12 | Live |
| Cloudbank | 2.4 | 3.2 | 4.2 | 4.9 | 0 | 22 | Live |
| Contour | 0.1 | 0.1 | 0.1 | 0.9 | 0 | over 200 | Live |
| Ember | 3.3 | 4.6 | 5.1 | 7.7 | 1.7 | 14 | Live |
| Footing | 1.0 | 1.1 | 1.1 | 1.5 | 0 | 49 | Live |
| Graft | 1.9 | 3.2 | 6.5 | 4.3 | 0 | 26 | Live |
| Hush | 0.6 | 0.8 | 0.8 | 0.9 | 3 (0 to 3) | 84 | Live |
| Keel | 0.1 | 0.1 | 0.1 | 0.1 | 0 | over 200 | Live |
| Keepsake | 3.5 | 3.7 | 4.6 | 5.8 | 2.6 | 16 | Live |
| Lantern | 5.2 | 7.5 | 24.5 | 16.4 | 0 | 9 | Live, few |
| Latch | 0.2 | 0.2 | 0.2 | 0.5 | 1 (0 to 8) | over 200 | Live |
| Orchard | 2.5 | 2.7 | 2.9 | 4.6 | 0 | 21 | Live |
| Places | 1.1 | 2.1 | 2.5 | 8.8 | 0 | 24 | Live |
| Plumb | 1.3 | 3.9 | 17.8 | 5.0 | 0 | 13 | Live |
| Press | 1.1 | 1.2 | 1.2 | 1.3 | 0 | 54 | Live |
| Pump | 0.4 | 0.5 | 0.5 | 0.7 | 0 | 126 | Live |
| Reel | 4.0 | 5.9 | 12.5 | 17.2 | 3.3 | 11 | Live, few |
| Ride | 0.6 | 0.7 | 0.8 | 0.9 | 0 (0 to 100) | 81 | Live |
| Scatter | 0.4 | 0.6 | 0.7 | 1.3 | 0.3 | 76 | Live |
| Shear | 1.6 | 1.9 | 2.2 | 4.2 | 1.7 (0.1 to 1.7) | 32 | Live |
| Sieve | 0.9 | 3.6 | 5.9 | 13.6 | 42.7 (21.3 to 170.7) | 56 | Mixing |
| Skew | 1.8 | 1.9 | 2.0 | 2.3 | 0.1 | 32 | Live |
| Slowtime | 0.4 | 0.6 | 0.6 | 1.0 | 0.3 | 99 | Live |
| Sluice | 5.0 | 5.5 | 7.2 | 5.7 | 1.5 | 12 | Live |
| Snap | 2.2 | 2.4 | 2.5 | 2.6 | 2.1 (0.1 to 2.1) | 28 | Live |
| Spiral | 0.6 | 0.6 | 0.6 | 1.5 | 0 | 99 | Live |
| Squeeze | 2.2 | 2.4 | 2.4 | 2.7 | 0.1 (0.1 to 6.1) | 26 | Live |
| Stillness | 1.5 | 8.8 | 15.1 | 13.3 | 85.3 | 32 | Mixing |
| Sway | 1.0 | 1.2 | 1.2 | 1.9 | 0 (0 to 5) | 50 | Live |
| Sympathy | 2.8 | 3.5 | 3.4 | 12.3 | 0 | 17 | Live |
| Thud | 0.3 | 0.6 | 0.7 | 0.7 | 0 | - | Live |
| Tide | 0.8 | 0.9 | 0.8 | 2.3 | 0 | 73 | Live |
| Tracer | 1.0 | 1.2 | 1.2 | 3.6 | 1.7 | 54 | Live |
| Twin | 0.5 | 1.6 | 1.4 | 2.6 | 0 | 91 | Live |
| Whirl | 2.1 | 2.2 | 4.3 | 2.4 | 2.2 | 29 | Live |
| Yardstick | 0.2 | 2.8 | 9.8 | 6.7 | 0 | 195 | Live |

Reading the table for a live Set:

- **Delays add up** along a chain. Ember, Backline and Reel in a row are 6.6 ms.
- **Some presets delay more than the default**, see the brackets: Ride up to 100 ms, Latch 8 ms, Squeeze 6 ms, Sway 5 ms. Balm, Berth and Sieve still need 21 ms at their shortest setting.
- **Three costs depend on the music.** Reel's worst block is 6 % for music that peaks at -6 dBFS, 10 % at 12 dB hotter and 17 % at 24 dB hotter; every loud hit costs some ten blocks in a row. Ceiling goes from 5 to 10 % over the same range. Backline takes a third less when both channels are the same.
- **Sympathy** is light until knobs such as Detune move: then 10 % on average, 13 % in the worst block.

## The other instruments

Still being written, and they get their own round. State of 28 December, 04:05. One phrase of a few notes, default sound; full chords cost several times more, see `KNOWN_FAULTS.md`.

| Instrument | Mean % | Worst % | Delay ms |
|---|---|---|---|
| Anvil | 1.5 | 1.9 | 0 |
| Bend | 1.3 | 1.7 | 0 |
| Bowl | 1.4 | 1.8 | 0 |
| Compass | 1.8 | 2.4 | 0 |
| Drawbar | 2.2 | 2.8 | 0 |
| Hearth | 2.4 | 2.5 | 0 |
| Hollow | 2.0 | 2.1 | 0 |
| Loom | 2.9 | 3.3 | 0.1 |
| Mist | 1.2 | 1.5 | 0 |
| Mosaic | 1.6 | 1.8 | 0 |
| Nettle | 1.1 | 2.5 | 0 |
| Orbit | 3.2 | 3.4 | 0 |
| Palm | 1.6 | 2.2 | 0.1 |
| Partials | 1.6 | 1.9 | 0 |
| Pixel | 0.3 | 0.5 | 0.3 |
| Reed | 1.2 | 1.6 | 0 |
| Rosin | 2.0 | 2.8 | 0 |
| Rudiment | 1.9 | 3.1 | 0.1 |
| Satchel | 1.8 | 3.2 | 0.1 |
| Sextet | 1.4 | 1.9 | 0 |
| Tether | 1.9 | 2.8 | 0 |
| Thicket | 3.2 | 3.4 | 0 |
| Tine | 2.3 | 3.0 | 0.1 |
| Vesper | 1.0 | 1.2 | 0 |
| Vowel | 2.1 | 3.5 | 0 |
| Wand | 1.1 | 1.4 | 0 |
| Weather | 1.6 | 2.0 | 0 |
| Zither | 1.9 | 2.3 | 0 |

## How many fit on one core

Measured at 64 samples, copies started apart as the plugin shell does it, limit 70 % so that Live and Windows have room. This processor is slow; a current desktop should hold more, but that is not measured.

| Set | Mean % | Slowest block % |
|---|---|---|
| 121 plugins: 50 Keel, 30 Contour, 12 Press, 6 Squeeze, 6 Pump, 4 Hush, 4 Spiral, 2 each of Footing, Clearing, Orchard and Thud, 1 Ember | 70 | 76 |
| 60 Press | 70 | 78 |
| 16 Clearing | 77 | 84 |
| 16 Ember | 55 | 74 |
| 8 Backline | 73 | 79 |
| All 42 once | 91 | 114 |
| All 42 once, 128 samples | 88 | 97 |

One Track runs on one core, so a long chain counts as one of these sets. Different Tracks can share the work between cores (general knowledge about Live, not tested here).

## What was changed

Mean and worst block at 64 samples, old and new version measured in turn, at least six times each, lowest value kept. "Same" under Sound means identical to the last bit in every preset; a level such as -70 dB is what remains when the old sound is subtracted from the new one.

| Plugin | Change | Before | After | Sound |
|---|---|---|---|---|
| Reel | Cheaper tape hysteresis | 9.5 / 12.5 | 4.1 / 5.9 | -57 dB or less |
| Reel, knobs moving | Same | 20.3 / 24.1 | 4.5 / 6.6 | |
| Lantern | Pitch shifting spread over blocks; double overlap only above a ratio of 2.03 instead of 2.0 | 13.2 / 24.5 | 5.2 / 7.5 | **Changed**, see below |
| Lantern, knobs moving | Same | 20.9 / 44.2 | 10.8 / 16.4 | |
| Graft | New filter bank | 5.1 / 6.5 | 1.9 / 3.2 | -93 dB or less |
| Clearing | Cheaper modulation in the reverb network | 8.0 / 10.2 | 4.0 / 4.8 | -65 dB, worst -35 dB |
| Cloudbank | Same | 3.4 / 4.2 | 2.4 / 3.2 | -82 dB, worst -69 dB |
| Whirl | Paths to the microphones worked out now and then, straight lines in between | 4.0 / 4.3 | 2.1 / 2.2 | -66 dB or less |
| Sluice | Cheaper ladder filter and tilt | 6.8 / 7.2 | 5.0 / 5.5 | -103 dB or less, one self-oscillating preset -40 dB |
| Yardstick | Meter work spread over blocks | 0.4 / 9.8 | 0.2 / 2.8 | Same |
| Plumb | Meter work spread over blocks | 1.4 / 17.8 | 1.3 / 3.9 | Same |
| Stillness | Fourier work spread over blocks | 1.5 / 15.1 | 1.5 / 8.8 | Same |
| Sieve | Less work per spectrum | 1.5 / 5.9 | 0.9 / 3.6 | -120 dB or less |
| Berth | Same | 1.5 / 6.0 | 1.2 / 4.9 | -128 dB or less |
| Balm | Same | 1.1 / 4.4 | 0.9 / 3.5 | -128 dB or less |
| Keepsake, Ceiling, Shear, Orchard | Faster filters | 4.3, 3.2, 1.9, 2.7 mean | 3.5, 3.0, 1.6, 2.5 mean | -73 dB or less |
| Ember | Shaper for Tube | 4.2 / 5.1 | 3.3 / 4.6 | -113 dB or less |
| Backline, both channels alike | Heads computed once | 9.2 / 10.8 | 5.9 / 8.2 | -105 dB or less |
| Backline, stereo | Little changed | 8.8 / 9.6 | 8.0 / 9.1 | |
| Places, knobs moving | Rooms change hands over more blocks | 6.6 / 15.6 | 4.4 / 8.2 | Same, except while the room changes |
| Thud | Cheaper clipper | 0.4 / 0.7 | 0.3 / 0.6 | -50 dB or less, except the snare "Paper snare" (-10 dB: other random noise after the first hit, read) and "Fourth kick lets go" (-27 dB, not traced) |

The other effects compute the same sound to the last bit at the same cost. Tracer is the exception with -117 dB in ten presets.

In every plugin:

| Change | Measured effect |
|---|---|
| Effects rest after 30 s of silence, or after their tail if that is longer | All effects together on silence: 98 to 9 % of a core. What is left is Reel, whose tape hiss never stops, and the five meters and utilities, which never rest |
| Copies that start together are set 0 to 31 blocks apart, so their Fourier transforms do not fall into the same block | 8 Stillness: slowest block 78 to 16 %. 8 Berth: 43 to 12 %. 8 Sieve: 30 to 8 %. 8 Yardstick: 25 to 4 % |

**Lantern sounds a little different.** In the presets a third of an octave changes by up to 2.4 dB, the level by up to 0.3 dB, and the waveform cannot be compared. Somebody has to listen to it.

**What became slower or later** (reported by the makers, not measured again): switching a plugin on takes up to 3.6 ms longer, because of the silent blocks. Plumb shows its readings up to 8 ms later. When Places is moved to another room, the new room arrives after 0.55 s instead of 0.39 s.

**Resting cut nothing.** 1,107 cases (every effect except the five meters and utilities, every preset, 3 s of music and then silence): 1,053 came to rest, the others still sounded after 90 s. A copy that never rests stayed below -138 dBFS afterwards in all of them. After waking, free-running movement and random parts continue from another point, so the level can differ: up to 0.9 dB in the default and first three presets of each effect, 3.7 dB in one Skew preset (reported by the makers, not checked again).

## Open

| Where | What happens | Evidence | Possible repair |
|---|---|---|---|
| Shell, after a reset by the host | Copies are only set apart again while the input is silent. If music arrives at once, they fall into the same block: 8 Stillness 18 to 58 %, 8 Berth 13 to 45 %, 8 Sieve 9 to 30 %, 8 Yardstick 5 to 27 %. The VST3 layer resets a plugin whenever the host pauses it | Measured with the real library in a small test host. Whether Live does this is unknown | Give the Fourier plugins a starting offset that survives a reset, instead of silent blocks **Later the same day:** the starting point now survives a reset. Worst block with 8 copies: Stillness 16 %, Berth 13, Sieve 9, Balm 8, Yardstick 5. Little gained for Plumb (38), Ceiling (39) and Places (22); Lantern, Chorale, Cloudbank, Graft and Twin still fall into step |
| Plumb, pressing Play | It restarts its measurement, and all copies restart in the same block: 8 copies 19 to 45 % | Measured | Keep the position of the Fourier window in `restart()`, clear only the averages **Mended later the same day** |
| Places, first block | 8 ms, six blocks of 64 samples. A click when it is loaded while something plays. Only the first effect and every 32nd one, because the others run silent blocks first | Measured | At least one silent block for every effect **Mended later the same day** |
| Scatter, Slowtime, Cloudbank: reset | Quick only shortly after the last reset. After a minute of playing 1.5 ms, as before, longer than a 64-sample block. Orchard takes 0.5 ms, Places 0.4 ms | Measured | Clear in portions, or mark old content as unread |
| Loading for the first time | Places computes its rooms for 0.11 s, Graft takes 0.02 s. This happens when the plugin is switched on, outside the audio | Measured | None needed |

## What is not proven

- **Windows, ASIO, Apollo, Live, Push**: not one measurement. The load there will differ, and so will the number of copies.
- **Hosts stopping plugins** and the order in which Live starts them: unknown, so the setting apart may work better or worse than here.
- **The window**: the makers report 50 to 4 pictures a second at rest, and cheaper pictures in Thud, Spiral and Snap. Measured by them under Wine only, not checked again.
- **A copy count above 32** repeats the same 32 starting points. With many copies of one Fourier plugin some still coincide.
- Presets were measured for one second each and copies with their default sound. Rare events after that are not covered.
- Lantern and Stillness fail an independent test when the sample rate changes between runs, see `KNOWN_FAULTS.md`. This round did not look into it.
- Higher sample rates were not measured. Expect about twice the load at 96 kHz.

## How it was measured

```sh
cargo run --profile tools -p ct-suite --example perf > Outputs/performance/load.csv
```

- One second of synthetic music at 48 kHz with peaks at -6 dBFS (`ct_test::music`), a phrase of notes for instruments. Moving: sixteen knobs follow the built-in LFOs.
- The clock is the processor time of the thread, not the time on the wall, so other programs disturb it little. Each block is measured several times and the quickest counts, which removes chance but keeps every block that is slow by design.
- The machine was busy with other work throughout. The whole table was therefore run 6 times each for the old and the new version, in turn, and 16 times for ten plugins that looked odd; `load.csv` holds the lowest value of each cell. One run alone can be 10 to 20 % higher.
- Differences under about 5 % mean nothing. Squeeze, Sympathy, Tide, Sway and Twin looked slower at first; after 16 runs there was no difference.
- `tools` is the release build without link-time optimisation. The real release build gave the same load: 76.9 against 77.3 % summed over the 42.
- The compiler may use only what every 64-bit Intel or AMD processor has (SSE2).
- Tests after the changes: 602 passed in the shared crates and the 42 plugins, 184 in the 14 instruments that use the changed DSP. None failed. Another 33 are skipped by design: they print costs or draw pictures.
