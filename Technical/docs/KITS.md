# Kits

<!-- Written by Technical/crates/ct-kits/examples/kits.rs from kits.json. Do not edit. -->

A kit is a set of presets, across several plugins, meant to be used together. Make one track per row, load the plugins from left to right, choose the named preset in each, and set the fader. Returns take sends from the other tracks; Master goes on the main track.

Faders and loudness come from playing simple test parts through each kit, not from listening. Kits marked "not measured yet" use instruments that are still being finished, so they have no fader positions yet.

## Start a track

### Four on the floor

Warm house: firm kick, woody bass and brass chords that duck with the beat. 124 bpm. Together -15.8 LUFS, peak -5.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Club kick → **Shear** Drum bus headroom | -12 dB | 1.7 ms | Every beat |
| Bass | **Nettle** Hollow square → **Pump** Bass under kick | -2 dB | 0.1 ms | Off the beat, one or two notes a bar |
| Chords | **Vesper** Evening brass → **Pump** House pump | -6 dB | 0.1 ms | Short stabs; press to push them |
| Keys | **Compass** Morning keys → **Orchard** Dotted lead | +0 dB | 0.0 ms | A few high notes, the echo does the rest |
| Room | **Clearing** Return track | -9 dB | 0.0 ms | Send chords and keys here |
| Master | **Ember** Mix bus glue → **Ceiling** Safety net | +0 dB | 11.8 ms |  |

### Warehouse at five

Hard techno: distorted kick, screaming line and metal in a huge room. 138 bpm. Together -12.8 LUFS, peak -2.7 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Techno tunnel | -9 dB | 0.0 ms | Every beat |
| Line | **Nettle** Warehouse → **Orchard** Gallop | -7 dB | 0.1 ms | Sixteenths on one or two notes; hit some harder |
| Metal | **Anvil** Struck sheet → **Places** Rain in a cathedral | +0 dB | 0.0 ms | One hit every other bar |
| Fog | **Mist** Low fog → **Sluice** Slow tide | -4 dB | 1.5 ms | One long low note; pressure lifts it |
| Master | **Shear** Before the limiter → **Ceiling** Safety net | +0 dB | 11.9 ms |  |

### Half-time weight

Sliding 808, a lazy yowling line and glass above it. 140 bpm. Together -14.4 LUFS, peak -4.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| 808 | **Thud** Drill slide → **Shear** 808 without buzz | -6 dB | 1.7 ms | Overlap notes to slide |
| Yowl | **Nettle** Slow yowl → **Sluice** Talking bass | +0 dB | 1.6 ms | Long notes, half time |
| Glass | **Sextet** Glass tower → **Clearing** Concert hall | -3 dB | 0.0 ms | Sparse, high up |
| Breath | **Vowel** Whisper → **Orchard** Backwards swell | -2 dB | 0.0 ms | Single words before a drop |
| Master | **Ember** Drums with teeth → **Ceiling** Safety net | +0 dB | 11.8 ms |  |

### Echo yard

Dub: round kick, deep bass and stabs that disappear into dark echoes. 72 bpm. Together -17.1 LUFS, peak -4.2 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Deep and round | -4 dB | 0.0 ms | On the third beat |
| Bass | **Nettle** Round weight → **Footing** Huge and slow | +0 dB | 0.1 ms | Leave gaps |
| Stab | **Compass** Brass steps → **Orchard** Dub chamber | -9 dB | 0.0 ms | On two and four; ride the echo's Feedback by hand |
| Keys | **Sextet** Ballad keys → **Spiral** Slow four | -2 dB | 0.0 ms | Answers to the stab |
| Spring | **Places** Surf spring | -15 dB | 0.0 ms | Send single hits, not whole parts |
| Master | **Reel** Soul seven-and-a-half → **Ceiling** Safety net | +0 dB | 13.4 ms |  |

### Dusty afternoon

