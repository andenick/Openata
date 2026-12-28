# Burnish: two layers under each finger

**Status: planned, wave 4.** Nothing of it exists. Was called Burnish in report 08. Slug `burnish`, instrument, family Synth.
Marks: [read] source opened, [snippet] search result only, [memory] not checked, [calc] worked out, [proposal] our own number.

**In one sentence.** Every note is two complete sounds, and each finger decides for its own note how bright, how loud and how much of either is heard.

## Why people love the original

After the Yamaha CS-80 and GX-1 (study only, 08 §4.2). Its players speak of practising it like an instrument. Notes swell, brighten and shake one at a time inside a chord, so a chord player can bring out the melody by leaning on one finger. Push pads can do that.

## Why this and not something else

| Instead of | The difference |
|---|---|
| Live's Analog, Drift, Wavetable, Meld | They take pressure per note, but none is built as two full layers with a high-pass and a low-pass each and a blend per finger [memory] |
| Free synths such as Surge XT and Vital | Can be patched towards it by someone who knows how. Here it is there when you touch a pad [memory] |
| A free copy of the original | One search found none. The known ones are paid: [GX-80](https://www.musicradar.com/news/cherry-audio-gx-80-synth-plugin-yamaha-cs-80) and Softube's Model 77 [snippet] |
| Our Vesper | One layer, one filter. Burnish is for chords that are played, Vesper for everything else |

## Signal path

```
per note, twice (layer A and layer B)
  saw + pulse + noise -> high-pass 12 dB, ringing -> low-pass 12 dB, ringing -> layer level
  sine of the same oscillator ---------------------------------------------------^  (skips both filters)
A and B, faded by Blend -> note level, pan -> all notes added
  -> clang (one sine, own attack and decay moving its speed) -> chorus -> small reverb -> out
```

- Both filters ring but never sing by themselves.
- Filter envelope: start level, peak level, then rest at the knob. It has no sustain of its own.
- **Bend-in:** a hard note starts up to a semitone flat and rises into pitch.
- One clang modulator for all notes is enough, because multiplying is linear [calc].
- **Layers:** Side by side, A through B, B moves A's filter, Sync, and two spare entries.

## Parameters: 62 in eight pages, the last one with six

| Page | Contents |
|---|---|
| 1 Macros | Blend, Brightness, Resonance, Bloom, Attack, Release, Motion, Space |
| 2 Touch, Voice | Press to, Press depth, Slide to, Slide depth, Detune, Clang, Glide, Level |
| 3 Layer A | A saw, A pulse, A sine, A noise, A pulse width, A attack, A decay, A sustain |
| 4 Filter A | A low cut, A low cut peak, A cutoff, A resonance, A filter start, A filter peak, A filter rise, A filter fall |
| 5 Layer B | B saw, B pulse, B sine, B noise, B pulse width, B attack, B decay, B sustain |
| 6 Filter B | B low cut, B low cut peak, B cutoff, B resonance, B filter start, B filter peak, B filter rise, B filter fall |
| 7 Clang, Slow | Clang speed, Clang attack, Clang decay, Clang sweep, Slow rate, Slow shape, Slow to, Pulse motion |
| 8 Character | Bend-in, Stepped glide, Drift, Chorus, Width, Layers |

Brightness, Resonance, Attack and Release move both layers together and keep their difference. Bloom is peak level and rise time on one knob. Motion is the depth of the slow oscillator. Only one more parameter fits, so whoever wants to add one must remove one.

## Playing it

| | Default | Others |
|---|---|---|
| Pressure | **Lean in**: both low-passes up to 2 octaves, up to +6 dB, vibrato from 60 % of the way, at most 25 cents | Brightness, Swell, Vibrato, Clang, Blend |
| Slide | **Blend**: from layer A to B for that note alone | Low cut, Resonance, Clang speed |

**Floor.** Without pressure every preset is a finished sound at -30 LUFS or louder. Swell stops at 25 % of full level, not at silence. Bend plays the ribbon.

## Picture

Two overlapping hills, the pass-band of each layer as it is now. Each note is a mark standing on the hills. Pressing lifts the mark and widens its light. The question: *which part of the sound does this finger hold open?*

## Targets

| What | Target |
|---|---|
| Slope of each filter | 11 to 13 dB per octave |
| Resonance at full | peak 15 to 20 dB, dies away, never sings by itself |
| Bend-in at full velocity | starts 100 ±5 cents flat, within 5 cents of pitch after 80 ±20 ms; none at velocity 1 |
| Sine with both filters shut | unchanged within 0.1 dB |
| Pressure on one of four notes | its fifth harmonic at least +10 dB, neighbours within 0.3 dB |
| Pressure ramp | largest step at most 1.15 times the held sound's own |
| Glide | every voice from its own last note, together at the goal within 1 ms |
| Alias of a 3951 Hz saw | below -80 dB |
| Four notes, full pressure, every choice | peak under 0 dBFS |
| Load, eight notes (16 oscillators, 32 filters) | 15 % of a core in the worst block, 10 % is the aim |

## Presets: twelve to begin with

Opening titles (slow, pressure opens the filter) · Brass that leans · Two rooms (A dark, B bright, slide between) · Chord with one voice in front · Glass over wool (sine and noise) · Slow bell with clang · Stepped ladder · Ribbon lead · Soft organ swell · Bass with a bright edge · Wide drift pad · Played by pressure alone. No preset may imitate a named recording.

## Rights

Hardware of the 1970s, far past patent life [memory]. No maker or model name, no panel of coloured levers.

## Needs first

Wave 1: 16 MIDI channels, permanent numbers, the shared voice allocator. Wave 2: two-line chorus. The filters come from `ct-dsp`; check that the 12 dB ones reach the ring target without singing.

## Test first, and when to stop

1. **Three days:** engine with one fixed sound, no window. Play a four-note chord on a Push and lean on one finger. If the owner does not hear the melody come forward, stop and give Vesper the pressure mapping instead.
2. Sixteen oscillators and 32 filters above 15 % after one round of optimising: cut to six notes, not to one filter.

## Not settled

The true slope of the original filters: sources disagree (08 §4.2). Tune by ear, and claim no match.

## Sources

08 §4.2 with its links: [tour of the CS-80](https://www.cs80.com/tour.html), [Reverb Machine](https://reverbmachine.com/blog/exploring-the-yamaha-cs-80/), [Sound On Sound](https://www.soundonsound.com/reviews/yamaha-cs80), [Rhodes Chroma parameters](https://rhodeschroma.com/?id=panelparameterdescriptions), all [snippet]. **Name:** no hit in two web searches on 28 December 2026; no register was opened.
