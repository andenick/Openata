# 17. Loading instruments, presets and whole kits into Ableton Live

Research date: 2026-12-28. Question: how can people load our sounds into Live 12 and 13 without opening each plugin and clicking through its presets?

## How to read the tags

- **VERIFIED**: I read the primary file (source code, or a file that Live itself saved) or measured it.
- **REPORTED [A]**: a search extract of an Ableton page. I could not open the page itself.
- **REPORTED [S]**: a third party says so, for example the author of a tool.
- **INFERENCE**: my reasoning from tagged facts. **UNKNOWN**: not established.

**Nothing here was opened in Live, on Push or under Wine.** File layouts are checked against files that Live saved. Our own side was measured on Linux with an older build of the library that holds one plugin (Keel).

**Access limits.** `www.ableton.com`, `help.ableton.com` and `ableton.github.io` were refused by this session's network. They have to be allowed in the session's network settings before their pages can be read directly.

## 1. Short answer

1. **Ship ready-made Racks (`.adg` files).** A Rack can hold our plugin with a preset already loaded, or a whole chain (kick instrument plus its effects). One double-click or drag loads it. Several open tools generate such files for VST3 plugins, and one reports loading Racks for a plugin whose saved state is plain JSON text, as ours is.
2. **Our plugins fit this well.** The saved state is readable JSON, the plugin ID can be calculated from the name, and it is the same on Windows, macOS and Linux. A script can write every Rack without starting Live or the plugins.
3. **A kit becomes one Rack per track first.** Our 28 kits have 111 tracks. That turns "load three plugins and pick three presets" into one drag per track.
4. **A whole kit in one drag needs a Live Set (`.als`).** Do not write those by script. Hand-made Sets have crashed Live. Save them from a real Live instead.
5. **`.vstpreset` files are a good second format.** Live lists them under our plugin in its browser. There are reports of them going missing on Windows, and Push does not browse them, so they should not be the main route.
6. **Neither Max for Live nor the Extensions SDK can insert our plugins.** Only a control surface script (Python inside Live) can. That is a possible later extra, off by default.
7. **One test in a real Live decides it.** Section 9 lists what to try, in order.

## 2. How Live lists a VST3 file that holds many plugins

| Fact | Evidence |
|---|---|
| Live shows each plugin in such a file as its own entry under the vendor. Sets saved by Live contain `query:Plugins#VST3:Waves:RBass%20Mono` and `...:Waves:J37%20Stereo`; Waves ships many plugins in one VST3 file | VERIFIED for the paths [1]; the Waves packaging is REPORTED [S] (01_platform.md, F9) |
| Ours should appear as Plug-Ins > VST3 > Common Tone > Thud | INFERENCE. The built library reports vendor "Common Tone" (VERIFIED) |
| Live identifies a plugin by `device:vst3:instr:<id>` or `device:vst3:audiofx:<id>` | VERIFIED in a Live-saved Set [1] |
| Since 12.1, Live gives a plugin a tag when its VST3 sub-category matches one of Live's categories | REPORTED [A] [A1] |
| Our "Pitch Shifter" sub-category is not Steinberg's standard spelling ("Pitch Shift"), so pitch plugins may get no tag | INFERENCE |
| Live stores the scan result in its own database (`Live-plugins-N.db`) | REPORTED [S] [2][4]. Read it at most; never write to it |

So one big file does not hurt browsing. People see 70 separate plugins under one vendor.

## 3. Our side, measured

I loaded the built library `/home/user/common-tone/Outputs/plugins/CommonTone.vst3` in a small test program.

| Question | Result |
|---|---|
| Plugin ID | UUID version 5, DNS namespace, of the text `org.common-tone.<slug>`. Calculated and built IDs match for Keel: `3A0127B9736D5C29B5C43456645D33C3`. VERIFIED for one plugin, on Linux |
| Same ID on Windows? | The wrapper swaps bytes per system so that the text form stays the same (VERIFIED in source). Live writes the text form on both Windows and macOS: plugins built with JUCE start with `ABCDEF019182FAEB` in Sets from both (VERIFIED [1]). So one Rack file should serve all systems (INFERENCE) |
| Saved state | Exactly our JSON, with no header: `{"format":1,"params":{...},"plugin":"keel"}`, 150 bytes |
| Controller state | None. The call answers "not implemented" with 0 bytes, so `<ControllerState />` stays empty |
| A state with only some parameters | Accepted. The rest take their defaults |
| A state for another plugin, or an empty one | Refused, and the current sound is kept |
| Parameter numbers | The position in our list: 0, 1, 2 and so on. The first eight are the macros |

