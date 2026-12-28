# Drum Kit Lite: what was chosen, and why

Nothing here has run in Max, in Live or on a Push. Everything below was measured in our own simulator or read in documentation.

## One device, two ways to play

**What Push does.** Push gives its drum layout (pads, 16 velocities, loop selector, drum step sequencer) only to a track with a Drum Rack. Any other instrument gets the melodic layouts. Sources: Ableton, Push 3 manual, <https://www.ableton.com/en/push/manual/>, "Drum Pad is only available on tracks that contain a Drum Rack" (read through a search engine; the site itself was not reachable from here), and `Inputs/research/10_legends_drums_samplers.md`, lines 218 to 228 and 331.

**So the menu Drum decides what the device is:**

| Way | Set-up | You get | You give up |
|---|---|---|---|
| **One drum per pad** (best on Push) | A Drum Rack, one Drum Kit Lite on each pad, Drum set to Kick, Snare and so on. The rack plays C3 into each pad, and C3 is the drum as the kit tunes it | The whole drum side of Push, a chain with volume and effects for each drum, touch for each drum | Closed Hat and Open Hat need the same Choke group in the rack. A kit is chosen on each pad, or with a macro mapped to all Kit menus. More load: one voice for each drum that sounds |
| **Whole kit in a rack** | A Drum Rack with one chain set to receive All Notes, holding one device on Whole Kit | Push shows the drum side, because the track has a Drum Rack; one device, the least load, hats choke by themselves | No names on the pads and no single chains. **Not tried: whether Push then lights the pads** |
| **Whole kit alone** | The device on an empty MIDI track, Drum on Whole Kit | The least work, any keyboard or clip | Push shows a melodic layout. Set it to Chromatic: in a scale the black keys, and with them the hats, are missing |

No Rack is delivered: we do not write Live's own files by hand. Build the rack once in Live and save it.

## One voice for eleven drums

Usually an instrument has one voice per note. Here one voice holds eleven blocks, one for each drum, and skips the blocks that are silent. Reasons: a silent kit costs nothing at all, a hat chokes because both hats are the same block, all drums share the metal cluster, the room and the clipper, and a chord costs only the drums it hits. The price is that notes cannot go to the voice as `poly~` sends them: of a chord in one instant only the last would arrive. So notes are written into sixteen numbered places in turn, and the running count tells the voice which are new. Pressure and slide have sixteen places of their own, so a stream of pressure can never push out a note.

The voice assigns History inside `if`. The guide advises against it for our other devices. Here it is the point: a skipped block must keep its state and cost nothing. **If a drum behaves strangely in real gen~, look there first.**

## Which key is which drum

35, 36 kick. 37 rim. 38 snare, 40 a tight one. 39 clap. 41, 43, 45, 47, 48, 50 toms. 42 closed, 44 pedal, 46 open hat. 49, 52, 55, 57 crash. 51, 59 ride, 53 its bell. 54 tambourine, 69, 70, 73, 74 shaker. 56, 67, 68 bells, 60 to 66 hand drums, 58, 75 to 77 wood, 80, 81 triangle. Every other key repeats the sixteen pads from 36, so no key is dead.

## What a finger does while a drum rings

Press To on Auto and Slide To on Place, the settings it starts with:

| Drum | Lean on the pad | Slide from the middle of the pad to either end |
|---|---|---|
| Kick | rings longer | shorter, more skin and beater |
| Snare | press roll, louder with pressure | thinner, more ring of the rim |
| Rim | keeps knocking | more wood |
| Clap | hands go on clapping | hands further apart |
| Toms | pitch goes up, to an octave | less body, more overtones, shorter |
| Closed and pedal hat | opens, if you lean in as you strike | closed opens, pedal gets deeper |
| Open hat | is damped | gets deeper and washier |
| Crash, ride, bell | swells | more bell |
| Percussion | pitch goes up | more overtones |
| Shaker, tambourine | goes on shaking | brighter |

The other choices of Press To do the same thing to every drum: Pitch, Damp, Swell (sounds on while you lean) and Ring (rings longer). Pressure below 0 turns the pitch down. It works with channel pressure, with pressure of single keys, and with MPE. **Pitch bend is ignored on purpose:** a finger that rocks on a pad would put every drum out of tune. The Roll of the plugin is left out, because Push has its own Repeat.

A controller that sends no slide always plays the middle. Slide is controller 74, so a knob that sends 74 moves the place too; set Slide to 0 if that is unwanted.

## Load

Counted while the code runs in our simulator, per sample: simple operations (arithmetic, comparison, memory) and slow ones (sine, exponential, power, root). The last column is the same code translated to C++, compiled with `-O2`, and timed on a busy shared computer. It is not gen~ and not a Push: compare the lines with each other only.

| | Simple | Slow | Time a sample |
|---|---|---|---|
| Thud M, one hit | 264 | 28 | 291 ns |
| One drum, room off | 242 to 373 | 2.4 to 2.6 | 67 ns (kick) |
| Kick with the room | 427 | 2.5 | 91 ns |
| A beat at 120 BPM, room on | 690 | 3.1 | 153 ns |
| All eleven drums at once, room on | 1543 | 5.1 | 260 to 500 ns |
| Silent, 0.8 s after the last sound | 0 | 0 | 0 |

At the instant of a hit one single sample costs about 1300 operations more, and up to 9500 for eleven drums.

## Balance

The drums stand to each other as in the plugin (loudness of one hit at velocity 102, within 2 dB). All kits play the same two bars equally loud: see the last tests.

## Check first in Live, the most risky first

1. Play a kick, a snare and a hat at exactly the same time from a clip. All three must sound. If one is missing, the numbered places do not work: `route`, `counter` or the order of `t b b l`.
2. Press a pad on Push. If nothing happens, look at what `midiparse` gives for pressure: we expect key, then value from its second outlet, and controller number, then value from its third. That order is from memory.
3. Choose another kit. All dials must move. Then Undo: Live may undo each dial alone.
4. Turn a dial by hand after choosing a kit, save, close, open. The dial must keep your value.
5. Put it on a pad of a Drum Rack, on a track with MPE on: pressure must reach the drum.
6. Wait five seconds, watch the processor meter fall, play again.
