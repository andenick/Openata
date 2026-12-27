# 00. Adversarial fact check of files 01 to 07

Date: 2026-12-27. Scope: the 15 claims that would hurt most if wrong, contradictions between files, and what still could not be checked.

**Tags.** VERIFIED = I read the primary source or measured it. REPORTED = secondary source or search digest only. MEMORY = recall only. UNKNOWN = not established.

**Access limits.** Ableton, Cycling '74, EBU and ITU pages could not be opened: the session's network settings do not allow those hosts. One command that probed those hosts, including a web-archive copy, was refused by the permission system; I did not retry them or use mirrors. Every claim about those pages therefore stays REPORTED, however many files repeat it. Search digests are not page reads.

**Result.** No claim behind an architecture decision was overturned. Every file had at least one error or harmful omission; those found are fixed in place and marked `CORRECTED:`.

## 1. The 15 claims

| # | Claim | Verdict | Source |
|---|---|---|---|
| 1 | `.amxd` outer layout: `ampf`, `meta`, `ptch`, little-endian payload sizes; five type codes and `amxdtype` integers (05) | **VERIFIED.** 35 unique real files parsed; all 29 with `ptch` at offset 32 satisfy size = file length - 32. Corrected: a real `nagg` file does exist, but it was built by a script, not saved by Max | Own parser; [1], [2] |
| 2 | Frozen layout: `mx@c`, big-endian, `dlst`/`dire`, sizes include headers (05) | **VERIFIED.** Independent writer rebuilt 8 of 8 frozen files with a `meta` chunk byte for byte. Two more without `meta` parse correctly. This proves layout, not that Live accepts a new file | Own writer; [1], [2], [3], [4] |
| 3 | Frozen devices carry `meta` = 7 (05) | **WRONG, corrected.** Also seen: 4, 117440512, and no `meta` at all. Detect freezing by `mx@c` | Same files |
| 4 | Third-party native externals on Push standalone "not proven" (01) | **TOO NEGATIVE, corrected.** Ableton's guidelines name the Push 3 Linux target (VERIFIED). Two externals running on hardware is REPORTED, one project. Ours is untested | [1], [3] |
| 5 | Push 3 standalone runs no VST or AU (01, 03, 05) | **REPORTED, holds.** Ableton's Push 3 Technical FAQ, by digest, says so and advises freezing tracks. No contrary evidence | [5] |
| 6 | "Push Plugin SDK" in firmware 2.5 is false (01) | **REPORTED, holds.** A fresh search found no trace of the SDK, that firmware, or the named vendors. Absence is not proof | Search, 2026-12-27; [6] |
| 7 | Live does not load CLAP (01, 02) | **REPORTED, holds.** Ableton's format article, by digest, lists VST2, VST3 and AU only | [7] |
| 8 | Live fills the panel only up to 64 plug-in parameters (01, 07); 128 at most (06) | **REPORTED, both hold and do not conflict.** 64 is the auto-fill threshold; 128 is the most a user can map. The 128 figure is VERIFIED only as Producer Pal's documentation | [8], [9] |
| 9 | clap-wrapper adds 2,096 VST3 parameters with the MIDI dialect (01) | **VERIFIED.** 16 x (130 + 1), IDs from `0xB00000`. **Two omissions corrected:** preset-discovery adds one more parameter, and both `clap_plugin_as_vst3` pointers are called without null checks | [10], [11] |
| 10 | Push shows plug-in parameters in banks of 8 in host order (01, 07) | **VERIFIED for Push 1 and 2 scripts only** (decompiled Live 12). No Push 3 script was available: behaviour there is UNKNOWN | [12] |
| 11 | MCP 2026-07-28 rules: `server/discover`, `resultType`, `ttlMs`/`cacheScope`, no sessions, stdio framing, annotation defaults (06) | **VERIFIED, one overstatement corrected.** Tool-name and ordering rules are SHOULD. "Must not vary per connection" is MUST | [13] |
| 12 | rmcp 3.17.0, Apache-2.0, MSRV 1.88; HTTP Host-check flaw fixed in 1.4.0; Origin unchecked by default (06) | **VERIFIED** | [14], [15] |
| 13 | EBU 3341/3342 vectors, K-weighting, true-peak table (04) | **Values VERIFIED against independent open-source test suites, not against EBU or ITU.** Corrected: cases 11 and 14 lacked trailing silence. My calculation gives true peak cases 15 to 19 within 0.003 dB of the file's figures | [16], [17], [18] |
| 14 | DSP coefficient tables: halfband, Hilbert, matched biquads, BBD, Dattorro, BLEP alias levels (04) | **VERIFIED by recomputation. One label corrected:** the 8-coefficient halfband used tb = 1/24, not 0.0417. Dattorro matches one public-domain implementation; the paper is unread | Own code; [19], [20], [21] |
| 15 | Licence traps: Faust per function, chowdsp per module, eurorack, exported gen~ code (02, 03, 04, 05) | **VERIFIED** for the items listed in section 4. Added: the VST3 SDK is now MIT | [20], [22] to [26] |

## 2. Corrections made in place

| File | Change |
|---|---|
| 01 | Extra "Preset" parameter; both `clap_plugin_as_vst3` pointers needed; externals on Push |
| 02 | Live 13 announcement date: 10 November, not 11 November (REPORTED) |
| 03 | Sample limit applies before Push 13.0b30 (two places) |
| 04 | Halfband tb label; trailing silence in cases 11 and 14; ripple bound 1.22e-7 dB |
| 05 | Real `nagg` file; frozen `meta` values; second source on MIDI Tools and Push |
| 06 | SHOULD versus MUST for tool names, order and text JSON; preset-discovery costs a parameter |
| 07 | Push 3 custom view size, 960 x 160 (REPORTED) |