**Consequence.** The slug, the parameter ids and the order of parameters are now part of a public file format. Renaming a slug breaks every Rack and Set. Moving a parameter breaks macro mappings and automation. New parameters go at the end.

## 4. Preset files in the VST3 format (`.vstpreset`)

**Format.** VERIFIED in Steinberg's MIT source. My generated Thud file was read back without fault by Steinberg's own reader.

| Part | Content |
|---|---|
| Bytes 0 to 47 | `VST3`, version 1 (4 bytes), the ID as 32 letters and digits, position of the list (8 bytes) |
| `Comp` | our JSON |
| `Info` | a few lines of XML: plugin name, vendor, category |
| `List` | name, position and size of each part |

**Does Live show them?**

- Live saves VST3 presets as `.vstpreset` in the User Library and shows them under the plugin in Plug-Ins. REPORTED [A] [A2]
- Generated files in the User Library work on Push with Live 12.4 beta: 1,877 files in nested folders were listed under the right plugin after about 40 seconds without a restart, and one Surge XT preset was loaded. REPORTED [S] [3]
- On that Push, Steinberg's own preset folder was not indexed. REPORTED [S] [3]
- On Windows, one Live 11 user saw nothing from `Documents\VST3 Presets` until the files were copied to `C:\ProgramData\VST3 Presets`. Another thread describes `.vstpreset` files vanishing in some browser views, confirmed as a fault according to a moderator. REPORTED [S] [F1][F2]
- Push 2 cannot browse VST3 presets. REPORTED [A] [A3]. Push 3 standalone does not list plugins in its browser. REPORTED [S] [3]

**Conclusion.** Use the User Library, not Steinberg's folders. Never put presets inside the VST3 plugin folder; Ableton advises against it (REPORTED [A] [A4]).

## 5. Live's own files

All four are XML compressed with gzip.

| File | What it is | Can we generate it? |
|---|---|---|
| `.adv` | Preset of one built-in Live device | Not useful for a plugin |
| `.adg` | A Rack: one or more chains of devices, plugins included | **Yes.** Best evidence of the four |
| `.alc` | One track with its devices and a clip | Possible. One tool cuts them out of real Sets [8]. No evidence for files written from nothing |
| `.als` | A whole Set | Risky from a script. Good when saved by Live |

### 5.1 Evidence that generated Racks load

| Tool (all MIT) | What it generates | What its author reports |
|---|---|---|
| ableton-vst-presets [2] | Instrument Racks for VST2 and VST3 | Load-confirmed in Live on macOS for u-he (VST3), Vital (VST3) and Arturia (VST2). **Vital's state is plain JSON with an empty controller state, like ours.** Windows untested |
| shaperbox3 converter [6] | Audio Effect Racks with a VST3 effect | A public converter; no test report |
| fxp2adg [7] | Instrument Racks with Rack macros mapped to the plugin | Tested in Live 12.1.10 on macOS with Serum |
| ableton-push-hack [3] | Racks on Push | "Not yet confirmed" on the device |

That is encouraging but thin: no report covers Windows, Live 13 or our plugins.

### 5.2 Evidence on generated Sets

- One tool's generated Sets opened in Live 12.4.16. The same author reports that XML written from memory **crashed Live twice** and that another file was refused as corrupt. His rule: never write a plugin's device XML from nothing, copy it from a Set saved by Live. REPORTED [S] [5]
- A second project gives the same rule: start from a file made by the same Live version, never a newer one. REPORTED [S] [9]
- A plugin in a Set is far bigger than in a Rack: 3,744 lines for one effect, with 128 parameter slots and an automation number for each, which must be unique in the whole Set. VERIFIED [1]

### 5.3 Ableton's position

