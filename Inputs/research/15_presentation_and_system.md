# Presentation and systematisation

Research report 15, written 28 December 2026. Two questions: how should the suite show its sounds and controls, and how do few people and many agents keep 70 to 100 plugins and 45 devices consistent for years.

**Marks.** [read] = I read the source itself. [snippet] = I only saw a search result about it. [memory] = I know it but did not check. [measured] = I counted or saw it in this repository. [proposal] = my own suggestion, no source. Links are in section 7, by number.

Report 14 (Live integration) and report 16 (installers) were written at the same time. Where they went deeper I follow them and say so.

## 1. Conclusions

1. **Decide what makes a sound permanent before the first release.** Today a saved set finds each knob by its position in a list, no set records which version of a sound it was made with, and no set records the preset name [measured]. Nothing has been released, so all three can be fixed now for little. After release they cannot. This is the most valuable item here.
2. **Finding a sound is the weakest part of the product.** Of 1,689 presets in the banks, 889 (53 %) sit in groups that say how they work (Moving, Touch, Camera, Extreme), not what they are for. There are 747 different tags, 263 of them used once. There are no favourites, no filters, no "edited" mark, no preview [measured].
3. **The groups can mostly be repaired by script.** 727 of those 889 presets (82 %) already carry a tag that names a use [measured]. "Moving", "Touch" and "Camera" can be computed from the preset's own data and shown as small marks.
4. **The pictures are good; the layout around them is not finished.** One idea per plugin, real state, short captions that teach: keep all of it. The faults are shared and sit in one crate: uneven baselines, marks that touch headings, an empty right half, windows up to 802 points high, eight equal knobs with no first one, 26 instruments in one colour. One set of fixes in `ct-ui` repairs all 70 windows.
5. **Words drift because nothing checks them.** 637 different knob names, about 14 names for "leave the low end alone", two names for the built-in room, two for the output level, and several knobs without a unit [measured]. A word list with an automatic check costs little and helps people, Push, screen readers and agents alike.
6. **One catalogue file should feed everything.** The README says 41 effects, the roster 40, another document 63 plugins [measured]. Generate the counts, roster, manual, website, preset lists, issue forms and registry entries from the code.
7. **Show honestly how far each plugin has got.** Home Assistant grades every integration by a public list of rules [read 1]. We need the same with one extra rule at the top: a person has listened to it. By that measure all 70 are drafts today.
8. **No new sound plugin comes out of this field.** The most useful "new" things here are ordering, hearing and presenting what exists. More plugins before the first 70 have been heard in Live would make every problem above larger.
9. **"For Ableton Live 12 and 13" is too strong.** Live 13 is in public beta, with release expected in early 2027 [snippet 26]. Say "Live 12; the Live 13 beta is untested".

### What to build, in order

Value = how much musicians gain (10 is most). Effort = 10 is most. What gets much harder after a release comes first; the rest is ordered by value against effort.

| # | Build | Action | Value | Effort | When |
|---|---|---|---|---|---|
| 1 | Sound contract: fixed knob numbers, sound revision, preset name and edited mark in the saved set, reference renders | framework | 10 | 4 | Before release |
| 2 | Word list, macro order, units, automatic check | framework | 7 | 3 | Before release |
| 3 | One use for each of 1,689 presets, 67 fixed tags, permanent preset ids, renames | presets only | 9 | 3 | Before release |
| 4 | Preset browser: filters, favourites, keyboard, level-matched trying, own presets with notes | framework | 9 | 5 | First release |
| 5 | Layout pass in the shared window code, with a compact size | framework | 8 | 4 | First release |
| 6 | Catalogue file and everything generated from it | framework | 7 | 3 | First release |
| 7 | Quality grades and first listening round | framework | 9 | 5 | First release |
| 8 | Presets as files Live can see, Racks, one demo set per kit (with report 14) | presets only | 8 | 5 | First release, needs a person with Live |
| 9 | Project papers: contributing, agent rules, issue forms, changelog, roadmap, licences, signing | framework | 6 | 3 | First release |
| 10 | First ten minutes: start sound, one hint, "About this plugin" page | framework | 7 | 2 | First release |
| 11 | Presets and wording for the 45 Max devices | Max for Live device | 7 | 5 | First release |
| 12 | Sound previews from renders | framework | 7 | 4 | Second |
| 13 | Website and manual, generated | framework | 7 | 4 | Second |
| 14 | Yardstick: a blind comparison switch | extend plugin | 5 | 3 | Second |
| 15 | Keyboard and screen reader support | framework | 6 | 7 | Second |
| 16 | CLAP preset discovery for other hosts (report 14, item 12) | framework | 5 | 3 | Later |
| 17 | Version bridge between old and new plugins | framework | 4 | 4 | When first needed |
| 18 | NKS, similarity map, sound names or tags written by a model | skip | - | - | - |

**If only three things are done:** 1, 3 and 5. **The one thing no agent can do:** 7, listening.

## 2. What we have, seen frankly

I looked at 25 pictures at full size in both themes, all 70 dark pictures side by side, the Max for Live preview sheet, all 70 preset banks by script, and the code that saves state, numbers knobs and draws the window.

### 2.1 Good and worth protecting

- Each window has one drawing with one idea, recognisable even as a thumbnail, showing real settings and with handles you can drag.
- Captions teach. Sextet: "Each circle bends the one below it. The bottom row is what you hear."
- The arc that starts at the default and the small default mark are clear, and should stay.
- Every preset has a description and tags. The preset guide's rule "never a product, artist, song or company name" matches Steinberg's advice to sound designers [snippet 20].
- `guide`, a good paragraph for every plugin, exists. But people never see it: only agents do [measured].

### 2.2 Faults in the pictures

| Fault | Where seen | Change |
|---|---|---|
| Every dark picture says "Choose a preset" and has all knobs at default, so no arc shows and the plugin looks unloaded | All dark pictures | Open on a named sound called "Start"; take pictures with a good preset |
| Labels of choice buttons sit 6 points lower than knob labels, and have no value line, so each row looks uneven | All windows with choices | One baseline for all labels, one for all values |
| The default mark touches the section heading | Vesper, Clearing, Contour, Thud, Press, Drawbar, Tine, Vowel, Squeeze | 8 points of free space above each knob ring, or start the mark inside the ring |
| Right half empty, section lines end at random places | Hollow, Anvil, Squeeze, Plumb, Yardstick, Latch, Thud, Drawbar, Tracer | Fill rows: small sections share a row, columns line up over the full width |
| Too tall: 12 plugins 802 points, 22 plugins 680, 35 plugins 558 | Mostly instruments | Compact size of 420 points for effects (header 46, drawing 236, macros 108, foot 30) and 504 for instruments (plus the touch row, 84) |
| Touch settings at the very bottom, although pressure is a main reason to buy a Push | Instruments | Touch always in the same place, directly under the macros |
| All eight macros weigh the same; no clue where to start | All | The first macro is the drawing's main handle and has a thicker ring |
| Preset name competes with Undo, Redo, Agent, 100 % | All | Preset in the middle, larger; rare things in one menu |
| Light and dark theme hidden under "100%" | All | A menu named "View" |
| 26 instruments share one lime green | Instruments | A family word and a small sign, see 4.5 |
| Hint line is one line, long hints end in "…" | All; many hints have two sentences | Two lines, or the full text on hover |
| Pictures from different code versions: Tracer and Graft lack the Movement button | 2 of 70 | Take all pictures in one run |
| No picture of the preset list, the Movement page or the Agent menu | - | Add three pictures |
| Drawings without a key: Weather's curves, Vesper's two circles per voice, Places' three curves, Hollow | 4 seen | One caption line each, in the style of Sextet |

### 2.3 Faults in the wording