## 3. Contradictions between files

| Topic | Files | Resolution |
|---|---|---|
| Native externals on Push | 01 "not proven"; 05 "used on Push 3" | Resolved: supported on paper, one project reports success, ours untested |
| Samples in Max devices on Push | 03 "cannot"; 01, 05 "from 13.0b30" | Resolved: depends on version. Measured on a virtual Push only |
| Push 3 display size | 07 "no figure"; 01, 03, 05 960 x 160 | Resolved as REPORTED |
| MIDI Tools on Push | 03 "do not run"; 05 "UNKNOWN" | Not available on Live 12 line (REPORTED, two sources). Live 13 UNKNOWN |
| Parameter limit | 01, 07 say 64; 06 says 128 | Both right, different limits (row 8) |
| Parameter budget against preset-discovery | 01 "64 or fewer"; 06 recommends preset-discovery | **Open design conflict.** Use 63 or fewer until Live is tested |
| MIDI dialect | 01 section 5.3 drops it; 01 section 8 needs it for MPE | **Open.** Only a test in Live settles it |
| Live 13 announcement date | 02 said 11 Nov; 01, 07 say 10 Nov | Resolved: 10 Nov |
| `live.miditool.in` outlets | 03 describes two; 05 notes a third since Max 8.6.3 | Not re-checked; follow 05 |
| UI font | 07 proposes B612; it also notes the repo uses Atkinson | Design choice, not a factual conflict |

## 4. Licence items read directly

- **Faust.** GPL-3.0-only: peak/RMS compression gain, FFcompressor, limiter_lad, expander, vital_rev, kb_rom_rev1. LGPL-2.1-only: hysteresis.lib. MIT: jpverb, greyhole, xfer_ott, sinarctan, lowpassLadder4, matched filters. STK-4.3: diodeLadder, korg35LPF, compressor_mono, limiter_1176, moogLadder, dattorro_rev. The last is declared with the spelling `licence`, so a grep for `license` misses it.
- **chowdsp_utils.** BSD-3: core, buffers, math, simd. The compressor, eq, filters, reverb, modal, sources, waveshapers, dsp_utils and visualizers modules are GPL-3.
- **eurorack.** STM32 code MIT, AVR code GPL-3, hardware CC BY-SA 3.0. Test files in Plaits, Rings, Elements and Marbles carry GPL headers; the Clouds test does not.
- **mi-plaits-dsp-rs.** MIT, but its licence file names only the port's author. Credit the original Plaits author too.
- **Exported gen~ code.** Cycling '74's terms or GPL-3. Do not commit it.
- **SDKs.** VST3 SDK MIT, clap-wrapper MIT, AudioUnitSDK Apache-2.0.

## 5. Still not verified

1. All Ableton page claims: Push standalone limits, the 64 threshold, Live 13 beta details, edition splits, MIDI Tools on Push.
2. EBU 3341, EBU 3342 and BS.1770 original text.
3. Whether Live counts clap-wrapper's extra parameters toward 64.
4. Whether Live or Push accepts an `.amxd` written by our own tool.
5. Parameter banking on Push 3.
6. The colour-blindness matrices in 07 match the `colorspacious` library [27]; the 2009 paper is unread.

## Sources

1. https://github.com/Ableton/maxdevtools (c3e1357)
2. https://github.com/dreamrec/LivePilot (86743d3)
3. https://github.com/cardamien/push3-max-lab-live13 (e4c9281; `guides/standalone.md`, `guides/samples-from-push.md`)
4. https://github.com/h1data/M4L-MIDI-tool-examples (7b7e586)
5. https://help.ableton.com/hc/fr/articles/8483166334748 (search digest)
6. https://www.ableton.com/en/release-notes/push-13-beta/ (search digest)
7. https://help.ableton.com/hc/en-us/articles/5937501570460 (search digest)
8. https://help.ableton.com/hc/en-us/articles/209067009 (among the digest's results on the 64 threshold)
9. https://github.com/adamjmurray/producer-pal (44f65e2; `docs/features/limitations.md`)
10. https://github.com/free-audio/clap-wrapper (c3a2531; `src/wrapasvst3.cpp`)
11. https://raw.githubusercontent.com/steinbergmedia/vst3_pluginterfaces/master/vst/ivstmidicontrollers.h
12. https://github.com/gluon/AbletonLive12_MIDIRemoteScripts (e83d519; unofficial decompile)
13. https://github.com/modelcontextprotocol/modelcontextprotocol (b1d8a2d; `docs/specification/2026-07-28`, `schema/2026-07-28/schema.ts`)
14. https://github.com/modelcontextprotocol/rust-sdk (19201ed)
15. https://github.com/rustsec/advisory-db (a2b2d22)
16. https://github.com/twwalsh/loudness (c5af808)
17. https://github.com/jiixyj/libebur128 (1f3fc73)
18. https://github.com/sdroege/ebur128 (241d390)
19. https://github.com/khoin/DattorroReverbNode (d65d0da)
20. https://github.com/grame-cncm/faustlibraries (d501ba4)
21. https://github.com/jpcima/bbd-delay-experimental
22. https://github.com/Chowdhury-DSP/chowdsp_utils (e97b826)
23. https://github.com/pichenettes/eurorack (f4cfa76)
24. https://github.com/sourcebox/mi-plaits-dsp-rs (a6eaa2e)
25. https://github.com/shakfu/gen-dsp (`genlib_ops.h` header)
26. https://raw.githubusercontent.com/steinbergmedia/vst3sdk/master/LICENSE.txt
27. https://github.com/njsmith/colorspacious (`colorspacious/cvd.py`)