- Ableton offers its own library that lets apps write Sets. It is aimed at iOS developers, on request, and only writes. REPORTED [A] [A5]
- I found no public description of the file formats and no statement that allows, forbids or supports files made by others. I could not read the licence agreement. Someone should read https://www.ableton.com/eula before we publish generated files. UNKNOWN
- **What to tell people:** "These Racks are made by Common Tone, not by Ableton. If one does not load, tell us, not Ableton."

## 6. Exactly how one of our Racks would look

Example: Thud with its preset "Club kick", all eight macros on the Rack.

I built this file, unpacked it again and checked that the ID and state survive. **It has not been opened in Live.** The frame comes from an empty Rack saved by Live 12.4.15 beta [2].

### 6.1 Outline

```
Ableton                                  version of the Live that saved the frame
└─ GroupDevicePreset
   ├─ Device
   │  └─ InstrumentGroupDevice           (AudioEffectGroupDevice for effects only)
   │     ├─ Branches                     empty in a preset file
   │     ├─ NumVisibleMacroControls = 8
   │     ├─ MacroControls.0 to .15       position of each macro, 0 to 127, decimals allowed
   │     └─ MacroDisplayNames.0 to .15   "Tune", "Punch", ...
   ├─ PresetRef
   ├─ BranchPresets
   │  └─ InstrumentBranchPreset          (AudioEffectBranchPreset for effects only)
   │     ├─ Name = "Club kick"
   │     ├─ DevicePresets
   │     │  ├─ Vst3Preset Id="0"         Thud
   │     │  └─ Vst3Preset Id="1"         next plugin in the chain, if any
   │     ├─ MixerPreset                  volume of the chain
   │     └─ ranges, colours, ZoneSettings
   └─ ReturnBranchPresets                empty
```

### 6.2 The plugin inside

```xml
<Vst3Preset Id="0">
  <OverwriteProtectionNumber Value="3076" />
  <MpeEnabled Value="1" />
  <MpeSettings>
    <ZoneType Value="0" /><FirstNoteChannel Value="1" /><LastNoteChannel Value="15" />
  </MpeSettings>
  <ParameterSettings>
    <PluginParameterSettings Id="0">          <!-- one block per macro, Id 0 to 7 -->
      <Index Value="0" />
      <VisualIndex Value="0" />
      <ParameterId Value="0" />               <!-- our parameter 0 = Tune -->
      <Type Value="PluginFloatParameter" />
      <MacroControlIndex Value="0" />         <!-- Rack macro 1; -1 = not mapped -->
      <MidiControllerRange>
        <MidiControllerRange Id="0"><Min Value="0" /><Max Value="1" /></MidiControllerRange>
      </MidiControllerRange>
      <LomId Value="0" />
    </PluginParameterSettings>
    <!-- 1 Punch, 2 Sweep, 3 Decay, 4 Click, 5 Drive, 6 Tone, 7 Level -->
  </ParameterSettings>
  <IsOn Value="true" />
  <PowerMacroControlIndex Value="-1" />
  <PowerMacroMappingRange><Min Value="64" /><Max Value="127" /></PowerMacroMappingRange>
  <IsFolded Value="false" />
  <StoredAllParameters Value="true" />
  <DeviceLomId Value="0" /><DeviceViewLomId Value="0" />
  <IsOnLomId Value="0" /><ParametersListWrapperLomId Value="0" />
  <Uid>                                       <!-- 2437D532 E4A654DF 82BC3471 C5BCFED6 -->
    <Fields.0 Value="607638834" />
    <Fields.1 Value="-458861345" />
    <Fields.2 Value="-2101595023" />
    <Fields.3 Value="-977469738" />
  </Uid>
  <DeviceType Value="1" />                    <!-- 1 = instrument, 2 = audio effect -->
  <ProcessorState>
7B22666F726D6174223A312C22706172616D73223A7B22636C69636B223A302E33352C22636C6963
6B5F6C656E677468223A342E302C22636C69636B5F6E6F697365223A302E342C22636C69636B5F74
6F6E65223A333230302E302C226375727665223A302E352C226465636179223A3332302E302C2264
72697665223A372E302C2267617465223A302E302C22676C696465223A302E302C22686F6C64223A
32302E302C226B65795F666F6C6C6F77223A302E302C226C6576656C223A2D382E302C2270726573
73223A302E352C2270726573735F746F223A302E302C2270756E6368223A33382E302C22726F6C6C
223A322E302C22736C696465223A302E342C22736C6964655F746F223A302E302C22737765657022
3A34322E302C22746F6E65223A393030302E302C2274756E65223A34382E302C2276656C6F636974
79223A302E357D2C22706C7567696E223A2274687564227D
  </ProcessorState>
  <ControllerState />
  <Name Value="" />
  <PresetRef />
</Vst3Preset>
```