Lo-fi: wooden kick, soft keys on an old tape and rain on the window. 82 bpm. Together -18.0 LUFS, peak -4.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Wood beater → **Keepsake** Dusty loop | +0 dB | 2.6 ms | Loose, a little late |
| Bass | **Nettle** Round weight → **Reel** Soul seven-and-a-half | +0 dB | 3.4 ms | Follow the kick |
| Keys | **Sextet** Ballad keys → **Tide** Suitcase keys → **Keepsake** Just a memory | -5 dB | 2.6 ms | Sevenths and ninths, played softly |
| Glass | **Mist** Glass keys → **Keepsake** Rain on the window | -6 dB | 2.6 ms | Three or four notes a bar |
| Master | **Reel** Master polish → **Ceiling** Safety net | +0 dB | 13.4 ms |  |

### Weather report

Ambient: strings, glass and a hum that melt into one another. 70 bpm. Together -13.2 LUFS, peak -1.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Strings | **Mist** Slow strings → **Lantern** Guitar halo | -5 dB | 0.0 ms | Two chords, very long |
| Sky | **Compass** Slow weather → **Stillness** Notes into pads | -9 dB | 85.3 ms | One chord every four bars |
| Glass | **Anvil** Glass harp → **Places** Slow bloom pad | +0 dB | 0.0 ms | Single notes; let each one end |
| Hum | **Vowel** Hum → **Clearing** Endless | -2 dB | 0.0 ms | The root, low |
| Master | **Contour** Mix bus polish → **Ceiling** Acoustic and wide | +0 dB | 10.1 ms |  |

### Night drive

Synthwave: dry kick, snapping bass, wide strings and a giant lead. 104 bpm. Together -19.9 LUFS, peak -5.8 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Tight and dry → **Places** Gated plate snare | +0 dB | 0.0 ms | One and three |
| Bass | **Vesper** Round bottom bass | -2 dB | 0.1 ms | Steady eighths |
| Strings | **Vesper** Wide open strings → **Sway** Slow poly chorus | -23 dB | 0.1 ms | A chord every bar |
| Lead | **Vesper** Solo of twelve → **Orchard** Dotted lead | -7 dB | 0.1 ms | A simple tune, pressure for vibrato |
| Master | **Squeeze** Mix glue → **Ceiling** Safety net | +0 dB | 10.2 ms |  |

### Lifting off

Trance: gated strings, short plucks and a path that turns chords into a pulse. 136 bpm. Together -18.7 LUFS, peak -6.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Club kick | -7 dB | 0.0 ms | Every beat |
| Strings | **Vesper** Wide open strings → **Tracer** Trance gate → **Pump** House pump | -16 dB | 1.8 ms | Hold chords, the gate plays the rhythm |
| Pluck | **Nettle** Dry pluck → **Orchard** Dotted lead | +0 dB | 0.1 ms | Sixteenths from the chord |
| Engine | **Compass** Sixteenth engine → **Breadth** Wide pad | -9 dB | 0.0 ms | Hold the same chords an octave up |
| Hall | **Clearing** Concert hall | -14 dB | 0.0 ms | Send plucks and strings |
| Master | **Press** Mix polish → **Ceiling** Safety net | +0 dB | 10.1 ms |  |

### Wood and skin

Mallets, frame drum and a kick with a beater: nothing sounds like a machine. 96 bpm. Together -17.8 LUFS, peak -3.5 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Wood beater | -7 dB | 0.0 ms | Sparse |
| Marimba | **Anvil** Rosewood → **Snap** Soften the pick | -13 dB | 2.1 ms | A two-bar pattern; press to make it sing |
| Frame drum | **Anvil** Frame drum → **Snap** Big room | +0 dB | 2.1 ms | Around the kick; pressure bends the pitch |
| Mallets | **Sextet** Wooden rain → **Orchard** Slapback | -4 dB | 0.0 ms | Fast patterns up high |
| Room | **Places** Drums in a wooden room | -12 dB | 0.0 ms | Everything, a little |
| Master | **Ember** Mix bus glue → **Ceiling** Acoustic and wide | +0 dB | 11.8 ms |  |

