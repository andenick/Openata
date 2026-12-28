# 35. How a player gets our tools into every music program

Research date: 2026-12-28. Builds on `01_platform.md`, `16_installers.md` and `17_loading_into_live.md`; it does not repeat them.

## What matters most

1. **Three formats reach 16 of the 18 computer programs we looked at.** VST3 alone reaches 14, Audio Units add Logic and GarageBand. Left over: Pro Tools (AAX only) and LMMS (VST2, LADSPA, LV2). CLAP adds no program, but in Bitwig it gives touch per note without a switch.
2. **Nothing we have is tried in any of them.** Not one of the programs in this report has opened our library. All "works" below means: the format fits.
3. **The biggest wall is the missing signature.** On Windows 11 with Smart App Control on, our setup does not even start, so it cannot explain itself. The explanation must stand on the download page. Since April 2026 people can switch this protection off and on again, so more PCs may have it on.
4. **Free signing exists for Windows only, and not surely.** SignPath Foundation is free, but one project reports a refusal for being too little known. The paid way is 9.99 USD a month (companies; private people only in the USA and Canada). A Mac needs 99 USD a year; there is no free way for a private person.
5. **70 plugins in one file cost no time: 6.5 ms to load, 0.7 ms to list [measured].** The risk is another one: one crash, one blocked file or one locked file takes all 70 away at once.
6. **Our installer and our guide speak only of Live.** Whoever uses Logic must find a box that is off by default. Whoever uses Cubase gets no help with the last steps at all.
7. **No host can see that our instruments understand touch per note (MPE).** The wrapper does not announce it, neither for Audio Units nor for VST3. In 5 programs a person must switch it on by hand, in 4 it does not exist.
8. **Push 3 without a computer: our guide leaves out what matters.** Files go over the network, not over the USB cable. Push must be in standalone mode. A Set does not carry our Max devices with it: they must be copied first. 30 of our 47 devices are candidates, 2.7 MB together [measured].
9. **MPC hardware is new and possible.** Since MPC OS 3.10.1 (November 2026) Akai devices load foreign plugins, with a free kit under the MIT licence. It needs a small port of our own; it is the only other hardware where our tools can run without a computer.
10. **One click is within reach, one click for everything is not.** The installer can find the music programs and choose the parts by itself. The last step inside each program (scan, switch on, MPE) stays with the person, so it must be shown per program, with only the programs they have.

## How to read this

- **[measured]** by me today on Linux, or counted in our files. **[read]** I read the source itself. **[snippet]** only the summary of a web search. **[memory]** general knowledge, not checked. **[estimate]** my own reasoning.
- The network refused the pages of Ableton, Apple support, Bitwig, Image-Line, Renoise, SignPath and others. Everything about those programs is [snippet] at best. Steinberg, Microsoft, the CLAP and wrapper projects, Akai's kit and parts of Ardour's manual are on GitHub and were read.
- "70 plugins" is today's state. After the rebuild there are about 36 tools with the name Openata. Folders and rules stay the same; file names change once.
- Another team works on the installer and the loader at this moment. The comparison shows their state of 28 December, 04:40.

## 1. Formats and folders

### 1.1 Which program loads what

| Program | VST3 | AU | CLAP | VST2 | Other | Systems |
|---|---|---|---|---|---|---|
| Ableton Live 11, 12, 13 beta | yes | Mac | no | yes | Max for Live (Suite or add-on) | Win, Mac |
| Logic Pro 12 | no | yes | no | no | | Mac |
| GarageBand (Mac) | no | yes | no | no | | Mac |
| Cubase, Nuendo 14 and 15 | yes | no | no | off by default | | Win, Mac |
| FL Studio 2024 to 2026 | yes | Mac | yes, "preliminary" | yes | own format | Win, Mac |
| Bitwig Studio 6 | yes | no | yes | yes | | all three |
| Reaper 7 | yes | Mac | yes | yes | LV2, JSFX | all three |
| Studio One 7, now Fender Studio Pro 8 | yes | Mac [memory] | yes | yes | | Win, Mac, Linux beta |
| Pro Tools 2026.4 | no | no | no | no | **AAX only** | Win, Mac |
| Reason 12.5, 13 | yes | no | no | yes | Rack Extensions | Win, Mac |
| Ardour 9 | yes | Mac | not confirmed | yes | LV2, LADSPA | all three |
| LMMS 1.2, 1.3 alpha | no | no | merged July 2025, release not confirmed | yes | LADSPA, LV2 | all three |
| Renoise 3.5 | yes, since 3.3 | Mac | no | yes | LADSPA, DSSI | all three |
| Tracktion Waveform 13 | yes | Mac | not confirmed | yes | | all three |
| Maschine 3 (computer) | yes | Mac | no | yes | | Win, Mac |
| MPC 3 (computer) | yes | Mac | no | yes | own plugin folder | Win, Mac |
| Digital Performer 11 | yes | Mac | not found | yes | MAS | Win, Mac |
| Cakewalk Sonar, Cakewalk Next | yes | not checked | not confirmed | yes | | Win; Next also Mac |
| iPad: Logic, GarageBand, Cubasis, AUM and others | no | **AUv3 only** | no | no | | iPadOS |
| Maschine+ alone | no | no | no | no | only its maker's own | device |
| MPC, Force alone | no | no | no | own kind of VST2 | see 5.3 | device |
| Push 3 alone | no | no | no | no | Max for Live only | device |