The long block is this text, written as hexadecimal:

```json
{"format":1,"params":{"click":0.35,"click_length":4.0,"click_noise":0.4,"click_tone":3200.0,"curve":0.5,"decay":320.0,"drive":7.0,"gate":0.0,"glide":0.0,"hold":20.0,"key_follow":0.0,"level":-8.0,"press":0.5,"press_to":0.0,"punch":38.0,"roll":2.0,"slide":0.4,"slide_to":0.0,"sweep":42.0,"tone":9000.0,"tune":48.0,"velocity":0.5},"plugin":"thud"}
```

### 6.3 Rules for the values

| Part | Rule |
|---|---|
| `Uid` | The ID cut into four signed whole numbers. Python: `struct.unpack(">4i", uuid.uuid5(uuid.NAMESPACE_DNS, "org.common-tone.thud").bytes)` |
| State | Write **every** parameter, plus `movement` when the preset has it, by calling our own `PluginDef::save`. A later change of a default then does not change old Racks |
| Rack macro | `MacroControls.N/Manual` = knob position from 0 to 1, times 127. For Club kick: Tune 60.809575, Punch 80.433333, Sweep 62.04224, Decay 56.513416, Click 44.45, Drive 29.633333, Tone 107.437019, Level 84.666667. A mapped macro probably overrides the state, so the two must agree (INFERENCE). Live itself saves decimals (VERIFIED) |
| Range of a mapped macro | `Min 0`, `Max 1` for a continuous parameter, because ours run from 0 to 1. Stepped parameters need another type or range. INFERENCE; copy what Live writes |
| Effect | `DeviceType` 2. `MpeEnabled` was 0 in one file saved by Live and 2 in another; its meaning is UNKNOWN |
| Frame | Use one saved by the **oldest** Live we support. An older Live is likely to refuse a file from a newer one. REPORTED [S] [9] |

The macro mapping has good evidence: a Rack saved by Live 12.0.2 with Serum (VST3) stores it in this way. VERIFIED [7]

### 6.4 A kit track as one Rack

I also built "Four on the floor - Kick": Thud "Club kick" followed by Shear "Drum bus headroom", as two `Vst3Preset` blocks numbered 0 and 1. Several devices in one chain is how Racks normally look, but the files I found with that layout hold built-in devices, not VST3 plugins. INFERENCE that it loads.

- The fader level of a kit track can go into the chain volume as `10^(dB/20)`, so -12 dB is 0.251189.
- **A Rack cannot store which track feeds a sidechain.** That setting is outside `Vst3Preset` (VERIFIED [1]). It affects 2 of our 111 kit tracks. Name those Racks so that people know, for example "Bass (choose Kick as sidechain)".
- Each file is about 3 KB. A Rack for each of our roughly 2,300 presets is under 10 MB.

## 7. Ways to get a file into Live

| Way | Works for | Evidence |
|---|---|---|
| Double-click or drag from Live's browser | `.adg`, `.vstpreset` in the User Library | REPORTED [A] |
| Drag from Explorer or Finder onto a Set | `.adg`, `.adv`, `.amxd` | REPORTED [A] [A6]. `.vstpreset` this way: one tool says so [S], not confirmed |
| Drag from another program's window | Should work like Explorer if the program offers a normal file drag | INFERENCE |
| Same, while Live runs as administrator on Windows | **Does not work** | REPORTED [A] [A7]. The fix is to start Live normally |
| Drag a whole `.als` into an open Set | All its tracks arrive with clips, devices and automation. Return tracks must be dragged separately | REPORTED [A] [A8] |
| A Set saved as a template | Appears under Templates | REPORTED [A] [A8] |

**New files in the User Library.**