### Opening titles

Film: a dark floor, a choir in a hall and one bell. 60 bpm. Together -14.2 LUFS, peak -1.3 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Floor | **Mist** Low fog → **Ember** Iron low end | -4 dB | 1.7 ms | One note for the whole scene |
| Choir | **Vowel** Evening choir → **Clearing** Concert hall | -13 dB | 0.0 ms | Open fifths, then a third |
| Bell | **Anvil** Temple bell → **Places** Rain in a cathedral | -1 dB | 0.0 ms | Once every four bars |
| Horizon | **Sextet** Slow horizon → **Breadth** Wide pad | +0 dB | 0.0 ms | Enters late |
| Master | **Contour** Mix bus polish → **Ceiling** Acoustic and wide | +0 dB | 10.1 ms |  |

## Play it live

### Everything under the thumb

Four sounds that are silent until you press the pads: pressure is the volume. 90 bpm. Together -17.9 LUFS, peak -4.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Choir | **Compass** Pressed choir | -9 dB | 0.0 ms | Hold a chord and lean in |
| Swell | **Vesper** Rises under the hand | +0 dB | 0.1 ms | One finger, slow pressure |
| Voice | **Vowel** Finger swell | -2 dB | 0.0 ms | Like a singer taking breath |
| Bow | **Anvil** Played by pressure | -8 dB | 0.0 ms | Pressure is the bow |
| Hall | **Clearing** Swell between phrases | -9 dB | 0.0 ms | Send all four; the tail rises when you let go |

### Left hand, right hand

Split the pads: sliding bass on the left, brass that breathes on the right. 100 bpm. Together -16.5 LUFS, peak -3.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Bass | **Nettle** Rubber line → **Squeeze** Even bass | +0 dB | 0.2 ms | Left hand; overlap to slide |
| Brass | **Sextet** Brass from nothing → **Sway** Clean guitar shine | -2 dB | 0.0 ms | Right hand; pressure is the player's breath |
| Kick | **Thud** 808 bass | -6 dB | 0.0 ms | One pad, tuned to the root |
| Echo | **Orchard** Slapback | -13 dB | 0.0 ms | A little of the brass |

### Acid hour

One kick, one line and three filters to ride all night. 130 bpm. Together -16.4 LUFS, peak -1.7 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Club kick | -4 dB | 0.0 ms | Hold the pad and press for a roll |
| Line | **Nettle** Rubber line → **Sluice** Two peaks → **Orchard** Gallop | +0 dB | 1.6 ms | Loop two bars, then only turn knobs |
| Bleep | **Nettle** Whistle tip → **Scatter** Loose hats | -4 dB | 0.4 ms | A few notes a bar |
| Drop | **Places** Inhale | -12 dB | 0.0 ms | Throw single notes in before a change |

### Finger drums

Four pads that answer to pressure: roll the kick, bend the skin, sweep the tom. 120 bpm. Together -23.4 LUFS, peak -3.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Tight and dry → **Shear** Finger drumming | -11 dB | 0.1 ms | Press while holding: a roll in time |
| Tom | **Thud** Zap tom | -18 dB | 0.0 ms | Pressure and velocity change the fall |
| Skin | **Anvil** Frame drum | +0 dB | 0.0 ms | Press to bend the pitch |
| Sheet | **Anvil** Struck sheet | -8 dB | 0.0 ms | Accents |
| Room | **Clearing** Drum room | -14 dB | 0.0 ms | All pads, a little |

### Solo over keys

