# Openata drum maps

Five 4 × 4 layouts start at MIDI 36 (C1 in Live). Numbering runs left to right, bottom row first.
Open **Pad cards.html** in a browser for five printable layouts. Each text file names the incoming notes for REAPER. The JSON lists the same pads, Play pitches, choke groups and instrument settings.
These are setup guides. The Live Drum Racks still need to be built and saved in Live. Push behavior has not been tested.

## In REAPER

Open a MIDI item in the MIDI editor. Use **File → Note/CC names → Load note/CC names from file** and choose a text file.
Enable note names in the editor. Use MIDI numbers if your octave labels differ.
The files label notes only. Load the instrument separately and apply the settings below.
Drum Kit, Hand Drums and Sampler each work as a single instance with their listed settings.
For FM drums, use separate instances. Filter each to its Receive note and transpose by Play minus Receive.
Drum Kit Lite requires Max for Live. Its text file is useful when editing a clip for export to Live.

## In Ableton Live

1. On an empty MIDI track insert a **Drum Rack**. Turn the track down before auditioning.
2. Put the listed instrument on pad C1. For native instruments use the Openata VST3. Open the chain list and its I/O section.
3. Set **Receive** and **Play** independently. Live often starts Play at C3 (60). Change it to the exact note in the table.
4. Choose the preset, then apply the shared settings and any pad overrides. Duplicate the configured chain to the other pads and rename them.
   Check the Receive, Play and Choke columns again after copying. A dash means no choke group. Matching group numbers let the pads cut each other off.
5. Trigger every pad at low volume. Check the hats, any repeated strokes and the last slice. Save the Rack to your User Library and reopen it on a fresh track.
   Check the same pads on Push with the track armed. To test per-note expression, enable MPE for the native instrument where available.

For a lighter setup, route all notes into a single instance of Drum Kit, Hand Drums, Sampler or Drum Kit Lite.
Keep the listed settings. This shares the instrument's internal voices and choke behavior. Separate pad names and mixer chains require the full setup.


## Drum Kit

**Openata Drum Kit**

Start with a fresh Drum Kit. Each tom gets its own pitch. A closed or pedal hat should silence the open hat.

Choke = Hats

| Pad | Receive | Play | Choke | Preset | Override |
|---|---|---|---|---|---|
| Kick | 36 C1 | 36 C1 | – | Default | – |
| Rim | 37 C#1 | 37 C#1 | – | Default | – |
| Snare | 38 D1 | 38 D1 | – | Default | – |
| Clap | 39 D#1 | 39 D#1 | – | Default | – |
| Tight snare | 40 E1 | 40 E1 | – | Default | – |
| Tom 1 | 41 F1 | 41 F1 | – | Default | – |
| Closed hat | 42 F#1 | 42 F#1 | 1 | Default | – |
| Tom 2 | 43 G1 | 43 G1 | – | Default | – |
| Pedal hat | 44 G#1 | 44 G#1 | 1 | Default | – |
| Tom 3 | 45 A1 | 45 A1 | – | Default | – |
| Open hat | 46 A#1 | 46 A#1 | 1 | Default | – |
| Tom 4 | 47 B1 | 47 B1 | – | Default | – |
| Tom 5 | 48 C2 | 48 C2 | – | Default | – |
| Crash | 49 C#2 | 49 C#2 | – | Default | – |
| Tom 6 | 50 D2 | 50 D2 | – | Default | – |
| Ride | 51 D#2 | 51 D#2 | – | Default | – |

## Hand Drums

**Openata Hand Drums**

The two left pads in each row play the low skin. The two right pads play the high skin. A and B duplicate a stroke for alternating hands. Try soft and hard strikes in the bottom row.

Layout = Pads · Stroke = By touch

| Pad | Receive | Play | Choke | Preset | Override |
|---|---|---|---|---|---|
| Low touch A | 36 C1 | 36 C1 | 1 | Default | – |
| Low touch B | 37 C#1 | 37 C#1 | 1 | Default | – |
| High touch A | 38 D1 | 38 D1 | 2 | Default | – |
| High touch B | 39 D#1 | 39 D#1 | 2 | Default | – |
| Low bass A | 40 E1 | 40 E1 | 1 | Default | – |
| Low bass B | 41 F1 | 41 F1 | 1 | Default | – |
| High bass A | 42 F#1 | 42 F#1 | 2 | Default | – |
| High bass B | 43 G1 | 43 G1 | 2 | Default | – |
| Low mute A | 44 G#1 | 44 G#1 | 1 | Default | – |
| Low mute B | 45 A1 | 45 A1 | 1 | Default | – |
| High mute A | 46 A#1 | 46 A#1 | 2 | Default | – |
| High mute B | 47 B1 | 47 B1 | 2 | Default | – |
| Low slap A | 48 C2 | 48 C2 | 1 | Default | – |
| Low slap B | 49 C#2 | 49 C#2 | 1 | Default | – |
| High slap A | 50 D2 | 50 D2 | 2 | Default | – |
| High slap B | 51 D#2 | 51 D#2 | 2 | Default | – |

## Sampler slices

**Openata Sampler**

Load Tin fragments, then change Parts from 4 to 16. The built-in Tin recording needs no external file. Each pad plays one sixteenth of that recording, left to right from the bottom row. For your own WAV, set OPENATA_SAMPLER_WAV to its absolute path before starting the host, then use Recording = Own sound on each instance. Use a supported file up to 32 MiB. A bad path can leave Own sound silent.