- On Push, Live found them in about 40 seconds [3]. One Mac tool says to restart Live or wait for its next scan [2]. Tell people: "If you do not see them after a minute, restart Live."
- The folder can be moved. Read its place from Live's `Library.cfg`; `16_installers.md`, section 3, has the rule.
- Live can keep tags for files in small `Ableton Folder Info\*.xmp` files next to them. One tool writes these [2]. This is optional and comes after the Racks load.

## 8. Programs that could load for people

| Route | Create tracks | Load our plugin | Verdict |
|---|---|---|---|
| Max for Live device | Yes (INFERENCE, from its documented commands) | **No.** Its insert command takes built-in devices only (12.3 and later). REPORTED [S], from a copy of the documentation | Good for controlling plugins that are already there |
| Extensions SDK | Yes | **No.** "Third-party plug-ins are not supported", and neither guide lists any way to use the browser. The first is a quote from one public guide, the second is my reading of two [10]. I did not open the SDK itself, so REPORTED [S] | Not for this |
| Control surface script (Python in the User Library, folder `Remote Scripts`) | Yes | **Yes.** It loads any browser item, including Racks and presets. REPORTED [S], tested in Live 12.4 and 13 beta by two projects [4][11] | The only full route |

What a control surface script costs people: they must restart Live, then choose the script in Settings > Tempo & MIDI, where it takes one of the control surface places. It runs inside Live, so a fault in it affects Live, and I found no promise from Ableton that this interface stays the same.

If we build one: answer only to the same computer, refuse requests from web pages (Producer Pal does this by checking the request headers), load only from our own folder, and start switched off. It still cannot choose a sidechain source as far as I could find (UNKNOWN).

## 9. What only a real copy of Live can settle

Do these in order. Stop and look if one fails. Use an empty Set, and save other work first.

| # | Test | What it decides |
|---|---|---|
| 1 | In Live, put Thud on a track, group it into a Rack, map the eight macros, save it as a preset. Send us the `.adg` | **The reference file.** It replaces every guess in section 6. Do it first |
| 2 | Compare it with our generated file | ID, state, macro ranges, `MpeEnabled` |
| 3 | Load a generated Thud Rack. Does the plugin show "Club kick" values and sound the same as the preset? | Whether the main route works. "It appears in the browser" is not enough |
| 4 | Turn a macro. Then pick another preset inside the plugin's own window | Whether mapped macros fight with our preset list. If they do, ship Racks without mapped macros |
| 5 | Load a Rack with two plugins (kit track) and one with effects only | Kits |
| 6 | Copy 100 Racks into the User Library while Live is open | Whether a restart is needed |
| 7 | Do the same with ten `.vstpreset` files, and drag one from Explorer | Whether the second format is dependable on Windows |
| 8 | Load a Rack from Push 3, attached to the computer | Macro names and values on the encoders |
| 9 | Repeat 3 and 5 on macOS, and in Live 13 | One file for all. Live 13 has 32 macros per Rack (VERIFIED in a Live 13 beta Set [4]) |
| 10 | Select several Racks and drop them in the empty area | Whether a kit can become several tracks in one drag |
| 11 | Load a Rack while our plugin is not installed | What people see, so that we can explain it |

**Push 3 without a computer:** it does not officially run our VST3 plugins (01_platform.md, section 9), so these Racks need the computer. Our Max for Live devices are the route there.

## 10. Recommendation

**Step 1. Owner, once:** test 1 above, on Windows, in the oldest Live 12 available. Nothing should be published before tests 1 to 4 pass.

**Step 2. Generator, in our own code:** a build command that reads our presets and kits and writes:

```
User Library\Common Tone\
  Sounds\Thud\Kicks\Club kick.adg
  Effects\Shear\Drum bus headroom.adg
  Kits\Four on the floor\1 Kick.adg
  Kits\Four on the floor\2 Bass.adg
  Kits\Four on the floor\Read me.txt      tempo, sidechains, how to play it
```

- Write it from the format notes here, with a frame from step 1. Do not copy Ableton's own schema files.
- Remove characters from names that Windows does not allow.
- Automatic checks: unpack every file, read the XML, load the state with `PluginDef::load_sound`, and compare every ID with the IDs the built library reports.
- Make Racks with mapped macros the default, because Push then shows eight named controls at once. Fall back to unmapped if test 4 fails.