A talking lead over soft electric keys, light enough to play through. 88 bpm. Together -16.3 LUFS, peak -3.0 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Lead | **Vowel** Talking lead → **Orchard** Slapback | -10 dB | 0.0 ms | Slide a finger to change the vowel |
| Second lead | **Vesper** Tearing sync lead → **Ember** Vocal warmth | -6 dB | 1.8 ms | For the loud part |
| Keys | **Sextet** Ballad keys → **Sway** String machine | -5 dB | 0.0 ms | Left hand |
| Bass | **Nettle** Round weight | +0 dB | 0.1 ms | Or a loop |
| Hall | **Clearing** Vocal, close and clear | -13 dB | 0.0 ms | Both leads |

### Guitar rig

Gate, amp, chorus, echo and spring for a guitar plugged into the interface. 100 bpm. Together -23.6 LUFS, peak -11.9 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Guitar | **Latch** Amp hum → **Backline** Edge of breakup → **Sway** Clean guitar shine → **Orchard** Slapback → **Places** Surf spring | +0 dB | 2.6 ms | Play softer to clean up |

## Finish a mix

### Vocal, start to finish

Esses, ride, tone, compression and warmth in that order, with a plate and a short echo. 100 bpm. Together -20.0 LUFS, peak -4.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Vocal | **Hush** Lead vocal → **Ride** Lead vocal → **Contour** Vocal in a dense mix → **Squeeze** Vocal in a dense mix → **Ember** Vocal warmth | +0 dB | 4.8 ms | Set Ride first, by watching its line |
| Plate | **Clearing** Vocal, close and clear | -9 dB | 0.0 ms | About -14 dB of send |
| Echo | **Orchard** Dotted lead | -11 dB | 0.0 ms | Turn up at the ends of lines |

### Drums, start to finish

Gate, punch, tape and headroom for a drum bus, with a wooden room beside it. 110 bpm. Together -14.1 LUFS, peak -4.7 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Drums | **Latch** Tight drums → **Snap** Drum bus lift → **Squeeze** Drum punch → **Reel** Drum bus print → **Shear** Drum bus headroom | -8 dB | 8.2 ms | Skip the gate for programmed drums |
| Smash | **Squeeze** Room smash | -10 dB | 0.1 ms | Blend in until you miss it when it is off |
| Room | **Places** Drums in a wooden room | -11 dB | 0.0 ms | Snare and overheads |

### Low end in order

Kick and bass that share the floor: one gives way only while the other hits. 124 bpm. Together -16.0 LUFS, peak -3.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Kick | **Thud** Club kick → **Snap** Kick knock | -7 dB | 2.1 ms | Or your own kick: the chain after Thud stays the same |
| Bass | **Footing** Bass foundation → **Contour (sidechain: Kick)** Kick and bass room → **Squeeze** Even bass → **Ember** Bass that speaks | +0 dB | 1.8 ms | Check on small speakers |
| Bus | **Shear** Round and warm → **Plumb** Bass check | +0 dB | 1.7 ms | Plumb plays only the lows: switch it off after checking |

### Room for the voice

The band opens a gap exactly where the singer is, and nowhere else. 100 bpm. Together -19.7 LUFS, peak -1.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Vocal | **Hush** Lead vocal → **Squeeze** Vocal in a dense mix | -2 dB | 3.1 ms |  |
| Band | **Berth (sidechain: Vocal)** Room for the voice → **Breadth** Mix bus opener | +0 dB | 42.7 ms | Berth delays by about 43 ms: for mixing, not for playing |
| Master | **Squeeze** Mix glue → **Ceiling** Safety net | +0 dB | 10.2 ms |  |

### One singer, many

Backing voices from a single take: a second take, a pair in key and a choir far behind. 100 bpm. Together -18.7 LUFS, peak -1.8 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Lead | **Hush** Lead vocal → **Balm** Harsh vocal → **Squeeze** Vocal in a dense mix | -3 dB | 45.8 ms |  |
| Second take | **Twin** Second take → **Hush** Backing vocals tight | -3 dB | 3.0 ms | A copy of the lead |
| Pair | **Chorale** Backing pair → **Hush** Backing vocals tight | -2 dB | 29.7 ms | A copy of the lead; set Chorale's key |
| Far choir | **Twin** Small choir → **Stillness** Vocal halo | -14 dB | 85.3 ms | Send the pair |