Mode = Slices · Recording = Tin · Cut by = Equal parts · Parts = 16 · First pad = 36 · Shuffle = 0% · Slice plays = Itself · On release = Play on · Choke = All

| Pad | Receive | Play | Choke | Preset | Override |
|---|---|---|---|---|---|
| Slice 01 | 36 C1 | 36 C1 | 1 | Tin fragments | – |
| Slice 02 | 37 C#1 | 37 C#1 | 1 | Tin fragments | – |
| Slice 03 | 38 D1 | 38 D1 | 1 | Tin fragments | – |
| Slice 04 | 39 D#1 | 39 D#1 | 1 | Tin fragments | – |
| Slice 05 | 40 E1 | 40 E1 | 1 | Tin fragments | – |
| Slice 06 | 41 F1 | 41 F1 | 1 | Tin fragments | – |
| Slice 07 | 42 F#1 | 42 F#1 | 1 | Tin fragments | – |
| Slice 08 | 43 G1 | 43 G1 | 1 | Tin fragments | – |
| Slice 09 | 44 G#1 | 44 G#1 | 1 | Tin fragments | – |
| Slice 10 | 45 A1 | 45 A1 | 1 | Tin fragments | – |
| Slice 11 | 46 A#1 | 46 A#1 | 1 | Tin fragments | – |
| Slice 12 | 47 B1 | 47 B1 | 1 | Tin fragments | – |
| Slice 13 | 48 C2 | 48 C2 | 1 | Tin fragments | – |
| Slice 14 | 49 C#2 | 49 C#2 | 1 | Tin fragments | – |
| Slice 15 | 50 D2 | 50 D2 | 1 | Tin fragments | – |
| Slice 16 | 51 D#2 | 51 D#2 | 1 | Tin fragments | – |

## FM drums

**Openata FM Bass & Drums**

Use one FM Bass & Drums instance per pad. Set Play in the Rack to the listed pitch. The preset sets the drum type. The shorter variants use the Length knob on the instrument. Try the three toms, then compare the short and long metal hits.

| Pad | Receive | Play | Choke | Preset | Override |
|---|---|---|---|---|---|
| Kick | 36 C1 | 31 G0 | – | Rubber mallet | – |
| Rim | 37 C#1 | 59 B2 | – | Dry rim | – |
| Snare | 38 D1 | 50 D2 | – | Loose wire | – |
| Zap | 39 D#1 | 54 F#2 | – | Loose spring | – |
| Snare high | 40 E1 | 55 G2 | – | Loose wire | Length = 180 ms |
| Tom low | 41 F1 | 38 D1 | – | Knock and ring | Length = 480 ms |
| Closed hat | 42 F#1 | 67 G3 | 1 | Folded foil | – |
| Tom mid | 43 G1 | 43 G1 | – | Knock and ring | Length = 390 ms |
| Pedal hat | 44 G#1 | 62 D3 | 1 | Folded foil | Length = 70 ms |
| Tom high | 45 A1 | 48 C2 | – | Knock and ring | Length = 330 ms |
| Open hat | 46 A#1 | 67 G3 | 1 | Open bronze | – |
| Zap high | 47 B1 | 66 F#3 | – | Loose spring | Length = 230 ms |
| Metal low | 48 C2 | 50 D2 | – | Iron tongue | Length = 700 ms |
| Metal long | 49 C#2 | 64 E3 | – | Iron tongue | – |
| Metal high | 50 D2 | 72 C4 | – | Iron tongue | Length = 460 ms |
| Metal ride | 51 D#2 | 57 A2 | – | Iron tongue | Length = 1100 ms |

## Drum Kit Lite

**Drum Kit Lite**

Use Outputs/max_for_live/Instruments/Drum Kit Lite.amxd in Live. Keep Drum on Whole Kit and set Play to the incoming note on every chain. This preserves the pedal hat, tight snare and six individual toms. Listen for rising pitches from Tom 1 to Tom 6.

Drum = Whole Kit · Kit = All Rounder (Songs)

| Pad | Receive | Play | Choke | Preset | Override |
|---|---|---|---|---|---|
| Kick | 36 C1 | 36 C1 | – | Default | – |
| Rim | 37 C#1 | 37 C#1 | – | Default | – |
| Snare | 38 D1 | 38 D1 | – | Default | – |
| Clap | 39 D#1 | 39 D#1 | – | Default | – |
| Tight snare | 40 E1 | 40 E1 | – | Default | – |
| Tom 1 | 41 F1 | 41 F1 | – | Default | – |
| Closed hat | 42 F#1 | 42 F#1 | 1 | Default | – |
| Tom 2 | 43 G1 | 43 G1 | – | Default | – |
| Pedal hat | 44 G#1 | 44 G#1 | 1 | Default | – |
| Tom 3 | 45 A1 | 45 A1 | – | Default | – |
| Open hat | 46 A#1 | 46 A#1 | 1 | Default | – |
| Tom 4 | 47 B1 | 47 B1 | – | Default | – |
| Tom 5 | 48 C2 | 48 C2 | – | Default | – |
| Crash | 49 C#2 | 49 C#2 | – | Default | – |
| Tom 6 | 50 D2 | 50 D2 | – | Default | – |
| Ride | 51 D#2 | 51 D#2 | – | Default | – |