**Step 3. Installer:** copy that folder after the person agrees, show the place first, keep a list of what was copied, and never touch other files. Removing the suite removes only unchanged files from that list.

**Step 4. Loader window:** list sounds and kits, with search. Each entry can be dragged into Live as a file, or shown in Explorer or Finder. It needs no access to Live's internals. It must not run as administrator, and if a drop does nothing it should say: "Close Live and start it normally, not as administrator."

**Step 5. Whole kits:** build the 28 kits once in a real Live from the Racks, save each as a Set, and ship those as `Kits\<name>\<name>.als`. People drag one file and get all tracks, except returns. The two sidechains should then be stored too, because a Set keeps that setting with the plugin (VERIFIED [1]; that it survives the drag is INFERENCE).

**Later, only if people ask:** the control surface script from section 8.

**Do not:** write `.als` files from nothing, write to Live's databases, use the Extensions SDK for this, or ship `.adg` and `.vstpreset` versions of the same sounds together, because every sound would appear twice.

**How this fits with `14_live_native_integration.md`.** That note puts `.vstpreset` files first, for single presets that Live can search and swap. This note puts Racks first, because they also hold chains and macro names, and because VST3 presets are reported as not browsable from Push, which the owner uses. Both come from the same data, so the generator can write either. Tests 3, 7 and 8 decide which one is shipped for single sounds. Kits need Racks in any case.

## 11. Fallback if generated Racks fail

1. Compare with the reference file from test 1 and correct the difference.
2. If Live still refuses them, use `.vstpreset` for single sounds.
3. If both fail, save Racks from a real Live with the control surface script driving it, and ship those.

The preset list inside each plugin keeps working in every case.

## 12. Sources

Open code, read at the version shown. All MIT unless noted.

- [1] https://github.com/owenbush/ableton-inspector (2ff369a). Three Sets saved by Live 11.3 and 12.2 with 42 VST3 plugins, one Set from Windows
- [2] https://github.com/yanwhite73/ableton-vst-presets (92bcba4)
- [3] https://github.com/federico-pepe/ableton-push-hack (879bd99), `docs/vst3-on-push3.md`. It also describes changing the Push's system software, which we should not recommend
- [4] https://github.com/adamjmurray/producer-pal (44f65e2)
- [5] https://github.com/daitomanabe/als-generator (955c954)
- [6] https://github.com/mamafosho/shaperbox3-fst-adg-converter (cbda520)
- [7] https://github.com/mateuszkowalczyk/fxp2adg (b7cd411)
- [8] https://github.com/idriss-sernn/recycleur-de-sessions (7342b33)
- [9] https://github.com/Hybrid333/ableton-agent-skills (e87bcfd)
- [10] https://github.com/aker-dev/ableton-extension-skill (250c4b4); https://github.com/Ronvaknins/ableton-extensions-skill (7e0eace, licence not checked, read only)
- [11] https://github.com/cardamien/live13cli (2fadb4d)
- clap-wrapper 0.18.0 (MIT), `wrapasvst3_entry.cpp`, `wrapasvst3.cpp`; Steinberg VST3 SDK (MIT), `vstpresetfile.cpp`

Not used as a source of code: janminor/python-vstpreset (GPL-2.0), dreamrec/LivePilot (Business Source License).

Ableton pages, seen only as search extracts:

- [A1] https://www.ableton.com/en/release-notes/live-12/
- [A2] https://www.ableton.com/en/live-manual/12/using-plug-ins/. One extract of this page says that plug-in presets appear only for Audio Units, which contradicts the rest; test 7 settles it
- [A3] https://help.ableton.com/hc/en-us/articles/209776485
- [A4] https://help.ableton.com/hc/en-us/articles/209071729
- [A5] https://help.ableton.com/hc/en-us/articles/206430084 and https://ableton.github.io/export/
- [A6] https://www.ableton.com/en/manual/working-with-instruments-and-effects/
- [A7] https://help.ableton.com/hc/en-us/articles/209072049
- [A8] https://www.ableton.com/en/manual/managing-files-and-sets/ and https://help.ableton.com/hc/en-us/articles/360001830524

Forum posts: [F1] https://forum.ableton.com/viewtopic.php?t=246186, [F2] https://forum.ableton.com/viewtopic.php?t=246384