All rows [snippet], except Reaper, Bitwig, Renoise, Waveform and Ardour on Linux (also [read] in yabridge's table, S20) and MPC [read]. Sources in section 10.

**Names that changed.** Studio One became Fender Studio Pro in January 2026. Cakewalk by BandLab ended; its successors are Cakewalk Sonar (with a free version) and Cakewalk Next. Native Instruments (Maschine) belongs to inMusic, the owner of Akai, since July 2026 [snippet, S31]. So Maschine and MPC may grow together [estimate].

### 1.2 Where the files belong

| Format | System | Everyone (administrator) | One person |
|---|---|---|---|
| VST3 [read, S1] | Windows | `C:\Program Files\Common Files\VST3` | `%LOCALAPPDATA%\Programs\Common\VST3` |
| | macOS | `/Library/Audio/Plug-Ins/VST3` | `~/Library/Audio/Plug-Ins/VST3` |
| | Linux | `/usr/lib/vst3`, `/usr/local/lib/vst3` | `~/.vst3` |
| CLAP [read, S3] | Windows | `C:\Program Files\Common Files\CLAP` | `%LOCALAPPDATA%\Programs\Common\CLAP` |
| | macOS | `/Library/Audio/Plug-Ins/CLAP` | `~/Library/Audio/Plug-Ins/CLAP` |
| | Linux | `/usr/lib/clap` | `~/.clap` |
| Audio Units | macOS | `/Library/Audio/Plug-Ins/Components` | `~/Library/Audio/Plug-Ins/Components` |
| Our Max devices | Win, Mac | none | Live's User Library, see `16` |
| MPC computer program [read, S6] | Win, Mac | older folders, still scanned | `Documents/MPC 3/VST2 Plugins` |
| MPC device [read, S6] | | `VST2 Plugins` at the top of the inner drive, a USB stick or a card | |

The administrator folder is right for us. Live on Windows looks only there for VST3 [snippet, `01`]. GarageBand's help names only `/Library` for Audio Units [snippet, S11].

**Preset files in Steinberg's format** have standard folders too [read, S2]:

| System | Everyone | One person |
|---|---|---|
| Windows | `C:\ProgramData\VST3 Presets\<maker>\<plugin>` | `Documents\VST3 Presets\<maker>\<plugin>` |
| macOS | `/Library/Audio/Presets/<maker>/<plugin>` | `~/Library/Audio/Presets/<maker>/<plugin>` |
| Linux | `/usr/share/vst3/presets/<maker>/<plugin>` | `~/.vst3/presets/<maker>/<plugin>` |

### 1.3 How programs scan, and what goes wrong

| Program | How the player starts it | Known trouble |
|---|---|---|
| Live | Settings > Plug-Ins > "Use VST3 Plug-In System Folders", Rescan. Alt or Option with Rescan does a full scan | Nothing is scanned until the switch is on. Results stand in `PluginScanner.txt`. On a Mac, Live silently drops a bundle that was changed after signing [read, S19] |
| Logic, GarageBand | Checks new Audio Units at start. GarageBand: Settings > Audio/MIDI > Enable Audio Units | One fault in Apple's check (`auval`) and the plugin is hidden [memory]. A user says macOS 15 loads only notarised ones in GarageBand [snippet, one voice] |
| Cubase, Nuendo | At start | One crash puts the **file** on the block list |
| FL Studio | Options > Manage plugins > Find installed plugins | Trouble with CLAP on other drives. A 2019 report that VST3 folders (our form) were missed; probably repaired since [estimate] |
| Bitwig | By itself; places under Settings > Locations | On Linux some people must add `~/.vst3` and `~/.clap` by hand, others not. 6.1.5 lost CLAP files, repaired |
| Reaper | Preferences > Plug-ins > VST and CLAP > Re-scan, or "Clear cache and re-scan" | An old entry in the cache hides a repaired plugin |
| Studio One | At start | The Linux Flatpak sees `~/.vst3` and `~/.clap`, but not `/usr/lib` |
| Reason | Window > Manage Plugins; plugins are switched on one by one | With 70 entries this is 70 decisions. No plugin that sends notes. No VST inside Reason's own plugin |
| Ardour | At every start; Plugin Manager shows OK, New, Error, Ignore [read, S21] | Flatpak: other folders |
| Renoise, Waveform, Maschine, MPC 3, Digital Performer | Preferences > Plug-ins > scan | Maschine 3.7.3 on Apple computers: a user misses VST3 while Audio Units work. Digital Performer: reports of trouble with VST3 parameters |
| Sonar | Scans `C:\Program Files\Common Files\VST3` | One maker's file with many plugins was no longer found after an update |

All [snippet] unless marked.

**The same tool twice.** Bitwig, Reaper, FL Studio and Studio One read VST3 and CLAP. With both installed, every one of our tools stands there twice [estimate from the format list]. That is 140 entries today.

**Flatpak on Linux.** A program from Flathub often cannot see system folders. Ardour's looks in `/app/extensions/Plugins` [snippet, S22]. Our `~/.vst3` and `~/.clap` are right for Studio One's Flatpak and for normal packages. For others our check must say: "This program is locked in. Take the maker's own package."

**Windows on ARM.** Bitwig, Reaper, Cubase and Sonar run there as native programs. Live has native ARM64 builds in its 12.4 beta; a finished release is not confirmed [snippet, S23]. We ship x86-64 only. Microsoft says a program built as ARM64EC can load x86-64 plugins, and recommends one file with both (ARM64X) for plugin makers. Whether each program does so must be tested. It is a small group of players; no work now.

## 2. What stops an unsigned plugin

### 2.1 Windows

| Guard | What it does to us today | What helps |
|---|---|---|
| SmartScreen | Warns at the setup. "More info" > "Run anyway" works. Every new file starts at zero, **every version again** [read, S7] | A signature carries the reputation from version to version. It still takes weeks and hundreds of installs. The costly EV kind no longer skips this since 2024 |
| Smart App Control | Blocks everything unknown and unsigned, also the plugin file inside Live. **No exception for one program** [read, S8] | Only a valid signature (RSA) on every `.exe`, `.dll` and `.vst3`. Even then one report says a signed program was blocked until it was known [snippet] |
| Defender | One project's unsigned program was taken for malware [read, S10] | Report as a false alarm, sign, keep one file name |
| Administrator prompt | Shows "Unknown publisher" | A signature |

**New in 2026 [snippet, S24].** With Windows 11 25H2 and the April update, Smart App Control can be switched on again after it was off. Before that, off was for ever. An October update broke the switch, KB5127936 repaired it on 28 October. In December, people on Steinberg's forum with fresh Windows 11 PCs and Cubase 15 reported many blocked VST3 files, and Steinberg asked all makers to sign every file. So this is not a rare case any more.

We never tell people to switch it off. With it on, the honest text is: "This PC blocks programs without a signature. Ours has none yet. Please wait for the signed version."

### 2.2 macOS

- **Gatekeeper** stops an unsigned `.pkg` once. The way through: System Settings > Privacy & Security > "Open Anyway", visible for about an hour [snippet]. Then the installer runs and the plugins in it are not marked as downloads (a test from 2021 [read, `16`]).
- **A loose plugin from a ZIP is worse.** "Open Anyway" does not work for it [snippet, S25]. So on a Mac the package is the only sensible form, never a ZIP.
- **Apple silicon** loads no code without at least an "ad-hoc" seal. We have one [read, `bundle.py`]. Any change to the bundle after that breaks it, and Live then drops the plugin without a word [read, S19].
- **Intel Macs** still count: we build for both. Apple ends Intel support (Rosetta) after macOS 27 [snippet].
- **macOS 27:** packages with their own pages inside Apple's installer fail in the test versions [snippet, S26]. Ours has none; it uses a normal window after the installation. Keep it so.

### 2.3 Linux

Nothing blocks. The limits are the age of the system (ours needs one like Ubuntu 22.04) and Flatpak.

### 2.4 What signing costs today

| Way | Price | Who gets it | Problem |
|---|---|---|---|
| **SignPath Foundation** | 0 | Projects with an open licence, a public repository, builds from that repository, two-step login, a written signing policy, a person who approves each release | The name shown is "SignPath Foundation", not ours. The project must already be released. One 2026 survey was told "not popular enough yet" [read, S10]. No published waiting time |
| Azure Artifact Signing | 9.99 USD a month [read, S9] | Companies in the USA, Canada, EU, UK; private people only in the USA and Canada | A private person in Europe is out |
| Certum, open-source kind | from 69 EUR for the code, 359 EUR with card and reader [snippet, S27]; other pages say 29 to 49 EUR for a renewal | Private people, with proof of identity and of the project | The person's own name is shown to all. Valid for at most 459 days |
| Normal company certificate | 150 to 300 USD a year [read, S9] | Companies | Needs a hardware key |
| EV certificate | from 400 USD a year | Companies | No longer worth it |
| OSSign | 0 | Open projects | Takes no applications at present [read, S10] |
| Microsoft Store | 0 | All | Cannot put plugins into the shared folder |
| **Apple Developer Program** | 99 USD a year | All. Free only for non-profits, schools, public offices | No other way to notarise |
| AAX (Pro Tools) | 0 through Avid, otherwise about 500 USD a year [snippet, forum] | Makers whom Avid approves | Needs an iLok account, by some reports the key itself; terms are under a secrecy agreement |

**Price of "no warnings" for one year:** 99 USD (Mac) plus 0 to 120 USD (Windows) [estimate from the table].

**Order that costs nothing first:** publish unsigned with checksums, collect users, apply to SignPath with the first public release, apply again after some months. `ci.yml` already holds the steps for SignPath and for Apple [read].

**One caution.** At SignPath a stranger's name stands on our software, and all projects share it. That is the price of zero. It needs no private data, which suits this project.

## 3. Touch per note (MPE) in each program

Our instruments read the notes in three forms: normal MIDI with one channel per note, CLAP's own form, and VST3's own form. 99 of 99 checks passed in our test host [read, `evidence/vst3_per_note_sixteen.txt`]. The question here is only: how does the player switch it on?

| Program | How | Mark |
|---|---|---|
| Live 11 to 13 | Right click on the title of the plugin > "Enable MPE Mode". Our Racks switch it on by themselves; untested | [snippet] |
| Logic | For Apple's own instruments a menu "MIDI Mono Mode". For foreign Audio Units not found | open |
| GarageBand | Not found | open |
| Cubase, Nuendo | Studio > Studio Setup > add "Note Expression Input Device"; choose it as the input of the track; the track's channel must not be "Any" | [snippet, S12] |
| Bitwig | CLAP: nothing to do. VST3: a switch in the device's side panel | [snippet] |
| Reaper | No switch. Input of the track: the controller, "All Channels" | [snippet] |
| Studio One | Tick "Enable MPE" for the keyboard in External Devices. VST3, since 5.3 | [snippet] |
| MPC, Force | Track: MPE output on. The plugin must offer the maker's MPE controls | [read, S6] |
| FL Studio | Not available; wish thread still open in August 2026 | [snippet] |
| Reason, Renoise, Maschine | Not available | [snippet] |
| Ardour, Waveform (for foreign plugins), Sonar, Digital Performer | Not established | open |

**Why no program does it by itself [read].** An Audio Unit can say "I support MPE", and a VST3 can say which finger movement drives which expression (`INoteExpressionPhysicalUIMapping`). Neither exists in wrapper version 0.18.0; I searched its source. Live reads the Audio Unit flag [snippet, `01`]. A patch of our own would help Mac players at once.

**Bend range.** 48 semitones per note in our plugins [read, `audio.rs`], in Reaper and on the MPC, and the usual value elsewhere [memory]. Say it on the MPE page, because a wrong range is the most frequent complaint about MPE [estimate].

## 4. How presets and Racks get in

| Way | Works in | We have it | Limit |
|---|---|---|---|
| Preset list in our own window | every program | yes | The best way for all, and the only one for most |
| Live Racks (`.adg`) | Live 12, 13 | yes, through the loader; untested in Live | Written for Live 12.0.2 or newer. Live 11 will probably refuse them [estimate] |
| Steinberg preset files (`.vstpreset`) | Cubase, Nuendo, Live, others | only by command line. 2,346 files open in Steinberg's reader | Not put into the standard folder of 1.2, so Cubase shows none |
| CLAP preset list for the host | Bitwig, and others that read it | switched off in our build [read, `14`] | Would show our 2,277 presets in Bitwig's own browser |
| Audio Unit presets (`.aupreset`) | Logic, GarageBand | no | The program menu could show factory presets through the wrapper; not checked |
| MIDI files for rhythms | every program | planned | Works by dragging, even in Pro Tools and on MPC |

**Do not install two forms of the same sounds for one program.** Live reads both `.adg` and `.vstpreset` and would show each sound twice (`17`).

## 5. Devices without a computer

### 5.1 Push 3 standalone: what is true

- No VST, no Audio Units. Ableton's page with technical data says so, and the release notes up to 18 December 2026 name nothing new [snippet, S13, S14]. One web page claims a "firmware 2.5 with a plugin kit" for April 2026. Ableton's own notes know no such version. I treat it as wrong.
- Foreign Max for Live devices are "not guaranteed to work" [snippet, S15].
- **The USB cable carries no files.** "Push's USB ports are not enabled to transfer any content" [snippet, S16]. USB sticks are not read either, by a forum answer.
- **A Set does not take our devices along.** "Third-party plug-in devices and non-built-in Max for Live devices will not be transferred to Push" [snippet, S17]. They must already be in Push's own library.
- MIDI Tools (the clip view helpers) are reported as missing on Push alone.

### 5.2 The way to a Push 3 without a computer, step by step

Needed once: a computer with Live 12.2 or newer on the same network. After that the Push works alone.

1. Install our tools on the computer. Tick "Max for Live devices".
2. On Push: open Setup > Wi-Fi and join the network of the computer. A cable with an Ethernet adapter is also possible. The computer must be in the **same** network.
3. On Push: Setup > Status > **Standalone**. In "Control Live" mode the computer does not see its files.
4. On the computer: open Live. In the browser on the left, under Places, click **Push**. If it is missing: Settings > Library > "Show Push". A firewall can also hide it.
5. The first time, Push shows six digits. Type them into the window in Live.
6. In Live's browser open User Library and find our folders called "Common Tone" (later "Openata"): one under Audio Effects, one under Instruments, one under MIDI Effects.
7. Drag the three folders onto the Push label. They land in Push's own User Library. If folders do not work, drag the devices in one go; a forum user says folders work.
8. Leave out: all 15 MIDI Tools, Bridge (needs a helper program on the computer) and Lens (needs the camera program). **30 devices remain: 11 audio effects, 9 instruments, 10 MIDI effects** [measured].
9. On Push: Add a device > Max for Live, or User Library. Load "Drum Kit Lite" first.
10. Now Sets that use these devices can be sent too: "Collect All and Save", then drag the **whole project folder** onto Projects under the Push label. Freeze every track that uses our VST3 plugins first.
11. To remove them: under the Push label, delete the three folders.

Steps 2 to 7, 10: [snippet, S13 to S18]; menu names may differ. Nobody here has done it.

**Our files are fit for the journey as far as we can see.** All 30 are frozen (nothing outside the file is needed) and take 2.7 MB together [measured]. They use only `gen~`, `v8`, `v8ui` and `poly~` [measured]. Two open points: `v8` needs Max 9 inside Push (the December beta brings Max 9.2.2 [snippet]), and nobody knows the load of an instrument with eight voices.

**An installer cannot do this part.** Live is the only program that talks to Push. We can shorten it: one folder "For Push" with exactly the 30 devices, and a page in the loader with these steps and a picture.

### 5.3 MPC and Force: the new way

All [read, S6], kit version 1.2, licence MIT, by inMusic.

- MPC OS **3.10.1 or newer**. The player switches on Preferences > Enhancements (Beta) > "Enable Enhancements" and "External Plugin Support".
- Install by copying a folder into `VST2 Plugins` on a stick, card or the inner drive, or over the network.
- Two processors: 32-bit ARM (MPC X, Live, Live II, One, One+, Key 61, Key 37, Force) and 64-bit ARM (Live III, XL and later). The MPC Sample takes effects only, with six knobs.
- **No window of our own.** Pages are described in JSON: touch screen and 16 knobs. Our pages of eight knobs fit this well: two of our pages make one page there [estimate].
- 44.1 kHz fixed, blocks from 32 to 512. "Stay well under 15 %" of one core on the old models, which the kit calls "roughly a 2013 phone".
- MPE is supported for instruments: bend, press, slide.
- Effects get no notes. No plugin can send notes. So our MIDI helpers and note-triggered effects drop out.
- No protection: a crash of ours stops the whole device. This demands our strictest tests.
- The kit is in C++. Our sound code is in Rust and separate from the window (`ct-core`, `ct-dsp`). A small new shell for this interface is needed, plus a build for both processors, which does not exist yet: only x86-64 and Mac targets are set up here [measured].

**Judgement:** size M to L, no fee, no signature, and no rival suite of this kind that we found. Start with three light tools, for example drum kit, drive, delay. Needs a person with an MPC.

### 5.4 iPad

- Only AUv3, inside an app from the App Store or TestFlight. 99 USD a year, a Mac and Apple's review [read, S5].
- The wrapper can build it. But the wrapper guide wants one library linked into each app part, and a window for touch (`CLAP_WINDOW_API_UIKIT`). Ours draws with OpenGL for mouse and keyboard, so we need a new window layer [read, S5].
- **Judgement:** size L. After the Mac version is signed and used.

### 5.5 Maschine+ alone

Closed. It runs only plugins of its maker. MIDI files and rendered sounds are the only way [estimate].

## 6. Seventy plugins in one file

### 6.1 Measured

| What | Result |
|---|---|
| Library on Linux, 70 plugins | 20.0 MB, 4.6 MB packed |
| Load it | 6.5 ms |
| Ask for all names (CLAP; VST3) | 0.7 ms; 0.4 ms |
| Memory for that | 6.8 MB |
| Make, start and remove each plugin once (CLAP) | 1.4 ms for all, slowest 0.19 ms, 70 of 70 without fault |

[measured] once, with a warm disk, without windows, on Linux. A person will not notice our scan. Programs that start a new process for every plugin may need some seconds [estimate].

### 6.2 What others report

- One file with many plugins is allowed in VST3 and CLAP, and Waves and LSP do it [read, S19]. In Audio Units our wrapper allows four [read, S5b].
- A host opened the **wrong plugin** out of such a file (JUCE forum) [snippet, S28].
- Some hosts showed only the first plugin until a deep scan (u-he) [snippet].
- Sonar lost such a file after an update (KVR) [snippet].
- For FL Studio and Studio One I found neither complaints nor proof. Both must be tested.

### 6.3 Our own weak points

1. **One crash removes everything.** Cubase blocks files, not plugins. A fault in one tool during a scan removes all tools.
2. **One fingerprint.** Every repair changes the only file. SmartScreen and Smart App Control start from zero for all tools.
3. **One lock.** Is one tool open, no tool can be updated. Our setup already handles this well: it stops and changes nothing (code 7).
4. **No choice.** Reason asks for each of 70 plugins. Nobody can install only the synth.
5. **Knob limit.** With visible helper controls Satchel shows 80 and Rudiment 64 [counted, KNOWN_FAULTS]; Live leaves the panel empty above 64 [snippet]. The patch is written, not built in.

### 6.4 Decision proposed

**Keep one file.** It is small, fast, and one signature covers it. Take away its risks:

- Add `moduleinfo.json` to the VST3 bundle. A host can then list all tools **without loading our code** [read, S4]. The same file has a list "old ID to new ID", which we will need if tools are ever merged again. We write none today: the word does not occur in `Technical` [measured]. On a Mac it must be written before signing.
- Test every plugin through a full scan in a separate process before each release, 100 times, on all systems. No plugin may compute long or open a file while it is only being listed.
- A fault while a tool starts must stay inside that tool: show "this tool could not start" instead of falling over.
- `bundle.py --only <tool>` can already build a file with one plugin [read]. Offer these files on the release page for programs that cannot handle the big one. Not in the installer.
- Audio Units: today one component per plugin, so 70 copies of the frame, perhaps 0.6 to 0.8 GB for both processors [estimate]. With four tools in each, 36 tools need **9 components**, perhaps a tenth of that. Then the box can be on by default.

## 7. What we have, and what is missing

| Task | Today [read] | Missing |
|---|---|---|
| Windows setup | One file, both formats, Max devices, clean removal, codes 0, 7, 20 | Tried only under Wine. Speaks only of Live |
| Mac package | Universal, removal script, chooses the User Library | Never tried on a Mac. Audio Units off, so Logic and GarageBand get nothing |
| Linux script | Tried, for one person, without administrator | Says only "let your music program look". Nothing about Flatpak |
| Signing | Steps in the workflow for SignPath and Apple | No account, no certificate. The workflow never ran |
| Which programs are here? | Finds Live's User Library | Does not look for any other program |
| Last steps | Three steps for Live | Nothing for the other 15 programs |
| Check afterwards | Very good: double copies, wrong folder, blocked file (4551), quarantine, Live's own log | Must be opened by hand. Knows only Live. Cannot help before the setup, when Smart App Control stops the setup itself |
| Undo | Removal; own presets and changed devices stay | **No way back to the version before** |
| Presets for other programs | Command line | Not installed, not on a page |
| Push alone | Two sentences in `INSTALL.md` | See below |
| Live 11 | Setup installs Max devices whenever a User Library is found | Our devices need Live 12.2 (`v8`). On Live 11 they will not run |
| MPC, iPad, Pro Tools | Nothing | A sentence that says so |

**Two sentences of ours that mislead:**

1. `INSTALL.md`: "Connect it to Live and copy the devices to it in Live's browser." Most people will take the USB cable. It must say: same network, standalone mode, six digits.
2. `Technical/m4l/LIVE_TEST_CHECKLIST.md`, line 50: "send over a Set with Ebb, Bend M and Rungs". By Ableton's page the devices do not travel with the Set. Copy the devices first, then the Set. Without this, the test on the Push will look like a fault of ours.

## 8. What one click has to do

The measure: a person who does not know what a plugin is hears our first sound **within five minutes after the download, without reading a guide** [target, own proposal].

**Before the download (web page)**

1. Recognise the system, show **one** button.
2. Under it, one line on the warning that will come, with a picture of it, and the check for Smart App Control: "Windows Security > App & browser control. Is Smart App Control on? Then wait for the signed version." This has to be here because a blocked setup cannot speak.

**In the installer**

3. **Look for music programs** and choose the parts:

| Found | Parts |
|---|---|
| Live 12.2 or newer with Max | VST3, Max devices, loader |
| Live 11, or 12 without Max | VST3, loader |
| Logic, GarageBand, MainStage | Audio Units |
| Bitwig, Reaper | CLAP and VST3 |
| Cubase, Nuendo, Studio One, FL Studio, Reason, Digital Performer, Sonar, Maschine, MPC, Renoise, Waveform, Ardour | VST3 |
| Only Pro Tools or LMMS | Say plainly that nothing will appear there, and what else works |
| Nothing | VST3 and CLAP, on a Mac also Audio Units |

4. Show one page: "Found: Live 12.4, Reaper. Will be installed: VST3, CLAP, Max devices." and one button **Install**. "Choose myself" is small beside it.
5. If a program is open: name it, wait, go on by itself when it is closed. Never close it.
6. Keep the files of the version before (about 25 MB) for the way back.
7. No restart, no account, no internet, no question about folders.

**After it**

8. **Check by itself**: load the library in a separate process and compare the list of plugins. Show a green line or the one thing to do. The doctor can do this already; it only has to run without being asked.
9. Open **one page with the last steps for the programs found**, one card for each, at most three steps and a picture of the switch. For touch keyboards one more line, from section 3.
10. A first sound: "Load this first", one instrument and one kit.

**Undo**

11. Three words in one place, the loader's page "Set up": **Repair, Go back to the version before, Remove everything**.
12. Remove takes away only what stands on our list and is unchanged. Own presets stay, and the person is told where. This exists.
13. After removal, a check that nothing of ours is left, in all formats and in both scopes.

**One table for all.** Name of the program, how to recognise it, formats, steps, MPE steps, limits: this should be one file beside `parts.json`, for example `programs.json`. The setup, the check, the loader, the web page and `INSTALL.md` read it. Then a change in Cubase's menu is one edit. Section 1.1, 1.3 and 3 of this report are its first content.

## 9. What follows for us, in order

| # | Do | Size | Why now |
|---|---|---|---|
| 1 | Correct the two misleading sentences on Push; add the 11 steps of 5.2 | S | The first test day is near; the error would cost an hour |
| 2 | Folder "For Push" with the 30 devices, made by the build | S | Turns step 6 to 8 into one drag |
| 3 | Build in the wrapper patch that hides the helper controls | S | Two instruments show an empty panel in Live otherwise |
| 4 | Write `moduleinfo.json` before signing | S | Lists all tools without running code |
| 5 | Announce MPE: Audio Unit flag, VST3 finger mapping | S to M | Chords with touch work without a hidden switch |
| 6 | `programs.json`, recognition of programs, a page of last steps | M | The difference between "for Live" and "for every program" |
| 7 | Audio Units: four tools in one component; on when Logic or GarageBand is found | M | Without it, Logic and GarageBand show nothing |
| 8 | Run the workflow on real Windows and Mac machines. On the Windows machine Live is on: record what the setup, SmartScreen and Smart App Control do | S | All claims about Windows and Mac are untested |
| 9 | Way back to the version before | S | Undo is asked for and only half there |
| 10 | Presets as `.vstpreset` in the standard folder when Cubase, Nuendo or Studio One is found **and Live is not**; CLAP preset list on | M | Sounds in the host's own browser, never twice in Live |
| 11 | First public release, then SignPath at once; 99 USD for Apple when Mac players are invited | S, waiting time unknown | Everything about trust starts with a release |
| 12 | Test free programs ourselves: Reaper (trial), Ardour, Waveform Free, LMMS with Carla on Linux | M | Four programs without buying anything |
| 13 | MPC: a trial with three tools | M to L | New since November 2026, no fee, no signature |
| 14 | iPad, AAX, ARM on Windows | L | Later. Each needs an account or a device |

**Do not do:** VST2 (Steinberg gives out no licence any more [read, S6]; only MPC's own free description is usable, and only there). LV2 for LMMS alone. A plugin for each program. Advice to switch off any protection. Two forms of the same sounds in Live.

**Assumptions I made.** The owner's own case is Windows 11 with Live, Max for Live and a Push 3; whether it is the standalone model is still open in `HYPERPLAN.md`. The project stays free and may not have a company behind it. "Works" is judged by format until somebody opens the program.

## 10. Sources

Read in full or in part:

- S1 VST3 folders: https://github.com/steinbergmedia/vst3_dev_portal/blob/main/src/pages/Technical+Documentation/Locations+Format/Plugin+Locations.md
- S2 VST3 preset folders: same project, `Locations+Format/Preset+Locations.md`
- S3 CLAP folders: https://raw.githubusercontent.com/free-audio/clap/main/include/clap/entry.h
- S4 `moduleinfo.json`: same project as S1, `VST+Module+Architecture/ModuleInfo-JSON.md`
- S5 iPad with the wrapper: https://raw.githubusercontent.com/free-audio/clap-wrapper/main/docs/ios.md ; S5b the Rust package `clap-wrapper` 0.18.0, source and README
- S6 MPC Plugin SDK 1.2, MIT: https://github.com/inmusic-software/mpc-plugin-builder-sdk , files README, `docs/supported-devices.md`, `mpe.md`, `host-contract.md`, `install-and-test.md`, `building.md`, `faq-and-legal.md`, `changelog.md`
- S7 SmartScreen, Microsoft, 4 May 2026: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/package-and-deploy/smartscreen-reputation.md
- S8 Smart App Control, Microsoft: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/develop/smart-app-control/overview.md
- S9 Ways to sign and prices, Microsoft, 20 April 2026: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/package-and-deploy/code-signing-options.md
- S10 One project's survey of free signing, 2026: https://raw.githubusercontent.com/tieo/ruscal/master/docs/SIGNING.md
- S19 LSP plugins, one bundle for all, and the note on Live and changed bundles: https://raw.githubusercontent.com/lsp-plugins/lsp-plugins/master/README.md
- S20 Table of Linux hosts and formats: https://raw.githubusercontent.com/robbert-vdh/yabridge/master/README.md
- S21 Ardour manual, plugins: https://github.com/Ardour/manual , `include/plugin-manager.html` and `include/working-with-plugins.html`

Only as search summaries:

- S11 GarageBand and Audio Units: https://support.apple.com/en-au/guide/garageband/gbnde06a4e4d/mac . Logic: https://support.apple.com/guide/logicpro/lgcp8f599497/mac , https://apple.com/logic-pro/specs
- S12 Cubase, MPE: https://steinberg.help/nuendo/v11/en/cubase_nuendo/topics/note_expression/note_expression_recording_with_mpe_input_devices_t.html ; VST2 in Cubase 14: https://helpcenter.steinberg.de/hc/en-us/articles/22554401894162
- S13 Push technical data: https://www.ableton.com/en/push/tech-specs/
- S14 Push release notes: https://www.ableton.com/en/release-notes/push-12/ and https://www.ableton.com/en/release-notes/push-13-beta/
- S15 Max devices on Push alone: https://help.ableton.com/hc/en-us/articles/8506527153308 ; guide: https://isotonikstudios.com/how-to-transfer-max-for-live-devices-to-push-3-standalone-complete-guide/
- S16 Connecting Push 3: https://help.ableton.com/hc/en-us/articles/8483411204252-Connecting-Push-3-to-your-Computer
- S17 Projects on Push 3: https://help.ableton.com/hc/en-us/articles/8863603744412-Projects-on-Push-3-standalone ; presets: https://help.ableton.com/hc/en-us/articles/8896436237340-Presets-on-Push-3-standalone
- S18 Setting up, network, faults: https://help.ableton.com/hc/en-us/articles/8483312071452-Setting-Up-Push-3-standalone , https://help.ableton.com/hc/en-us/articles/8863121037340 , https://forum.ableton.com/viewtopic.php?t=247648
- S22 Flatpak: https://discourse.ardour.org/t/changing-ladspa-lv2-plugin-paths-flatpak/109209 , https://support.presonus.com/hc/en-us/articles/19214558269581
- S23 Windows on ARM: https://devblogs.microsoft.com/windows-music-dev/making-music-on-windows/ , https://bitwig.com/support/technical_support/windows-on-arm-support-69 , https://www.ableton.com/en/release-notes/live-12-beta/
- S24 Smart App Control in 2026: https://textslashplain.com/2026/04/28/smart-app-control/ , https://forums.steinberg.net/t/windows-11-smart-app-control-blocks-unsigned-vst-3-plug-ins-please-sign-all-your-windows-binaries/1047801 , https://bleepingcomputer.com/news/microsoft/microsoft-fixes-smart-app-control-broken-by-october-windows-update , https://learn.microsoft.com/en-us/answers/a/12641816
- S25 Loose VST3 on a Mac: https://forum.juce.com/t/mac-open-anyway-not-working-for-unsigned-mac-vst3/64574
- S26 macOS 27 and installers: https://forums.steinberg.net/t/garritan-aria-player-2026-jabb-wont-install-mac-os27/1042888
- S27 Certum: https://shop.certum.eu/code-signing.html . SignPath: https://signpath.org/terms . Apple fee: https://developer.apple.com/help/account/membership/fee-waivers/
- S28 Many plugins in one file: https://forum.juce.com/t/bug-wrong-plugin-loaded-from-multi-component-vst3-bundles/68064 , https://forum.juce.com/t/any-way-to-speed-up-scanning-vst3-bundles/49038
- S29 AAX: https://developer.avid.com/aax/ , https://paceap.com/getting-started-with-aax-code-signing-for-pro-tools-plugins/ , https://forum.hise.audio/post/53852
- S30 FL Studio formats: https://www.image-line.com/fl-studio-learning/fl-studio-beta-online-manual/html/plugins_supported.htm . Reason: https://help.reasonstudios.com/hc/en-us/articles/360002999093-What-VST-types-are-supported-in-Reason . Renoise: https://forum.renoise.com/t/renoise-3-5-and-redux-1-4-released/76590 . Digital Performer: https://motu.com/en-us/products/software/dp/tech-specs . LMMS: https://github.com/LMMS/lmms/pull/7199
- S31 Maschine: https://community.native-instruments.com/discussion/123/when-will-third-party-vst3-in-maschine-be-supported , https://community.native-instruments.com/discussion/50750 . MPC 3 on the computer: https://support.akaipro.com/en/support/solutions/articles/69000822863 . Fender Studio Pro 8: https://fenderstudiopromanual.fender.com/en/Content/Setup_Topics/Setup.htm

## 11. Program by program

"Works today" means: we build a format that this program loads. **None of these lines has been tried.**

| Program | Works today | Works after | Impossible because |
|---|---|---|---|
| Live 12.2 to 13, Windows and Mac | VST3; Max devices; Racks through the loader | the test day with a real Live; signature where Smart App Control is on | |
| Live 11, 12.0, 12.1 | VST3 | | Our Max devices need Live 12.2. Racks are written for Live 12 |
| Live Intro, Lite, Standard without Max | VST3 | | Max devices need Suite or the add-on |
| Logic Pro (Mac) | Audio Units, if ticked by hand | 9 components instead of 70, on by default; Apple's check passed; signature | VST3 and CLAP: Apple loads neither |
| GarageBand (Mac) | Audio Units, if ticked by hand | the same; perhaps only when notarised | MIDI effects: not found |
| Cubase, Nuendo | VST3 | signature; preset files in the standard folder; page for MPE | |
| FL Studio | VST3, CLAP | a test with one big file | MPE: the program has none |
| Bitwig | CLAP with MPE, VST3 | preset list for its browser | |
| Reaper | VST3, CLAP, on a Mac Audio Units | | |
| Studio One, Fender Studio Pro | VST3, CLAP | page for MPE | |
| Pro Tools | nothing | a host plugin of another maker that loads VST3 inside Pro Tools; or our own AAX after Avid's approval | AAX only, and only with Avid's and PACE's signature. Their terms are not open |
| Reason | VST3, one by one | | MPE and plugins that send notes: the program has none |
| Ardour (Win, Mac, Linux) | VST3, on a Mac Audio Units | for Flatpak: the maker's own package | |
| LMMS | nothing in the released version | its CLAP support is in a release; until then the plugin Carla as a bridge on Linux [memory] | No VST3. VST2 has no licence for us |
| Renoise | VST3, on a Mac Audio Units | | MPE: the program has none |
| Tracktion Waveform | VST3, on a Mac Audio Units | | |
| Maschine 3 on a computer | VST3, on a Mac Audio Units | | MPE: pressure is filtered |
| Maschine+ alone | nothing | | Runs only its maker's plugins |
| MPC 3 on a computer | VST3, on a Mac Audio Units | | MPC 2 and MPC Beats load no VST3 |
| MPC X, Live, One, Key, Force, Live III, XL alone | nothing | an ARM build with the MIT kit, MPC OS 3.10.1 or newer | Tools that send notes or need notes as an effect; our own window |
| MPC Sample alone | nothing | the same, effects with six knobs | Instruments: the device takes none |
| Digital Performer | VST3, on a Mac Audio Units | a test of the knobs | |
| Cakewalk Sonar, Next | VST3 | a test with one big file | Cakewalk by BandLab is no longer renewed |
| iPad programs | nothing | an app with AUv3, a window for touch, 99 USD a year, Apple's review | Any way without the App Store or TestFlight |
| Push 3 with a computer | everything that Live has; eight macros through Racks | the test day | |
| Push 3 alone | 30 of 47 Max devices, copied over the network | the test day; "For Push" folder | Plugins: Push loads none. The other 17: 15 MIDI Tools, Bridge, Lens |
| Windows PC with Smart App Control on | nothing | signed files | Unsigned code is blocked, without exception |
| Windows on ARM | only where the program loads x86-64 plugins | a file with both processors (ARM64X) | |