| Now | Problem | Better |
|---|---|---|
| "Choose a preset" | Looks unloaded | The name of the sound; after a turn, "Evening brass, edited" |
| Vesper, section "Level envelope" without attack and release | They are macros above | Add a line: "Attack and Release are in the row above" |
| Knob "Filter" in section "Filter", "Voices" in "Voices", "Speaker" in "Speaker" | Says nothing | Knob "Type" in "Filter", "How many" in "Voices", "Model" in "Speaker" |
| Contour has a section "Movement" and the header has a button "Movement" | Two different things | Call the section "Reacts to level" |
| Yardstick uses "A" for a reference and "A" for the comparison button | Two different things | References 1, 2, 3 |
| Sextet: ratio buttons all read "Voice" | Meaning "taken from the voice preset" | "As voice" |
| Contour macros "Low mid gain" and "High mid freq" nearly touch | Too long for the cell | "Low-mid dB", "High-mid Hz" |
| Max hint "Range 24 to 72 note" | Machine text | "C1 to C5" |
| "0.00 ms", "2.00 ms", "14.00 kHz" | False precision | Three digits in all: 0 ms, 2 ms, 14 kHz, 3.5:1 |
| Tine Pickup distance "1.40", Orbit Fall, Vowel Throat, Plumb Slope "4.50", Tolerance, Whirl rotor speeds, Drawbar Mic distance, Backline 0 to 10 knobs | No unit | mm, dB per octave, LU, rpm, m, %; Backline "5" |

### 2.4 Faults in the preset collections

| Measured | Number |
|---|---|
| Presets in the banks, plus essentials in the code | 1,689 + 587 = 2,276 |
| Group names | 61, from "Bass & leads" and "Leads & bass" to "Leads & keys", "Leads & plucks", "Leads & pads" |
| Presets grouped by mechanism | Moving 284, Extreme 213, Camera 207, Touch 185: 889 (53 %) |
| Different tags; used once; used ten times or more | 747; 263; 153 |
| Same tag twice, as one and many (bell and bells, pad and pads) | 22 pairs, plus lofi/lo-fi, hiphop/hip-hop, dnb/drum and bass |
| Names used in more than one plugin | 30 ("Conductor" three times) |
| Names that say what the sound is for | about 324 of 1,689 |
| Presets that need a camera program nobody has tried | 207 |

What this means for a player:

- **Looking for a pad in Vesper shows four.** The other pads are under Moving, Touch, Camera and Extreme.
- **One sound in eight is a camera sound** in the main list. Without a camera they are ordinary sounds with an odd name.
- **Next and previous** walk through all sounds, not those you filtered.
- **Poetic names are fine if the use is visible beside them.** The name should not have to carry both. Steinberg gives the same advice: do not repeat "bass" or "pad" in the name when the category says it [snippet 20].
- **"808" (21 times), "Suitcase keys" (Tide) and "Suitcase ballad" (Tine)** lean on product names. Use "Long boom", "Travelling keys", "Slow ballad". Whether "808" may stay as a hidden search word is the owner's decision. [Added 28 Dec 2026: TR-808 is a registered US mark for plug-in software, so my advice is no; see 9.4.]
- **Saving your own preset** keeps only a name, and saving over an old one gives no warning.

### 2.5 Faults in how sounds are kept

Read in the code, 28 December 2026:

| Fact | Why it matters |
|---|---|
| The number a host uses for a knob is its position in the list (`ct-plugin/src/main_thread.rs`, lines 196 and 222). A comment says new ones go at the end; no test checks it | CLAP: "Stable parameter identifier, it must never change" [read 5]. Steinberg: same meaning, same ID, else a new ID [snippet 23]. One insertion in the middle silently moves all automation |
| Choices are stored in automation by position too | A new filter type in the middle changes old songs. [CORRECTED 28 Dec 2026: in VST3, so in Live, **a new type at the end does too**. The wrapper sends position ÷ (entries - 1): third of four is 0.67, third of five is 0.5] |
| The saved state has `format`, `plugin`, `params`, `movement`, and no version of plugin or sound (`ct-core/src/def.rs`, line 109) | We could never tell which sets need the old sound |
| A knob missing from an old set gets today's default | A new knob whose default is not "no effect" changes every old set |
| Presets store only what differs from the default | Changing one default changes many presets, unnoticed |
| The preset name is not saved in the set | Reopening shows "Choose a preset". Check 10 in LIVE_CHECKLIST expects the same name and will fail |
| Kits find presets by name | A rename breaks a kit. The kit tool reports it, but player sets have no such help |
| Satchel has 64 knobs | The wrapper can add one more for preset choice; report 01 advises 63 or fewer |

## 3. How others do it

### 3.1 Keeping a sound the same

| Who | What they do | Lesson for us |
|---|---|---|
| Ableton, Live 12.4 | The rebuilt Erosion is a new device; sets saved earlier open "Erosion Legacy" [snippet 21] | The host we target already taught users this pattern. Copy it |
| Airwindows | Improvements get a new name (Density2, ToTape9); the old one stays, "The previous one's still there!" [read 6] | A small team can keep hundreds of effects alive if old code is frozen, not maintained |
| u-he | Warns that some presets may sound different after a performance update and advises finishing projects first; keeps the previous major version for old projects [snippet 12, 13] | Even careful makers get caught. Say it in the notes |
| VCV Rack | A module's slug may never change; deprecated modules are hidden and say "Replaced by ..." [snippet 11] | Hide, never delete |
| Ableton's rules for Max devices | Live finds stored knobs by their Long Name, so never change it; publish big changes under a new file name [read 4] | Our 45 devices need a name lock too |
| CLAP (draft) and VST3 3.7.11 | A plugin can translate state and automation from another plugin [read 5, 7] | Later, for "Replaced by" with one click |
| Audio tests in Rust | Stored reference renders, renewed only by a flag, with a reason in the pull request [snippet 24] | Do the same |

### 3.2 Finding a sound