### Loud enough

A mastering chain: tone, glue, tape, width, peaks and a meter that says when to stop. 120 bpm. Together -12.6 LUFS, peak -1.1 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Song | **Contour** Mix bus polish → **Squeeze** Mix glue → **Reel** Master polish → **Breadth** Mix bus opener → **Shear** Before the limiter → **Ceiling** Streaming master → **Plumb** Streaming master | +0 dB | 15.2 ms | Plumb last: aim at -14 LUFS, or stop sooner |

### Speaking desk

A clean, even voice for a podcast or a lecture, ending at -16 LUFS. 100 bpm. Together -14.7 LUFS, peak -1.5 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Voice | **Latch** Voice, room down → **Ride** Podcast voice → **Hush** Low voice and speech → **Ceiling** Podcast and speech → **Plumb** Podcast | +0 dB | 54.1 ms | Record first, then add the chain |

## Make it strange

### Drums grow a harp

A drum loop plucks strings, sheds insects and circles overhead. 100 bpm. Together -17.8 LUFS, peak -2.5 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Loop | **Sympathy** Drums in key → **Cloudbank** Insects | +0 dB | 0.0 ms | Set Sympathy's Root to your song |
| Glass | **Places** Tuned glass → **Whirl** Pad halo | -14 dB | 2.2 ms |  |

### Tape that forgot

Any loop at half speed, on a bad tape, with the floor sinking under it. 80 bpm. Together -22.1 LUFS, peak -5.5 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Loop | **Slowtime** Half-time bar → **Reel** Lost in the attic → **Keepsake** Melting postcard | +0 dB | 6.3 ms | Print it, then cut the best two bars |
| Undertow | **Lantern** Undertow | -8 dB | 0.0 ms | Send the last note of a phrase |
| Keel | **Keel** Bass bus → **Ceiling** Safety net | +0 dB | 10.1 ms |  |

### Talking machines

A voice becomes a robot, a chord and a crowd. 110 bpm. Together -18.5 LUFS, peak -4.7 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Robot | **Graft** Talking machine → **Orchard** Early sampler | +0 dB | 0.0 ms | Speak clearly, close to the microphone |
| Chord | **Graft** Minor choir → **Sway** String machine | -1 dB | 0.0 ms | The same recording |
| Monk | **Vowel** Robot monk → **Skew** Robot voice | -14 dB | 0.1 ms | Answers underneath |

### Everything climbs

A build that never arrives: four illusions of rising at once. 128 bpm. Together -17.9 LUFS, peak -6.5 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Horizon | **Sextet** Slow horizon → **Skew** Endless rise → **Spiral** Endless ascent | -5 dB | 0.1 ms | One chord, eight bars |
| Fifths | **Lantern** Rising fifths | -5 dB | 0.0 ms | Turn the send up slowly |
| Roll | **Thud** Club kick → **Scatter** Climbing roll | +0 dB | 0.3 ms | Every beat |
| Cut | **Sluice** Build and thin → **Ceiling** Safety net | +0 dB | 11.6 ms | Turn Morph through the build, back on the downbeat |

### Torn into pieces

One broken synthesiser and two effects that shuffle time and spectrum. 120 bpm. Together -27.7 LUFS, peak -10.8 dBFS with test parts.

| Track | Plugins and presets | Fader | Delay | How to use it |
|---|---|---|---|---|
| Machine | **Vesper** Out of service → **Scatter** Dice → **Sieve** Kaleidoscope | -12 dB | 21.8 ms | Two chords; press record and wait |
| Pebbles | **Compass** Broken radio → **Scatter** Pebbles | +0 dB | 0.3 ms | Anything |
| Cloud | **Cloudbank** Broken tape | -6 dB | 0.0 ms | Both, a lot |