| Source | Finding | Lesson |
|---|---|---|
| LoopLens, 16 people, 2026 [read 8] | Experts used about 0.97 filters per search, novices 0.10 (medians; nine and seven people, all from one company, so a hint and not a law). Novices lacked the words and simply played many sounds; experts placed their first sound after 39 s, novices after 243 s. Most still judged by ear | Offer both: filters, and very fast trying in a row |
| Same study | Some people bookmarked candidates first and chose later; the authors suggest an "already heard" mark | Favourites, and a small dot on sounds already tried |
| SocialEQ, 481 people, 324 words [read 9; a search on 28 Dec 2026 confirmed 324 words in 731 sessions, not the 481] | Agreement was highest for "tinny"; "warm" came tenth, and the authors class it as agreed within groups but not between them | Do not build the browser on "warm". Use measured qualities first, mood words second |
| Audealize, 432 non-experts [snippet 10] | Preferred a map of words to classic controls | Words matter to beginners |
| u-he forum thread, 2017 [snippet 14] | Top level should say what a sound is for, the next level how it sounds; users disliked the same word in two lists and wanted Brass, Strings, Plucks and FX at the top | One use, then character. No word in two lists |
| Serum 2 [snippet 15] | Play buttons in the list; the standard phrase gets monotonous, so authors can attach their own | One phrase per use, not one for all |
| Airwindows Consolidated [read in report 14] | Opens on a "Recommended" collection, because 350 effects are too many | Show the graded plugins first, the rest on request |
| Valhalla [snippet 16] | Few knobs, hints drawn as part of the design, presets of a reverb ordered by length | Effects may order by their main quality |
| Arturia Pigments 7 [snippet 17] | In-app lessons and a play view that shows what a preset does (maker's claims, not tests) | A short lesson in the window is now expected |
| FXplorer map, 2026 [read 18] | A prototype; no user test reported | Not a reason to build a map now |
| Live 12.1 and later [snippet 25] | Tags VST3 plugins from their own data; own tags; filters also on Push 2 and 3 | Set our plugin categories correctly; ship files in well-named folders |
| Push [snippet 27] | VST3 presets do not show; saving Racks works; one user calls doing it by hand tedious | Ship the Racks |
| Live 13 beta [snippet 26] | Presets can be swapped from the device chain, third-party plugins included | Test early: this could become our main browser |

### 3.3 Keeping a large collection alive

| Who | What they do | Lesson |
|---|---|---|
| Home Assistant [read 1] | Bronze to Platinum; each step is a fixed list of rules; each integration keeps a small file saying done, exempt with reason, or to do; it falls back to Bronze when nobody looks after it | Our quality file, see 4.7 |
| Airwindows [read 6] | One text file describes every effect, sorted into categories **by how good they are**; other programs build menus and help from it | One source, many uses. Order by quality, not alphabet |
| Ableton guidelines [read 4] | Presets or a demo set, a considered start sound, Info Text for each knob, consistent names, recall tested | Our Max devices miss the first two |
| LLVM [read 2] | AI help is allowed; a person must read, understand and answer for it; the golden rule is that a contribution must be worth more than the time to review it | Our agent rules, see 4.8 |
| Open Audio Stack [read 3] | A registry with one file per plugin version: hash, picture, short sound sample, checked automatically | A place to be found, fed from our catalogue |
| Keep a Changelog, Semantic Versioning [read 19] | Notes for humans, not commit lists; before 1.0.0 anything may change | Say plainly that 0.x may change sounds; from 1.0.0 it may not |
| Diátaxis [snippet 22] | Four kinds of page: lesson, how-to, reference, explanation | Structure of the manual |
| Accessibility review, 54 papers [read 28] | Little research on blind and low-vision musicians, and very little tested in real life | Ask real players; do not assume |

## 4. Briefs

### 4.1 Sound contract (value 10, effort 4, before release)

**Saved state, format 2** [proposal]

```json
{"format": 2, "plugin": "vesper", "made_with": "0.3.0", "sound": 1,
 "preset": {"id": "vesper/evening-brass", "name": "Evening brass", "edited": true},
 "params": {"cutoff": 900.0}, "movement": {}}
```

| Part | Rule | Check |
|---|---|---|
| Knob numbers | Numbers as report 14 proposes: 1000 for the first macro, then steps of 10. `ids.lock` in each plugin folder records number, id, range, curve, unit and choices. Numbers are never reused | A test fails if a locked line changes or disappears |
| Choices | [CORRECTED 28 Dec 2026] After 1.0.0 the *number* of entries is locked too. Before release, give every list that may grow a few spare entries, hidden in the window and shown as "reserved", which sound like the default. Later a new type takes a spare place. If no place is left, add a new knob. "New ones at the end" protects saved sets and CLAP, but not VST3 automation in Live | Same test, and it also fails when the number of entries changes |
| Sound revision | A whole number per plugin. It goes up when a reference render changes beyond the limits below, and never for a fix of clicks, silence, broken numbers or overload | Render test |
| Old sets | Open with their old revision and show one line: "Made with an earlier sound. Compare / Update". Undo brings it back | One saved set per released revision stays in the tests for good |
| Limits | At most two revisions inside one plugin. A larger change becomes a new plugin; the old one is hidden from lists but still loads, with "Replaced by ..." | Catalogue field `replaced_by` |
| New knobs | Need `for_older_sets`, the value that leaves the sound unchanged | A test loads an old set and compares |
| Changed defaults | Forbidden after 1.0.0 | Lock file |
| Presets | A permanent id such as `vesper/evening-brass`; the name may change, old names stay as aliases | No id may vanish |

**Reference renders** [proposal, limits to be tuned on real data]

- Input: a fixed phrase per use, 4 s, 48 kHz, fixed random start, movement in time at 120 bpm. All 2,276 sounds make 2.5 hours of audio. Run the changed plugins on each pull request and all of them each night.
- Same machine and compiler: difference below -90 dBFS.
- Other systems: loudness within 0.1 LU, each third-octave band within 0.5 dB, length and stereo width within 2 %. Sound that is random by design is compared by averages.
- Store the measurements for all sounds and the audio only for a few per plugin, so the repository stays small.
- A changed reference needs a written reason, a listening note by a person, and a line under "Sounds that changed".

I found no source for good limits between processors; these numbers are a starting point.

### 4.2 Words and order (value 7, effort 3, before release)

Players learn positions on Push, and Live may sort its automation list by number (report 14). So settle order and words together, now.

**Two names per knob.** The window shows a short label under a section heading: "Attack" in "Filter". Live, Push, agents and screen readers do not see the heading, so they need a full name: "Filter attack", "Output level". Report 14 counted 120 bare names in 36 plugins. The table gives window labels.

| Idea | Use this | Replaces |
|---|---|---|
| Last level in the chain | Level (dB) | Output, Trim, Gain, Volume; also in the Max devices |
| Dry against wet | Mix (%) | - |
| Built-in reverb of an instrument | Space, Space length | Room, Room time, Space decay |
| Microphone in a real room | Room | keep only where a microphone is modelled |
| Low end passes untouched | Keep below (Hz) | Clean below, Sub below, Guard below, Low bypass, Low guard, Keep bass, Low floor |
| Low end becomes mono | Mono below (Hz) | - |
| Detector ignores lows | Ignore below (Hz) | Key low cut, Mute below |
| What the effect reacts to | Listens to | Reacts to, Input is |
| Looking ahead | Look ahead (ms) | lookahead |
| Filter frequency | Cutoff (Hz) | - |
| One knob from dark to bright | Tone (%) | Tilt, Colour, Brilliance |
| How bright the source itself is | Brightness (%) | - |
| Small random timing and level | Humanise (%) | Human, Looseness, Scatter |
| Slow tuning wander | Drift (%) | - |
| How far pressure or slide reaches | Press depth, Slide depth | as now, good |

Rules for the check (`words.toml`, run in CI): sentence case; at most 16 characters, for both names; no full name twice in a plugin; a knob is never named like its section; every number has a unit or is a percentage; three significant digits; section names from one list of about 25 instead of 111; any new word needs one line of reason. Drawbar's "Brilliance" and Rosin's "Bow speed" may stay: names from the real instrument are exceptions, written down in the same file.

**Order of the eight macros:** 1 is the drawing's main handle. 2 to 6 follow the signal. In effects 7 is the main time or tone and 8 is Mix. In instruments 7 is the main motion and 8 is Space. Touch comes straight after, so that it opens the second page on Push and sits under the macros in the window. Today the last macro is Mix in 29 plugins, and among the 29 instruments it is Space or Room in 10, Level in 8, and something else in 11.

### 4.3 Uses, marks and tags (value 9, effort 3, before release)

**One use per preset, from one list of 15:** Bass, Leads, Pads, Keys, Plucks, Bells & mallets, Strings, Brass & winds, Voices, Drones & textures, Drums, Guitar, Mix bus, Repair, Transitions. A plugin shows only the uses it has.

**Marks computed from the preset, never typed:** moves (has movement routes), touch (pressure or slide does something), camera (uses a camera source), sidechain. "Extreme" becomes a tag.

**Tags, 67, in four lists:**

| List | Words |
|---|---|
| Measured by our preset tool, then confirmed by ear | bright, dark, thin, deep, wide, mono, short, long, soft start, hard start, still, moving, noisy, tonal |
| Character, chosen by a person | warm, clean, gritty, harsh, hollow, metallic, glassy, airy, breathy, woody, resonant, detuned, worn, gentle, heavy, tense, calm, playful, strange, extreme |
| Motion | in time, swell, pulse, gate, evolving, random, vibrato, tremolo, slide, riser |
| Style | ambient, breaks, cinematic, classical, disco, drum and bass, dub, electro, experimental, folk, funk, garage, hip-hop, house, industrial, jazz, lo-fi, pop, rock, soul, techno, trance, trap |

**How:** a script proposes the use (727 of 889 have a tag that decides it) and maps old tags by a table of synonyms that search also uses, so "bells" and "dnb" still find something. A person or reviewing agent decides the remaining 162 and samples the rest. Then rename the 30 repeated names and the product words, and update `kits.json` in the same change.

**Fewer is better.** After the first listening round, order every list by rating and drop sounds nobody would choose. A bank of 12 loved sounds beats 30 filled places. Until the camera program works, camera sounds appear only when it is running or the mark is chosen.

### 4.4 Preset browser (value 9, effort 5)

```
+----------------------------------------------------------------------+
| Search [ dark bass            ]  12 of 41     Favourites  Mine  Clear |
| Use         Character                              Marks              |
| All      41 (dark) (deep) warm  gritty  short ...  moves touch        |
| Bass     12 +--------------------------------------------------------+|
| Leads     8 | * Low lantern      dark, short     moves               ||
| Pads      9 |   Cellar step      deep, gritty    touch    . heard    ||
| Keys      5 |   Slow engine      warm, long                          ||
| Drones    4 |                                                        ||
| Drums     3 +--------------------------------------------------------+|
| Low lantern: round bass that closes when you let go. Press for growl. |
| [ ] Same loudness while trying        Save as...    Keep    Go back   |
+----------------------------------------------------------------------+
```

- **A page, not a small pop-up.** 768 wide, in place of everything below the macros; in the compact size it opens below them and closes again. The drawing and the eight macros stay visible, so you see what a sound does.
- **Keys:** up and down try the next sound, Enter keeps, Escape restores exactly the sound you had, F marks a favourite, typing searches.
- **Next and previous** in the header stay inside the filter; the header shows it: "Bass 3 of 12".
- **Same loudness:** offset per preset from the loudness we already measure, limited to 12 dB, removed when the sound is kept. Effects need the real input, so the offset there follows measured loudness before and after.
- **While playing:** no click when changing sounds. Held notes keep sounding until released where the engine allows.
- **Own presets:** name, use, tags, note, author optional; ask before replacing; stored as one readable file each; import and export by dragging.
- **Favourites** live in one user file by preset id, shared by all copies and versions of the plugin.
- **Targets:** list opens in under 100 ms, a new sound is ready in under 50 ms, any sound in the suite reachable in three actions, everything possible without a mouse.

### 4.5 Layout pass (value 8, effort 4)

| Part | Specification, in points at 100 % |
|---|---|
| Header, 46 | Left: sign, name, family word. Middle, at least 300 wide: previous, preset name at 15, "edited", favourite, next. Right: A and B as two buttons, Movement, Undo, Redo, menu. Agent shows only when access is switched on; otherwise it is in the menu |
| Drawing, 236 | Unchanged. One caption line of at most 70 characters. Same text size for all captions |
| Macros, 108 | First macro ring 1.5 times as thick. All names on one line, all values on one line, buttons too |
| Touch strip, 84, instruments only | Always here: Press to, Press depth, Slide to, Slide depth |
| Sections | A grid of nine columns of 76. Sections start on a column. Two or three small ones share a row. Lines end where the section ends |
| Foot, 30, or 44 with two lines | Hint in full; at rest the plugin's own sentence |
| Compact size, 420; instruments 504 | Header, drawing, macros, touch strip, foot. "More" opens the rest; the choice is remembered per plugin. With one row of sections open an instrument is 608 high |
| Order of sections | Source, Shape, Filter, Movement in the sound, Space, Output |

Checks for every plugin in both themes: no two texts overlap; labels in one row differ by less than 0.5 points in height; no window above 620 points at first opening; at least 70 % of each row used or centred; smallest text 11 points. The first two can run on the drawing commands without any picture.

**Family sign and word** in the header, so that nobody depends on colour:

| Word | Instruments |
|---|---|
| Analogue | Vesper, Nettle, Hollow, Bend, Thicket, Hearth |
| Digital | Sextet, Compass, Loom, Orbit, Mosaic, Pixel, Satchel, Partials |
| Keys and struck | Tine, Drawbar, Anvil, Bowl |
| Strings, winds and voice | Rosin, Reed, Zither, Tether, Vowel, Wand |
| Texture | Mist, Weather |
| Drums | Palm, Rudiment, Thud |

Colour stays one per family as now; five signs separate the 26 lime instruments.

**Pictures:** one command makes all of them with a named preset, a held chord or a drum loop playing, both themes, and also compact size, preset list, Movement page. The file records the commit. CI fails if some pictures are older than the shared window code.

### 4.6 First ten minutes (value 7, effort 2)

- **Start sound.** Loading a plugin gives a named sound that shows what it is for, plays well on one key and on a chord, reacts to pressure, and is no louder than the others. For effects: clearly audible, never destructive. Ableton asks Max device authors to consider exactly this [read 4].
- **One hint, once,** at the bottom of the drawing: "Start with Cutoff, the first knob. Hover over anything to see what it does." It disappears after the first turned knob and never returns. No tour.
- **"About this plugin"** in the menu: the guide text that already exists, what pressure and slide do, three sounds to try, what it is not good at, its grade, version and sound revision, link to the manual page.
- **Test:** five players who have never seen the suite load one instrument. Goal: a sound they want to keep within three minutes, without help, for four of five.

### 4.7 Catalogue and grades (catalogue 7/3, grades 9/5)

`catalogue.json` is generated from the code; nobody edits it. `ct-suite/examples/list.rs` and the Max `index.json` are most of the way there.

| Field | From | Used by |
|---|---|---|
| Name, slug, sentence, guide, family word, latency, knobs with ids and units, sound revision | Plugin code | Manual, website, agents, README counts |
| Presets with id, use, tags, marks, measurements | `presets.json` and the preset tool | Browser, website, Live tags, previews |
| Kits | `kits.json` | Demo sets, KITS.md |
| Grade, keeper, tested hosts, listening notes, known faults | `quality.yaml`, written by people | Website, "About" page, release notes |
| Replaced by, first version, hidden | Plugin code | Lists, manual |
| Pictures, sound samples | Build | Website, Open Audio Stack entry |

Rule: any number or list in a document comes from this file. CI builds it and fails when the committed text differs, as it already does for the Max devices.

**Grades** [proposal, after the model of read 1]

| Grade | Every rule must be met | Checked by |
|---|---|---|
| Draft | Builds, passes the test battery | Machine. All 70 are here today |
| Bronze | Ids locked, words checked, layout checked, presets with uses, reference renders, manual page | Machine and one reviewer |
| Silver | Opened in Live on macOS and Windows: save, reopen, automation, freeze; knobs right on Push; processor load noted; no open serious fault | A person with Live |
| Gold | Heard by at least five musicians, weak sounds removed, Racks and a demo set, preset previews, keyboard use | People |

Only Bronze and above go into a normal release; drafts go into a separate download named "Drafts". A plugin drops one grade when a serious fault stays open for two releases. The website shows the grade beside every name. My estimate of what earns trust: fifteen Silver plugins are worth more than seventy drafts.

### 4.8 Project rules (value 6, effort 3)

| Paper | Content in one line |
|---|---|
| CONTRIBUTING | Three doors: report how it sounds, send a preset, change code. The first two need no programming |
| AGENTS.md in the root | Short: read PLUGIN_GUIDE and PRESET_GUIDE, use the fixed words, never touch lock files or reference renders without a stated reason, what to run |
| Rule for work by agents | A named person has read it, can explain it, and answers for it. Each contribution is worth more than its review [read 2]. Commits say that a tool helped. No agent merges, releases or raises a grade |
| GOVERNANCE | One maintainer decides; each plugin has a keeper or is marked "no keeper"; sound changes need one listener who did not write them |
| Issue forms | "It sounds wrong or different" (plugin, versions before and after, preset, short audio), "It crashed", "A preset to share", "I wish". Plugin list from the catalogue |
| CHANGELOG | For people. Sections: New, Better, Fixed, **Sounds that changed**, Replaced |
| ROADMAP | Now, next, later, and "not planned", with reasons |
| Names | One plain English word, not a product or maker, searched for clashes among plugins, never reused. Old names stay reserved |
| Licences | Code as now. Presets, kits, Racks and demo sets CC0, so that nobody fears using them in a song. Contributors confirm that a preset is their own work and not copied from any product |
| Third-party notices | A generated list of all linked libraries with their licence texts in every download; `cargo about generate` makes it [read 29], `cargo deny` blocks unwanted licences [snippet 30] |
| Release | Tag, build, all tests, grades, notes, signature. No fixed calendar until the first release is out |

**Versions.** One suite version for all plugins, because they ship in one file. The sound revision is per plugin and is the number that matters to a musician. From 1.0.0: third number for fixes, second for new things, first only if old sets could not open, which should never happen.

**Trust in downloads.**

- Pin build actions by full commit, not by `@v7`. GitHub's proof of origin is available in public repositories for all plans [read 31], and `gh attestation verify` checks it [snippet 32].
- Windows: SignPath Foundation signs open-source projects for free. The certificate then names SignPath Foundation as publisher, and it asks for two-factor sign-in, a person approving each release and a written policy [snippet 33]. Report 16 adds that the project must already have a release, so the first one will be unsigned.
- macOS: a Developer ID costs 99 US dollars a year [snippet 34]. That is the owner's decision; without it people meet a warning.
- Identical builds: aim for them on Linux only. A test in Rust's own source notes that programs are not reproducible on other systems [snippet 35]. Elsewhere rely on the proof of origin.

**Deprecation.** Never delete a plugin or preset. Hide it, say what replaces it, keep it loading, keep one old set in the tests. A one-click bridge can come later through CLAP's draft converter or VST3's `IRemapParamID` [read 5, 7]; whether Live asks for either is unknown.

### 4.9 Presets in Live, Racks, tags and demo sets (value 8, effort 5)

Report 14 covers the formats: `.vstpreset` files can be written without Live, and permissively licensed examples write Racks too. What this field adds is order and content.

- **Folders carry the meaning:** Common Tone / Vesper / Pads / Evening brass. The 15 uses therefore pay off twice, in our browser and in Live's. Do 4.3 before writing any files.
- **Racks:** for each instrument one per use (three to six), knobs named as in the window, chain with the space it needs. For effects two or three.
- **Live tags:** nice, not certain. According to Ableton's help, tags belong to a folder and the whole folder must move together [snippet 36]. Neither report found a supported way to ship them.
- **Demo sets:** one per kit, starting with six of the 28. Each has eight bars, clips that fire on their own, one note per track saying what to turn, and at least one track that needs pressure. Written from scratch, CC0.
- **A person must open every one in Live** before it ships, listen, and check it on Push.

### 4.10 Max for Live devices (value 7, effort 5)

- No device has presets today [measured]. Give each at least six with uses; Ableton's checklist expects a collection [read 4].
- Lock Long Names in a file, checked in CI, as for knob numbers.
- Same words and sentence case as the plugins: "Read as", not "Read As"; "Level", not "Output".
- Show notes as C1, not 24. At most two pages per device; now up to four.
- Same grade list. None has been opened in Max, so all are drafts.

### 4.11 Sound previews (value 7, effort 4)

- One phrase per use, written by us: two bars of bass, one held chord that is pressed after two seconds for touch pads, a bar of drums for drum effects, a spoken line and a sung line for vocals, a mix loop for bus effects. Effects are given as before and after at equal loudness.
- 8 s at 96 kbit/s is 96 kB. All 2,276 make about 218 MB, the 587 essentials 56 MB. So: essentials on the website first, nothing inside the plugin file. In the window the plugin itself can play the phrase.
- The same files serve the website, the listening test and the Open Audio Stack entry.

### 4.12 Website and manual (value 7, effort 4)

- **Home:** one sentence, one demo set playing, a plain line about what works and what does not, download. No numbers of plugins as a boast.
- **Browse sounds, not plugins:** the same 15 uses and tags, each with a play button, then "made with Vesper".
- **Plugin page from the catalogue:** picture with numbered parts, three sounds, the eight macros in a table, what pressure does, "Reach for it when", "Take another one when", known limits, grade, sound history.
- **Four kinds of page** as in Diátaxis [snippet 22]: a first lesson (make one kit in Live), short how-tos (sidechain to the kick, play with pressure), reference (generated), background (how it works, sources).
- Usable by keyboard, text for every picture, works without scripts, no tracking.

### 4.13 Listening tests (part of the grades)

| Question | Method | Size |
|---|---|---|
| Is this sound worth keeping? | One listener at a time, own headphones, equal loudness, keep / maybe / drop and one word why | Five musicians per plugin |
| Which of several versions is better? | Pairs, blind, order mixed. A Swiss tournament needs about log2(n) + 2 rounds [read 37]: 8 versions take 20 comparisons instead of 28, 16 take 48 instead of 120 | Five to ten people |
| Does new sound differ from old? | Guess which of two is the old one | For someone who is right 90 % of the time 11 trials are enough (9 correct), at 80 % 18 (13), at 75 % 28 (19), at 70 % 42 (27). My calculation: one-sided, 5 % error, at least 80 % power. [Recalculated 28 Dec 2026: right, and on the safe side. The smallest numbers that reach the same are 8 (7), 18 (13), 23 (16) and 37 (24)] |
| Claim about quality in public | ITU method for medium (BS.1534) or small (BS.1116) differences, with hidden reference [snippet 38] | Trained listeners |

- **Equal loudness always**, by measured LUFS within 0.2 LU [proposal]; the claim that louder wins is common, but I found only sellers of tools saying it, no study.
- **Tests over the internet:** checks during and after the test (hidden original, trap questions, order of anchors) brought results close to the laboratory; a test beforehand did not help. Plan for three to five times as many people as you need [read 39].
- **Tool:** a small static page of our own. webMUSHRA has its own licence, not MIT, so read it before use [read 40]. It grants no patent licence and says that one may be needed [read, 28 Dec 2026].
- **Never claim more than was done:** "five people kept these 14 of 24 sounds" is a good sentence for a manual.

### 4.14 Yardstick, blind switch (value 5, effort 3)

The only change to a plugin I suggest. Yardstick already plays the mix, a captured reference or a sidechain at equal loudness and lacks only the blind part [measured].

- **Signal path:** as now. New switch "Blind": X is Mix or Reference at random, matched to 0.1 LU, changed with a 20 ms crossfade. Buttons "X", "Other", "I prefer this", "Which is the mix?".
- **Shows:** nothing but a waveform and trial count while blind, all curves hidden; then "12 of 16 right: you hear a difference". At 16 trials 12 are needed for less than 5 % chance (my calculation); below that it says "not certain yet".
- **Targets:** level difference under 0.1 LU, no click above -80 dBFS at the change, no hint from the drawing, delay or processor meter.
- **Macros** unchanged; blind mode sits in the drawing. Pressure and slide do not apply to an effect.
- **Export safety:** leaving the window or starting an export returns to the mix.

### 4.15 Access for everyone (value 6, effort 7)

- **Works at once:** good names, units and value texts, because hosts and helper programs read exactly those. So 4.2 is also the first access step.
- Live 12 supports VoiceOver, NVDA, Narrator and JAWS; third-party plugins are a known weak point [snippet 41].
- **Then:** all controls by keyboard with visible focus; then real screen reader support, which our window library does not give inside a plugin today (report 07).
- Ask two or three blind producers before building, and pay attention to what they already use.

## 5. What not to do

| Idea | Why not |
|---|---|
| Native Kontrol Standard (NKS) | The specification is not public and it serves other hardware than Push [snippet 42] |
| Map of similar sounds | Interesting, but the newest prototype reports no user test [read 18]. Fifteen uses and good tags first |
| Names or mood tags written by a model without listening | We would describe sounds nobody has heard |
| A guided tour of the window | A start sound and one hint do more |
| Skins, wood, screws | The drawings are our identity |
| Separate download per plugin | Seventy installers, seventy versions |
| More plugins first | Each adds about 25 sounds, 20 knobs, a manual page and two pictures to a queue that no human has started |

**Patents.** I did not search patents for browsers, previews or comparison switches. Filters, favourites and blind comparison are old and common [memory], but this is no legal clearance.

## 6. Suggested first steps

1. Lock files, state format 2, preset ids (4.1).
2. Word list, macro order, uses and tags, renames, kits updated, all in one agreed change (4.2, 4.3).
3. Layout pass and start sounds, then all pictures in one run (4.5, 4.6).
4. Catalogue and grades; correct the README, including the line about Live 13 (4.7).
5. A person opens fifteen plugins in Live on both systems and listens. Choose those fifteen first: they set the priority for everything else.
6. Browser (4.4), Racks and six demo sets (4.9), project papers (4.8). First public release with those fifteen, the rest as "Drafts".

## 7. Sources

Read in full or in the parts that matter:

1. Home Assistant, integration quality scale: https://github.com/home-assistant/developers.home-assistant/blob/master/docs/core/integration-quality-scale/index.md
2. LLVM, AI tool policy: https://github.com/llvm/llvm-project/blob/main/llvm/docs/AIToolPolicy.md
3. Open Audio Stack registry: https://github.com/open-audio-stack/open-audio-stack-registry
4. Ableton, Max for Live production guidelines: https://github.com/Ableton/maxdevtools/blob/main/m4l-production-guidelines/m4l-production-guidelines.md
5. CLAP headers `params.h`, `state-context.h`, `preset-discovery.h`, draft `plugin-state-converter.h` (MIT): https://github.com/free-audio/clap
6. Airwindows, Airwindopedia (MIT): https://github.com/airwindows/airwindows/blob/master/Airwindopedia.txt
7. Steinberg, `ivstremapparamid.h`: https://github.com/steinbergmedia/vst3_pluginterfaces/blob/master/vst/ivstremapparamid.h
8. LoopLens, 2026: https://arxiv.org/abs/2603.08571
9. SocialEQ, ISMIR 2013: https://archives.ismir.net/ismir2013/paper/000173.pdf
18. FXplorer, NIME 2026: https://arxiv.org/abs/2606.08286
19. Semantic Versioning: https://github.com/semver/semver ; Keep a Changelog: https://github.com/olivierlacan/keep-a-changelog
28. Zhang and others, music technology for blind and low-vision people, 2025 (parts): https://arxiv.org/abs/2508.00929
29. cargo-about: https://github.com/EmbarkStudios/cargo-about
31. GitHub, attest-build-provenance: https://github.com/actions/attest-build-provenance
37. Webb and Picinali, pairwise comparison procedures, 2025 (simulation, not real listeners): https://arxiv.org/abs/2508.17840
39. Treffehn and others, screening in crowdsourced listening tests, 2026 (speech codecs, not music): https://arxiv.org/abs/2606.28114
40. webMUSHRA: https://github.com/audiolabs/webMUSHRA

Seen only as search results:

10. Audealize, JAES 2016: https://pseeth.github.io/public/papers/seetharaman_pardo_audealize_jaes.pdf
11. VCV Rack manifest: https://vcvrack.com/manual/Manifest
12. u-he, performance update thread: https://www.kvraudio.com/forum/viewtopic.php?p=8182183
13. u-he, upgrading Uhbik: https://u-he.com/downloads/manuals/plugins/uhbik/Upgrading%20Uhbik%20to%20Version%202.pdf
14. u-he preset browser discussion: https://www.kvraudio.com/forum/viewtopic.php?p=6929319
15. Xfer, Serum 2 preset previews: https://support.xferrecords.com/article/52-serum-2-preset-previews
16. Valhalla DSP: https://valhalladsp.com/2011/04/26/valhallaroom-an-overview/ and https://valhalladsp.com/?p=149652
17. MusicRadar on Pigments 7: https://www.musicradar.com/music-tech/quickly-grasp-tone-timbre-and-intention-behind-each-preset-arturia-pigments-7s-new-reactive-ui-offers-in-app-tutorials-and-lets-you-visualise-every-sound
20. Steinberg, HALion preset guideline: https://steinbergmedia.github.io/halion-script-api/HALion-Tutorials-Guidelines/pages/HS-Preset-Guideline.html
21. Ableton, Live 12 release notes: https://www.ableton.com/en/release-notes/live-12/
22. Diátaxis: https://diataxis.fr/
23. Steinberg forum, ID for parameter automation: https://forums.steinberg.net/t/id-for-parameter-automation/201644
24. audiofp regression tests: https://docs.rs/crate/audiofp/0.3.0/source/tests/regression.rs ; Infinum on snapshot testing: https://infinum.com/blog/snapshot-testing-for-audio-dsp/
25. Live 12.1: https://www.ableton.com/en/blog/live-121-is-out-now/ and https://www.soundonsound.com/techniques/live-12-whats-new-v121
26. Live 13 beta: https://synthanatomy.com/2026/11/ableton-live-13-major-update-brings-step-sequencer-ara-2.html and https://bedroomproducersblog.com/2026/11/28/ableton-live-13-beta/
27. Push and plugin presets: https://help.ableton.com/hc/en-us/articles/209776485 and https://forum.ableton.com/viewtopic.php?p=1816030
30. cargo-deny: https://embarkstudios.github.io/cargo-deny/checks/licenses/index.html
32. gh attestation verify: https://cli.github.com/manual/gh_attestation_verify
33. SignPath Foundation terms: https://signpath.org/terms
34. Notarisation how-to: https://www.kvraudio.com/forum/viewtopic.php?p=7518248
35. Rust reproducible-build test: https://rust.googlesource.com/rust/+/HEAD/tests/run-make/reproducible-build/rmake.rs
36. Ableton, browser and tags in Live 12: https://help.ableton.com/hc/articles/11425042663708
38. ITU-R BS.1534-3: https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1534-3-201510-I!!PDF-E.pdf
41. KVR on Live 12 and screen readers: https://www.kvraudio.com/news/-66843
42. NKS: https://www.native-instruments.com/nks

## 8. What I could not find out

- **How anything sounds.** I cannot hear, and nobody has listened yet. Everything about preset quality here is about names, groups and measurements.
- **How the windows feel.** I judged still pictures. I have not used the browser, dragged anything or seen the suite in a host.
- **Sites I could not open.** This environment does not allow ableton.com, help.ableton.com, u-he.com, vcvrack.com, smc2019.uma.es and support.xferrecords.com. For these I used official GitHub copies or search results, marked as such.
- **What 122 synth users say about presets.** The survey by Kreković (SMC 2019) is the best lead: https://www.smc2019.uma.es/articles/S4/S4_03_SMC2019_paper.pdf. I saw only that it exists. Read it before building the browser.
- **Independent user tests of commercial preset browsers.** I found makers' claims and forum opinions, no studies.
- **How many presets are enough,** or how well "start sounds" work: no evidence found, only habit.
- **The "louder wins" effect in numbers,** and safe tolerances between processors: no source found.
- **Whether presets are protected by copyright.** Only forum opinions, which disagree. Writing our own from scratch avoids the question.
- **Live 13 details:** whether its new preset switching shows VST3 presets from our file, and what it does with sets that miss a plugin.
- **Exact counts for two plugins.** My script missed Contour's knobs and part of Backline's, so 637 names is slightly low. Report 14 counts 1,444 knobs, my script 1,381.

---

## 9. Names and rights

**This is not legal advice.** It is a working rule written by an AI research agent, not by a lawyer, from search digests and a few opened files. No trademark or patent register could be opened here. Before a public release, or if anybody complains, ask a lawyer. Written 28 December 2026.

### 9.1 The rule in short

**We may talk about a legend and rebuild its technique. We may never look like one, or sign ourselves with its name.**

- A real product name may stand in running text when it is the only clear way to say what we studied or what a player is looking for. Lawyers call this *nominative* or *referential* use.
- It may never be a name, label, tag, picture or headline of ours.

What the law asks, as far as I could see:

| Where | Condition |
|---|---|
| United States | Three tests from *New Kids on the Block v. News America* (1992): the thing cannot easily be named without the mark; we use only as much of the mark as we need; nothing suggests that the owner supports us [[snippet](https://www.thefashionlaw.com/new-kids-on-the-block-v-new-america-publishing-inc/)] |
| European Union | Referring to the owner's own goods is allowed if it follows "honest practices", Article 14(1)(c) of the EU trade mark regulation. In *Gillette* (C-228/03, 2005) a use that suggests a business link was not honest. In *Audi v GQ* (2024) copying the *logo* went beyond a mere reference [snippet] |
| United Kingdom | Section 11(2)(c) of the Trade Marks Act 1994 has a similar rule. Whether it is as wide as the EU text was not settled [snippet] |

"Free and open source" does not change this. A free product can still infringe a mark [memory].

### 9.2 Where a real name may stand

| Place | Real names? | Why |
|---|---|---|
| Research files in `Inputs/` | Yes | Study and sources |
| Credits and NOTICE.md | Yes | Needed for licences and for saying whose mark it is |
| One documentation page, "If you are looking for ..." | Yes, in running text and table cells [proposal, **owner decides**] | People search by legend, and there is no other clear word |
| The same data for the agent interface | Yes, in a field `reference`, never in `name` or `tags` [proposal] | Agents need the link, players do not see it |
| Plugin, device, kit, macro, preset and preset-group names | **Never** | This is use as a sign |
| Tags and hidden search words in the browser | **Never** | They ship with the product and sort it under somebody's mark |
| Preset descriptions | **No** | They appear beside our name. Describe the technique |
| Web shop text, headlines, link addresses, video titles, search keywords | **Never** | Reads as advertising with their name |
| File and folder names that ship | **Never** | Live shows them |

This settles a difference between the reports. Report 09 wants real names on the page; report 13 wanted "electric piano of 1983"; report 08 keeps names out of everything that ships. The rule above keeps one page and bans the rest. If the owner prefers no real names at all, use the plain descriptions of report 13.

### 9.3 How to write it

Model text for the top of that page [proposal]:

> Common Tone is independent. It is not made, approved or supported by any company named on this page. The names belong to their owners. We use them only to say which instrument a technique comes from. We used no code, samples, presets or artwork from these products.

| Write | Do not write |
|---|---|
| "If you like the slow chorus of the Juno-60, try *Sway*, sound *Two slow lines*." | "Juno chorus", "Sway 60" |
| "A bass drum built from one ringing filter, a technique known from the Roland TR-808." | "808 kick", "our 808", "authentic 808" |
| "Based on published measurements of ..." | "Exact clone of ...", "indistinguishable from ..." |
| Plain letters, once per entry | Their logo, lettering, colours or slogan |

Do not say "sounds exactly like". It invites a comparison, and nobody has listened yet. The preset name in the first example is invented.

### 9.4 Words that never name anything of ours

Status is from search digests and may be out of date. "Not found" means that I found no register entry, **not** that the word is free.

| Word | Status |
|---|---|
| TR-808 | US registration 6,082,363 of 23 June 2020, Roland, **for plug-in software that plays instruments** [[snippet](https://trademark.justia.com/792/62/tr-79262957.html)] |
| TR-909, TB-303 | Filed the same day for similar goods; outcome not seen [snippet] |
| Minimoog | US 2,487,737, live, inMusic [[snippet](https://trademarks.justia.com/750/41/minimoog-75041395.html)]. "Moog" is in the same portfolio |
| Mellotron | Live US registrations, one of them for music software (5,332,462) [[snippet](https://markinton.com/trademark/mellotron-87831048)] |
| Harmonizer | US 1,147,075, Eventide, renewed 2020 [[snippet](https://trademarks.justia.com/731/06/harmonizer-73106071.html)]. Say "pitch shifter" |
| Buchla | US 7,282,931 of January 2024, Buchla USA, software and instruments [[snippet](https://trademarkdir.com/trademark/buchla-97141137)] |
| Oberheim, OB-Xa | Registered in the EU by Music Tribe; a US "Behringer Oberheim" was refused because it falsely suggested a link with Tom Oberheim [[snippet](https://www.synthtopia.com/content/2021/03/05/behringer-oberheim-trademark-registration-refused-because-it-falsely-suggests-a-connection-with-tom-oberheim/)] |
| Rhodes | An old CBS registration has expired, another from 1999 is listed as live under a different owner. Unclear who holds what [snippet] |
| Waterphone | US 965,592, expired [snippet]. Still a maker's own word |
| Hang | See report 12: the *shape* is protected as a work in several countries |
| Super Saw, HyperSaw, Transwave, Leslie, Clavinet, Space Echo, Juno, Jupiter | Not found; treat as taken |
| Hammond, Wurlitzer, Taurus, ARP, Prophet, Korg, EMS, Music Easel, Uni-Vibe, Pultec, Dimension D, Echoplex, Fairlight, Synclavier, Linn, Simmons, MPC, SP-1200, DX7, D-50, CS-80, THX | Not checked one by one; treat as taken |
| Names of artists, bands, songs, producers and studios | Never. This is also a question of personal rights [memory] |

**An old name is not a free name.** Behringer's parent has filed for many names of vanished synthesizers, among them Synthex, Wasp, Kobol, Polivoks and Quadra [[snippet](https://www.production-expert.com/production-expert-1/2019/11/26/behringer-grabbing-synths-names-as-registered-trademarks)].

**No near-misses.** No "Joono", "Eight-O-Eight", "T-Bass 3O3", no model numbers, no "-80" or "-101" endings. A joke on a mark still points at the mark.

Free words describe what is heard or done: *long boom, two slow lines, seven saws, tape keys, drawbars, struck reed, spring, bucket line*. "Theremin", "vocoder", "electric piano", "tape echo" and "supersaw" are used as ordinary words for a kind of thing [judgement]. For the last one "seven saws" is safer.

### 9.5 Pictures and sounds

**Never in a picture, icon, film or screenshot of ours:**

| Do not show | Because |
|---|---|
| Sixteen buttons running red, orange, yellow, white; a silver box with a small row of keys | Roland filed for the *look* of the TR-808 and TB-303 in Germany in 2019 [[snippet](https://cdm.link/roland-303-808-trademarks/)] |
| A steel dome with a ring of dents, seen from above or the side | Courts in Bern and Colmar treated the Hang's shape as protected [snippet, report 12] |
| Hexagonal drum pads; coloured lever rows; a coloured pin field; four square buttons in a row; twin blue knobs; a twelve-way echo dial or green panel with a red window; organ tabs in the makers' colours | These are signatures of one product each. No register entry found; keep clear anyway [judgement] |
| Wooden cheeks together with a tilted black panel, or a maker's lettering | Reads as one known synthesizer [judgement] |
| Photographs of hardware, of Live or of Push from the makers' sites | Somebody's copyright. Ableton's own photographs need permission [snippet] |

Show the *working part* instead: a ring that swings, a folded wave, a row of buckets, a wheel with bumps. That is what the suite does already.

**Never in a sound:** samples, ROM waves, factory presets or tape recordings of any product; a rebuilt famous hit, break or recording; a chord that gathers from many voices into the well-known cinema chord, which is a registered *sound* mark, US 1,872,866 [[snippet](https://trademarks.justia.com/743/09/n-74309951.html)]. Measuring an openly licensed recording is fine if its licence allows it.

### 9.6 Ableton, Push, Max and VST

| Rule | Source |
|---|---|
| We may write "for Ableton Live", "for use with ...", "runs on ..." or "compatible with ...". "Works with" is not among the listed examples, so prefer these | [snippet: Ableton's guidelines](https://www.ableton.com/en/legal/branding-trademark-guidelines/) |
| Ableton's names may not be **part of a product or company name**, may not be shortened, and must be less prominent than ours | same |
| No Ableton logo, no Live icon, no imitation of their typeface or packaging | same |
| Add: "Ableton, Live and Push are trademarks of Ableton AG." NOTICE.md has it already | same; [trademark list](https://www.ableton.com/en/legal/trademark-list/) |
| The VST3 SDK is under MIT since October 2025. Using the VST name or logo is optional; if we use it, Steinberg's usage guide applies | [snippet: Steinberg](https://steinbergmedia.github.io/vst3_dev_portal/pages/VST+3+Licensing/Usage+guidelines.html) |
| "Max for Live" only as a description of what a device needs | [proposal] |

**For the owner: the project folder is called `open-source-ableton-plugin-suite`.** If this becomes the name of the public repository or a web address, it may break the first two rules, because it puts Ableton's name inside a product name. I did not see what the guidelines say about repository names. Safe: call it `common-tone` and describe it as "Free effects and instruments, compatible with Ableton Live and other hosts".

### 9.7 Our own working names

Search digests only, no register. "No hit" is weak evidence.

| Name | Report | Found | Advice |
|---|---|---|---|
| Pegboard | 08 | A [synthesizer plugin by Semitune](https://www.kvraudio.com/product/pegboard-by-semitune) | **Rename** |
| Spool | 11 | A free, open [sampler plugin](https://itselliott.github.io/spool); also "Bent Spool", a tape effect | **Rename** |
| Flint | 09 | A [tremolo and reverb pedal by Strymon](https://www.strymon.net/product/flint/) | **Rename** |
| Loom | in the suite today | [Loom II](https://www.pluginboutique.com/products/3854-Loom-II), a synthesizer | Clash in the same field. **Owner decides before release**, because the name is part of saved sets |
| Relay | 09 | Relayer, a delay by UVI | Near; choose another if easy |
| Throw | 13 | ThrowDelide, a delay | Near; choose another if easy |
| Burnish, Stoke, Pleat, Parlour, Quill, Bellows, Undertow, Crank, Offcut | 08 to 13 | No hit | Go on; look in registers before release |
| Snapshot, Fret, Dimple, Shared Key | 09 to 14 | Not searched | Search first |
| The other names in the suite | - | Not searched. ROSTER.md says so too | Search all once before 1.0.0 |

### 9.8 Patents that may still run

A patent usually ends 20 years after filing. Original circuits up to about 1990 are therefore free by age. No patent register was opened, so this is reasoning from dates.

| Subject | Risk | Advice |
|---|---|---|
| Tonewheel-like tones made from audio, with vibrato and pickup distortion: US 10199024 B1 | Priority 1 June 2016, so perhaps until June 2037 [snippet; calc] | A person reads the claims before Drawbar's new vibrato is released. Do not build an effect that turns any audio into an organ |
| Separate lanes per value in a wave sequence | A maker's method of 2020; nothing found, **not proved absent** | Leave out, or look it up first |
| Makers' own digital modelling from the 2000s and 2010s | Likely to exist [memory] | Use published academic methods and textbook parts only |
| Automatic slicing, stem separation, neural models of hardware | Active field [memory] | Not proposed; check before anyone starts |
| Accordion method US 6,946,594 | Not found again | Look it up before Bellows |
| webMUSHRA | Its licence grants no patent rights [read] | Use our own small listening page |

### 9.9 Code and recordings

- **May be opened, must be credited:** MIT, BSD, Apache, ISC, zlib, CC0. Credit in NOTICE.md as soon as code, a table or a constant is taken over, with the project's name, licence and link.
- **Do not open:** GPL, LGPL, AGPL, noncommercial, or no licence. Found so far: Surge XT, OB-Xf, Vital, Odin 2, Cardinal, setBfree, Aeolus, munt, WvTable-logue, the JP-8000 emulator. MAME is mixed: read the header of *each file* first.
- **Recordings:** CC0 may be measured and shipped. CC BY needs credit. Sets marked "noncommercial" or "royalty-free for music only" may not be shipped.
- **A number is not code.** A resistor value or a measured frequency is a fact. A long table of tuned constants may be more than that, so take it only from permissive sources [judgement].

### 9.10 What breaks these rules today

Counted in the repository on 28 December 2026 [measured]. I changed none of it.

| Word | Where | Suggestion |
|---|---|---|
| 808 | Names "808 stays clean" (Ceiling), "808 heard on phones" and "808 bass" (Thud), "808 without buzz" (Shear); group "808 & bass" (Thud, 4 sounds); 8 tags; 5 descriptions; track "808" in one kit of `kits.json` | "Long boom", "Boom heard on phones"; group "Boom & bass"; tag "boom" |
| Suitcase | "Suitcase keys" (Tide), "Suitcase ballad" (Tine), one kit | "Travelling keys", "Slow ballad" |
| Clavinet | "Bark clavinet" (Thicket), one tag (Tine), three descriptions | "Bark and pluck", tag "funk keys" |
| Reese | Three names (Ember, Keel, Sluice), two tags | An artist's project that became a word for a style. "Two saws, slowly beating" is clearer. Owner decides |
| Supersaw | One tag (Mosaic) | "seven saws" |

Renaming a preset also means changing the kits that point to it, or they lose the sound.

**Make it a test** [proposal]. A word list `Technical/docs/reserved_words.txt`, and a check in the same run as the preset checks. It reads names, groups, tags, descriptions, kits, device files and window text, and fails on a hit. Real names stay possible in `Inputs/`, NOTICE.md and the one documentation page.

### 9.11 Decisions for the owner

1. Public repository name without "ableton"? (I advise yes.)
2. One page with real names, or none? (I advise one.)
3. "808" and "Reese" as tags? (I advise no for "808".)
4. Keep or rename *Loom*?
5. Who looks up the names, the lanes patent and US 10199024 B1 in the registers before 1.0.0?

---

## 10. Fact-check notes, 28 December 2026

A second reader tried to refute the claims that builders will rely on. **Opened** means the source itself was read or the number recalculated. **Searched** means only a search digest was seen. Changes in the text above are marked `CORRECTED` or `added`.

| Result | Claim | Source |
|---|---|---|
| Corrected | "New choices at the end of the list are safe": not for VST3 automation, so not in Live | clap-wrapper 0.18.0, `detail/vst3/parameter.h` |
| Holds, opened | "Stable parameter identifier, it must never change"; `IRemapParamID` exists and is optional | CLAP `params.h`, VST3 SDK |
| Holds, recalculated | Listening-test numbers. They are on the safe side | exact binomial sums |
| Limited | LoopLens: 16 people from one company, 331 loops | arXiv 2603.08571 |
| Partly confirmed, searched | SocialEQ: 324 words, but in 731 sessions. The 481 people were not found again | search digest |
| Holds, opened | Four quality levels at Home Assistant; LLVM's rule that a person answers for generated code; Ableton's Max device guidelines; the webMUSHRA licence | official GitHub copies |

**Still open:** this check changed no code and no preset. Section 9.10 lists what in the repository breaks the naming rules.
