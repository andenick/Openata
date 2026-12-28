# 16. Installers, loader, signing and package managers

Research date: 2026-12-28.

## How to read the tags

- **VERIFIED**: I read the primary source (official document, source file or specification).
- **REPORTED**: search digest of a page I could not open, or a forum, blog or third-party project.
- **MEMORY**: general knowledge, not checked. **INFERENCE**: my reasoning. **UNKNOWN**: not established.

**Access limits.** The network settings refused `ableton.com`, `jrsoftware.org`, `signpath.org`, `learn.microsoft.com`, `support.apple.com` and `docs.brew.sh`. Microsoft, Homebrew, Inno Setup, WiX, NSIS and Steinberg publish the same texts on GitHub, and I read those. Ableton, SignPath, Certum and Apple's support pages were reached only through search digests, so **no claim about Live here is VERIFIED**. Nothing was built, installed or run in Live, on Windows, on macOS or under Wine for this file.

## 1. Recommendation

| System | Ship | Why |
|---|---|---|
| Windows | One **Inno Setup** `Setup.exe`, administrator install, plus the present ZIP | Live's documented VST3 folder is under `Program Files`, which needs administrator rights. Inno is already on GitHub's Windows machines, free, scriptable, and winget knows it |
| macOS | One **`.pkg`** (`pkgbuild` + `productbuild`), universal, with a choice of VST3, CLAP, Audio Units and programs | Approving one package beats approving about 70 separate files; it can be signed, notarised and stapled |
| Linux | A **`.tar.gz` with `install.sh`** for one user, then a **`.deb`** | No administrator rights and works on every distribution. The `.deb` adds clean updates and removal |
| All | A small **loader**, "Common Tone Setup", run as the ordinary user after the installer | An administrator installer must not touch a person's own folders (Inno's documentation says so), and Max for Live devices belong exactly there |

**Order of work**

1. Unsigned installers with checksums and GitHub build attestations. Say plainly on the download page that they are unsigned and what the person will see.
2. First public release. Then apply to **SignPath Foundation** (free Windows signing).
3. Join the **Apple Developer Program** (99 USD a year) as soon as Mac users are meant to install this. There is no free route for a private person.
4. winget after signing. Homebrew after notarising.

**The one finding that matters most.** On Windows 11 PCs where **Smart App Control** is on, unsigned plugins are blocked when the host loads them, not only the installer when it is started. There is no per-file exception. An installer cannot fix that. Only signing the plugin files themselves can (section 6).

## 2. Plugin folders

### 2.1 What the format owners say

| Format | System | One user | Everyone | Tag |
|---|---|---|---|---|
| VST3 | Windows, 64-bit | `%LOCALAPPDATA%\Programs\Common\VST3` | `C:\Program Files\Common Files\VST3` | VERIFIED [1] |
| VST3 | macOS | `~/Library/Audio/Plug-Ins/VST3` | `/Library/Audio/Plug-Ins/VST3` | VERIFIED [1] |
| VST3 | Linux | `~/.vst3` | `/usr/lib/vst3`, `/usr/local/lib/vst3` | VERIFIED [1] |
| CLAP | Windows | `%LOCALAPPDATA%\Programs\Common\CLAP` | `%COMMONPROGRAMFILES%\CLAP` | VERIFIED [2] |
| CLAP | macOS | `~/Library/Audio/Plug-Ins/CLAP` | `/Library/Audio/Plug-Ins/CLAP` | VERIFIED [2] |
| CLAP | Linux | `~/.clap` | `/usr/lib/clap` | VERIFIED [2] |
| AU | macOS | `~/Library/Audio/Plug-Ins/Components` | `/Library/Audio/Plug-Ins/Components` | REPORTED [3] |

- **The user's copy wins.** Steinberg: the first plugin found, in the order user, system, application, has to be used. VERIFIED [1]. So an old copy in a user folder hides a newer one in the system folder. The installer or loader must look for both.
- Steinberg calls the Windows user folder "mainly used for development". Hosts search all folders recursively. VERIFIED [1].
- CLAP hosts must also read the variable `CLAP_PATH`. VERIFIED [2].
- On Windows a VST3 is a folder: `CommonTone.vst3\Contents\x86_64-win\CommonTone.vst3`. The single-file form is deprecated. VERIFIED [4]. `bundle.py` already does it right.
- `C:\Program Files (x86)\Common Files\VST3` is for 32-bit plugins. Never use it.

### 2.2 What Live scans

| Question | Answer | Tag |
|---|---|---|
| Straight after Live is installed | **Nothing.** The Live 12 manual: no plug-ins appear until you activate your plug-in sources, with *Activate* in the browser or in Settings > Plug-Ins. Two plugin makers claim other defaults and contradict each other | REPORTED [5][6][7] |
| Windows, *Use VST3 Plug-In System Folders* on | `C:\Program Files\Common Files\VST3` only | REPORTED [5][8] |
| Windows user folder in `%LOCALAPPDATA%` | Not listed by Ableton. One forum post says Reaper and Bitwig scan it and Live does not. **Treat as not scanned** | REPORTED [9] |
| macOS, *VST3 System Folders* on | Manual: both `/Library/...` and `~/Library/...`. The help article names only `/Library` and tells people to look in the other for missing plugins | REPORTED [5][10] |
| macOS, *Use Audio Units v2* on | Both `Components` folders, through macOS itself | REPORTED [3][10] |
| *VST3 Custom Folder* | One extra folder. Off in the normal setup. Must not be the system folder or the VST2 folder. One third-party guide says it does not work for VST3 | REPORTED [8][11] |
| CLAP | Not loaded by Live (file 01) | REPORTED |
| New plugins while Live is open | Not noticed until the next start or a click on *Rescan* | REPORTED [5] |
| Full rescan | Hold Alt (Windows) or Option (macOS) and click *Rescan* | REPORTED [12] |
| Live 13 beta | No change to folders or settings found. Absence is not proof | UNKNOWN |

**Decisions**

- Windows: install for everyone. Do not offer "only for me", because Live would not find the plugins. Somebody without administrator rights can unpack the ZIP and point Live's VST3 Custom Folder at it; label that route untested.
- macOS: install to `/Library`. Both sources agree on it.
- Always end with the same three steps: Settings > Plug-Ins, VST3 System Folders **On**, **Rescan**.

### 2.3 Proof that Live saw the plugins

Live writes `PluginScanner.txt` in its settings folder, with lines such as `VST3: scanning plugins in "/path" (user)`, and `finished scanning plugins` at the end. REPORTED by two independent projects [13][14]. A loader can read that log and tell the person what really happened. Our own log lines are needed before relying on the wording: get one file from the owner's PC.

Live's own switches are in `Preferences.cfg`, a binary file [13]. **Never write to it, to `Library.cfg` or to Live's databases.** Show the steps instead.

## 3. The User Library

### 3.1 Where it is

| | Default | Live's settings folder |
|---|---|---|
| Windows | `Documents\Ableton\User Library` | `%APPDATA%\Ableton\Live <version>\Preferences` |
| macOS | `~/Music/Ableton/User Library` | `~/Library/Preferences/Ableton/Live <version>` |

REPORTED [15][16]. People can move it in Settings > Library.

### 3.2 Finding a moved one without guessing

Live stores the place in `Library.cfg`, an XML file. A real file from Live 9.5, VERIFIED [17]:

```xml
<UserLibrary><LibraryProject>
  <ProjectName Value="User Library" />
  <DisplayName Value="/Users/.../Music/Ableton/User Library" />
  <ProjectPath Value="/Users/.../Music/Ableton/" />
</LibraryProject></UserLibrary>
```

**The folder is `ProjectPath` joined with `ProjectName`.** Two unrelated open-source projects read it the same way, and one of them (MIT) says the layout holds for Live 10 to 12. VERIFIED that their code does this [18][19]; not checked on a Live 12 or 13 file.

Rule for the loader:

1. List every `Live *` settings folder. Sort by version **number**, not as text: as text, 12.4.9 comes after 12.4.16 (checked). Each update, and each beta, may start a new folder [14].
2. Read `Library.cfg` with an XML parser, not a text search: names may hold `&amp;` or umlauts. I tried this rule in a short script on the Live 9.5 file and on made-up variants (moved folder with an umlaut and an ampersand, missing entry, missing folder); it gave the right answer each time.
3. Keep only folders that exist now. An unplugged drive must lead to a question, not to a new folder in the default place.
4. One answer: show it and ask for a click. Several different answers: show them all and let the person choose. None: use the default only if it exists, otherwise *Browse*, with the hint "In Live: Settings > Library".
5. For the Windows default, ask Windows for the Documents folder. Do not add `Documents` to the home folder: OneDrive can move it. REPORTED [20].

### 3.3 Folders inside it

| Device | Folder | Tag |
|---|---|---|
| Audio effect, instrument, MIDI effect | `Presets/Audio Effects/Max Audio Effect`, `Presets/Instruments/Max Instrument`, `Presets/MIDI Effects/Max MIDI Effect` | REPORTED [21] |
| MIDI Tools | `MIDI Tools/Max Generators`, `MIDI Tools/Max Transformations` in the manual. A help article says `Generators` and `Transformations`. **Test which one works** | REPORTED [21][22] |

- Fallback that needs no search at all: put the devices in one fixed folder and let the person add it under *Places* in Live's browser. The manual says MIDI Tools are found there too. REPORTED [21].
- A Live Pack (`.alp`) would be Ableton's own way, installed by double-click, but only Live itself can make one. REPORTED [23]. Not possible in the build; the owner could make one by hand later.
- Max for Live comes with Suite, or as an add-on to Standard (REPORTED [21]). The loader should say so and not treat a missing Max as a fault.
- Push 3 on its own: no installer can reach it. Copy the devices to the Push in Live's browser (file 01).

## 4. Installer tools

| Tool | Licence | For | Against | Verdict |
|---|---|---|---|---|
| **Inno Setup** | Own permissive licence, commercial use allowed; the author asks commercial users to buy one. VERIFIED [24] | 6.7.1 is preinstalled on GitHub's Windows images, VERIFIED [25]. Silent mode, uninstaller, exit codes, signs its own uninstaller | Windows only to build | **Use** |
| NSIS | zlib/libpng; its LZMA part is CPL with an exception for installers. VERIFIED [26] | Small, builds on Linux too | Not listed on the Windows image, more hand-written code | Reserve |
| WiX (MSI) | MS-RL; ready-made builds need a maintenance fee only from users who earn from it and take 10,000 USD a year or more. VERIFIED [27] | Company deployment | Much more work for no gain here | No |
| `pkgbuild`, `productbuild` | Part of Apple's tools | Standard package, choices, signing, command-line install | No uninstaller | **Use** |
| DMG | `hdiutil`, Apple | Familiar | Plugins must be dragged to several hidden folders; each file keeps its quarantine mark (MEMORY) | No |
| `rcodesign` | MPL-2.0 (MEMORY) | Signs and notarises `.pkg` from Linux. VERIFIED [28] | Not Apple's own tool | Reserve |
| Tarball + script | ours | One user, no rights, any distribution | No automatic updates | **Use** |
| `dpkg-deb` | GPL as a tool; does not touch our files (INFERENCE) | Present on GitHub's Linux machines | Debian and Ubuntu family only | **Use, second** |

### 4.1 Settings that are easy to get wrong

**Inno Setup.** All VERIFIED in its documentation [29]:

- `PrivilegesRequired=admin`, `ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`. The last two also admit Windows on ARM, where Live runs as an x64 program (file 01).
- `{commoncf64}\VST3` and `{commoncf64}\CLAP` for the plugins.
- **`CloseApplicationsFilter` only watches `*.exe,*.dll,*.chm` by default.** Our files end in `.vst3` and `.clap`, so Setup would not notice that Live is using them. Set `*.*` or name the endings.
- **A silent install closes programs that use the files, unless told not to.** That could close Live with an unsaved Set. Set `CloseApplications=no` and `RestartApplications=no`, and check ourselves in `PrepareToInstall`: if a file is in use, say which program to close. In silent mode Setup then ends with exit code 7.
- `/VERYSILENT` may restart the PC without asking. Document it only together with `/SUPPRESSMSGBOXES /NORESTART`.
- Do not use `{userdocs}` or `{localappdata}` here. If somebody types another person's administrator password, they point to the wrong person. Start the loader from the last page with `runasoriginaluser`.

**macOS package**

- Set `BundleIsRelocatable` to false in the component list (`--root` with `--component-plist`). Otherwise the installer may update a copy it finds elsewhere, for example in a developer's build folder. REPORTED [30]; one MIT-licensed plugin template does this for its program [31].
- `domains`: `enable_localSystem="true"`, the other two `false`. If the entry is missing, installing onto any disk is allowed. VERIFIED [32].
- Sign plugins and programs first, then the package, then notarise and staple only the outermost file. VERIFIED [33].
- Audio Units mean one component per plugin, about 70 copies of the shared code. Make them a separate choice and measure the size before deciding whether they are on by default.

**Linux**

- Copy to a new name in the same folder, then rename over the old file. Overwriting a loaded library in place can crash the host (MEMORY).
- Building on Ubuntu 22.04 requires glibc 2.35 or newer on the user's side (MEMORY). GitHub supports only recent image versions, and 24.04 and 26.04 already exist, so 22.04 will go. A container with Ubuntu 22.04 keeps the old floor (INFERENCE).

## 5. The loader

"Loader" is not defined in the request. I read it as: *the thing that makes sure Live really loads the suite.* Proposal: one program, "Common Tone Setup", with a small window, also usable as a command. No administrator rights and no network.

1. **Check.** Is the VST3 in the right folder, which version, is there a second copy that hides it, is the CLAP there, are the Audio Units there.
2. **Max for Live.** Find the User Library (3.2), show it, copy after a click. Keep a list of what was copied with a checksum of each file.
3. **Live.** Show the three steps, then read `PluginScanner.txt` and report "Live found Common Tone" or what it says instead.
4. **Extras.** Buttons for the camera program and the agent connection. Both stay off until chosen.
5. **New version.** A button that opens the release page in the browser. No automatic question to any server.
6. **Remove.** Delete what is on the list in step 2, but keep devices the person has changed, and say so.

Start it from the last page of the Windows installer, from the Start menu, from `/Applications` on a Mac, and with `common-tone setup` on Linux.

## 6. Signing: what people see

### 6.1 Windows without a signature

| Guard | What happens | Tag |
|---|---|---|
| **SmartScreen** (downloaded files) | "Windows protected your PC"; the person must choose to run it anyway. Company rules can forbid that. Unsigned files start from zero with **every new version** | VERIFIED [34] |
| **Smart App Control** (Windows 11) | Unsigned code that Microsoft's service does not know is blocked, programs and libraries alike, **whether downloaded or not**. That includes plugin files when a host loads them. No exception per program | VERIFIED [34][35]; plugins: REPORTED [37]; no exception: REPORTED [36] |
| User Account Control | "Unknown publisher" in the yellow window | MEMORY |

- Smart App Control starts in a trial mode after a clean Windows install and turns itself on or off depending on how the PC is used. VERIFIED [35]. It blocked many VST3 plugins in Cubase on a new Windows 11 PC. REPORTED [37]. No report naming Live was found, but the mechanism does not depend on the host.
- Live 13 needs Windows 11 24H2 (file 01), so every Live 13 user on Windows has a system that can run it (INFERENCE).
- **Never advise switching it off.** The honest text is: "If Smart App Control is on, Windows will block this version. We are applying for a signature."
- To see its state: Settings > Windows Security > App and Browser Control. **The owner should look there first.** It decides whether unsigned builds can run on that PC at all.

### 6.2 Windows with a signature

- Smart App Control lets signed code run if the certificate comes from a trusted authority and uses RSA, not elliptic curves. VERIFIED [35][38].
- SmartScreen can still warn at first. It can take weeks and hundreds of installs, but the reputation can then carry over to new versions. Expensive EV certificates lost their advantage in 2024. VERIFIED [34][39].
- **Sign the inner files too:** the `.vst3` binary, the `.clap` and both programs first, then build Setup with Inno's `SignTool`, which also signs the uninstaller. Unsigned temporary copies can be blocked by security software. VERIFIED [29]. Microsoft's signing action filters by ending (`exe,dll`): add `vst3,clap` and test that they are accepted.

| Way to sign | Cost | Who can | Name shown | Tag |
|---|---|---|---|---|
| **SignPath Foundation** | Free | Open-source projects: approved licence, no closed parts, **already released** in the form to be signed, some reputation, two-factor login, a signing policy and privacy text on the project page, uninstaller, each release approved by hand | SignPath Foundation | REPORTED [40][41] |
| Azure Artifact Signing (formerly Trusted Signing) | About 9.99 USD a month, plus a paid Azure account | **Private persons only in the USA and Canada.** Organisations in more countries | Legal name, town and country | VERIFIED [39][42] |
| Certum Open Source, cloud | About 49 EUR a year | Private persons, non-commercial open source | "Open Source Developer" and the name | REPORTED [43] |
| Ordinary certificate | 150 to 300 USD a year, key in hardware | Worldwide | Verified name | VERIFIED [39] |
| Microsoft Store | Free signing for MSIX | Not suited: plugins must reach a shared folder that other programs read (INFERENCE) | | VERIFIED [39] |

SignPath is the best fit: free, no private name on the certificate, made for this. Its limit is the condition "already released", so the first release will be unsigned. Certum's cloud signing uses codes from a phone app, which fits badly with automatic builds. REPORTED [43].

### 6.3 macOS

- Since macOS 15, Control-click no longer gets past Gatekeeper. The person must go to System Settings > Privacy & Security. VERIFIED [44]. *Open Anyway* is offered for about an hour after the attempt. REPORTED [45].
- Since macOS 10.15, apps load downloaded plugins only if they are notarised or approved one by one. VERIFIED [46]. Forum users report that *Open Anyway* does not work for loose plugins, but does for an installer package. REPORTED [47].
- Files installed by a package were not quarantined in a 2021 test. REPORTED [48]. So an unsigned `.pkg` needs one approval instead of about 70. **Test on a current macOS.**
- Do not tell people to remove quarantine marks in the Terminal or to switch Gatekeeper off. Apple says overriding is the most common way Macs get infected [45]. Name the risk, give the checksum.
- Notarising needs the Apple Developer Program: 99 USD a year. The fee waiver excludes private persons and one-person businesses. VERIFIED [49]. The certificates carry the member's legal name (MEMORY), so it becomes public.
- Notarising needs the hardened runtime and a secure time stamp. VERIFIED [46].
- One developer reports that macOS 26.3 rejected a correctly notarised package. REPORTED [50]. Test the real download, not only the file on the build machine.

### 6.4 What the owner would have to do

Only the owner can do these, because they need a person's identity, money or accounts. Keys go into GitHub's encrypted secrets, never into the repository or a chat.

**SignPath**
1. Publish the first release on GitHub. Switch on two-factor login.
2. Add a page "Code signing policy" with the sentence SignPath asks for and the privacy text: nothing is sent, the camera picture never leaves the program.
3. Apply at signpath.org. Waiting time UNKNOWN.
4. After acceptance, connect the repository and approve each release by a click.

**Apple**
1. Join the Apple Developer Program as an individual with the legal name, 99 USD a year.
2. Make two certificates: *Developer ID Application* and *Developer ID Installer*. Only the account holder can; up to five of each. VERIFIED [51].
3. Make a key for the notary service. Put everything into GitHub secrets.

**If SignPath says no:** Azure for someone living in the USA or Canada, otherwise Certum.

**Free, at once, no account:** `SHA256SUMS` (already in `release.yml`, for the ZIP files) and GitHub build attestations, which prove that a file was built by this repository. Free for public repositories. VERIFIED [52]. Neither changes what Windows or macOS shows.

## 7. Updates while Live is open, removing, silent use

| | Windows | macOS | Linux |
|---|---|---|---|
| Live or another host has the plugin open | Windows locks the file. Check, name the program, stop. Never force it closed | Apple's Installer replaces safely, VERIFIED [53]. Live keeps the old version until restarted (INFERENCE) | Rename over the old file, restart the host |
| Any own copy script | Say "close Live" | Write a new file and swap it in. Overwriting signed code in place can crash it. VERIFIED [53] | as above |
| Old copies elsewhere | Look in `%LOCALAPPDATA%\Programs\Common\CLAP` and `\VST3`: `install.py` puts the CLAP there | Look in `~/Library/Audio/Plug-Ins`: `install.py` puts everything there, and it would hide the package's newer version | `~/.vst3`, `~/.clap` against `/usr/lib` |
| Remove | Entry in *Installed apps*, made by Inno | Own script or button: a package has no uninstaller. End with `pkgutil --forget` | `install.sh --remove`, or `apt remove` |
| Silent | `Setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART` | `sudo installer -pkg file.pkg -target /` (MEMORY) | `install.sh --yes`, `apt install ./file.deb` |

Never remove without asking: the person's presets, renders and settings in the Common Tone folder, or changed Max devices. A removed plugin also leaves gaps in old Sets; the uninstaller should say so.

## 8. False virus alarms

- Common with unsigned Inno installers. REPORTED [54]. Signing helps, slowly.
- Avoid what looks suspicious: no packed or encrypted programs, no downloading during setup, no starting with Windows, no change to security settings (INFERENCE).
- Fill in product name, version and publisher in every Windows file. SignPath-ready projects do this too [41].
- If Defender flags a release: send the file through Microsoft's form (`microsoft.com/wdsi/filesubmission`). VERIFIED as the documented way [55]. Never tell people to make an exception.

## 9. winget and Homebrew

**winget.** VERIFIED [55]: a request to Microsoft's public list with the address of the installer and its checksum. It must install silently, for administrators and others, and pass several virus scanners. If a scanner maker cannot clear a false alarm, the entry is refused. A signature is not listed as a condition. The Surge XT synthesiser is there as an Inno installer straight from GitHub releases [56], so the route works for plugins. Do it after signing, or false alarms will waste time. The owner submits from their own GitHub account.

**Homebrew.** The official list accepts only software that passes Gatekeeper and is well known enough. VERIFIED [57]. Casks that fail were to be disabled from 1 September 2026; the outcome was not checked. REPORTED [58]. It has entries for VST3 and Audio Units, none was found for CLAP [59], so point it at the `.pkg`. An own list ("tap") is possible, but unsigned files stay blocked there too. Wait for notarising.

## 10. What is missing in the present scripts

Found by reading `bundle.py`, `install.py`, `ci.yml` and `release.yml`:

1. **Windows builds may need a Microsoft runtime that is not there.** Rust links it dynamically by default and offers `-C target-feature=+crt-static`. VERIFIED [60]. The repository does not set it. On a fresh PC the plugin might not load at all (INFERENCE). Build statically, or check the built file for `VCRUNTIME140.dll` and `MSVCP140.dll` in the workflow.
2. **`common-tone-camera` is not packaged** by `bundle.py` or the workflow. On macOS it should be an `.app`, so that macOS can show its name when asking for the camera.
3. `install.py` assumes `Documents` in the home folder and the default User Library. Use 3.2.
4. `install.py` and an installer would leave two copies in different folders (section 7).
5. The macOS signing call lacks `--options runtime --timestamp`, which notarising needs.
6. The release holds only ZIP files: no installers, no attestations. `SHA256SUMS` covers `*.zip` only and must include the installers.
7. `CAMERA.md` tells people to choose "Run anyway". Add what Smart App Control does and the checksum.

## 11. Tests

| Where | What |
|---|---|
| Workflow, Windows | Build Setup, install silently, look for every file, run `clap-validator` and `pluginval` on the **installed** copy, install again over it, hold a file open and expect exit code 7, remove, look for leftovers |
| Workflow, macOS | `installer -pkg`, check paths and versions, `auval`, remove; once signed also `spctl` and `stapler validate` |
| Workflow, Linux | Tarball in an empty home folder, `.deb` in a clean container |
| Wine | Only a first check of file placement and removal. It says nothing about SmartScreen, Smart App Control, administrator prompts or Live |
| Unit tests | User Library rule with files from Live 11, 12 and 13, OneDrive, two versions that disagree, unplugged drive |
| Real machines | Owner's PC: state of Smart App Control, download through a browser, install, rescan, `PluginScanner.txt`, update with Live open, remove. A Mac with current macOS: the `.pkg` downloaded through Safari |

**Three files from the owner's PC would replace most REPORTED tags about Live:** `Library.cfg` and `PluginScanner.txt` from `%APPDATA%\Ableton\Live <version>\Preferences`, and a picture of Settings > Plug-Ins. They contain the Windows user name and folder names: look through them first and do not commit them.

## Sources

Read directly
- [1] Steinberg, plug-in locations: https://github.com/steinbergmedia/vst3_dev_portal/blob/main/src/pages/Technical+Documentation/Locations+Format/Plugin+Locations.md
- [2] CLAP, `entry.h`: https://github.com/free-audio/clap/blob/main/include/clap/entry.h
- [4] Steinberg, plug-in format: https://github.com/steinbergmedia/vst3_dev_portal/blob/main/src/pages/Technical+Documentation/Locations+Format/Plugin+Format.md
- [14] superhighfives/music, setup notes: https://github.com/superhighfives/music (`setup/README.md`, `setup/music-library.md`)
- [17] `Library.cfg` from Live 9.5: https://github.com/moofit/Scripts/blob/master/ableton_live_9/Library.cfg
- [18] ableton-mcp (MIT), `MCP_Server/remote_script_install.py`: https://github.com/ahujasid/ableton-mcp
- [19] superhighfives/music, `tools/extensions/ambient/src/extension.ts`, function `userLibrary`
- [24] Inno Setup licence: https://github.com/jrsoftware/issrc/blob/main/license.txt
- [25] GitHub Windows image: https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md
- [26] NSIS licence: https://github.com/NSIS-Dev/nsis/blob/master/COPYING
- [27] WiX licence and maintenance fee: https://github.com/wixtoolset/wix (`LICENSE.TXT`, `OSMFEULA.txt`)
- [28] rcodesign: https://github.com/indygreg/apple-platform-rs/tree/main/apple-codesign
- [29] Inno Setup documentation: https://github.com/jrsoftware/issrc/blob/main/ISHelp/isetup.xml
- [31] Pamplejuce (MIT), workflow: https://github.com/sudara/pamplejuce
- [32] Apple, distribution XML: https://developer.apple.com/library/archive/documentation/DeveloperTools/Reference/DistributionDefinitionRef/Chapters/Distribution_XML_Ref.html
- [33] Apple, packaging Mac software: https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution
- [34] Microsoft, SmartScreen reputation: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/package-and-deploy/smartscreen-reputation.md
- [35] Microsoft, Smart App Control: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/develop/smart-app-control/overview.md
- [38] Microsoft, signing for Smart App Control: same folder, `code-signing-for-smart-app-control.md`
- [39] Microsoft, code signing options: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/apps/package-and-deploy/code-signing-options.md
- [41] One project's checklist against SignPath's conditions (third party): https://github.com/tnunamak/clawmeter/blob/main/docs/signpath-readiness.md
- [42] Azure Artifact Signing, quickstart and FAQ: https://github.com/MicrosoftDocs/azure-docs/tree/main/articles/artifact-signing
- [44] Apple, macOS Sequoia change: https://developer.apple.com/news/?id=saqachfa
- [46] Apple, notarising: https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution
- [49] Apple, enrolment and fee waiver: https://developer.apple.com/help/account/membership/program-enrollment/ and https://developer.apple.com/help/account/membership/fee-waivers/
- [51] Apple, Developer ID certificates: https://developer.apple.com/help/account/certificates/create-developer-id-certificates/
- [52] GitHub build attestations: https://github.com/actions/attest-build-provenance
- [53] Apple, updating Mac software: https://developer.apple.com/documentation/security/updating-mac-software
- [55] Microsoft, winget repository rules: https://github.com/MicrosoftDocs/windows-dev-docs/blob/docs/hub/package-manager/package/repository.md
- [56] Surge XT in winget: https://github.com/microsoft/winget-pkgs/tree/master/manifests/s/SurgeSynth/SurgeXT
- [57] Homebrew, acceptable casks: https://github.com/Homebrew/brew/blob/main/docs/Acceptable-Casks.md
- [59] Homebrew, cask cookbook: https://github.com/Homebrew/brew/blob/main/docs/Cask-Cookbook.md
- [60] Rust reference, linkage: https://github.com/rust-lang/reference/blob/master/src/linkage.md

Search digests only, pages not read
- [3] Apple, where Audio Units are: https://support.apple.com/en-us/102239
- [5] Live 12 manual, plug-ins: https://www.ableton.com/en/live-manual/12/using-plug-ins/
- [6] Spitfire Audio: https://support.spitfireaudio.com/en/articles/11816153
- [7] Soundtoys: https://support.soundtoys.com/article/48-ableton-live-blacklist-guide
- [8] Ableton, VST on Windows: https://help.ableton.com/hc/en-us/articles/209071729 and tips: https://help.ableton.com/hc/en-us/articles/5232428442002
- [9] Forum post on folders per host: https://forum.image-line.com/viewtopic.php?p=2075782
- [10] Ableton, AU and VST on macOS: https://help.ableton.com/hc/en-us/articles/209068929
- [11] Third-party guide: https://www.audeobox.com/learn/ableton/how-to-install-plugins-in-ableton/ (attribution uncertain: the digest did not link the statement to one page)
- [12] Sonnox: https://support.sonnox.com/support/solutions/articles/22000201335-re-scanning-plug-ins-in-ableton-live
- [13] titraterecords/plug, issue 16 (page summary): https://github.com/titraterecords/plug/issues/16
- [15] Ableton, the browser: https://help.ableton.com/hc/en-us/articles/209774665-The-Live-Browser
- [16] Ableton, resetting the library: https://help.ableton.com/hc/en-us/articles/360009323040
- [20] Microsoft Q&A on OneDrive and Documents: https://learn.microsoft.com/en-us/answers/a/4729757
- [21] Live 12 manual, Max for Live and MIDI Tools: https://www.ableton.com/en/live-manual/12/max-for-live/ and https://www.ableton.com/en/live-manual/12/midi-tools/
- [22] Ableton, third-party MIDI Tools: https://help.ableton.com/hc/en-us/articles/14462716734876-Using-third-party-MIDI-Tools
- [23] Making and installing Packs: https://musicradar.com/how-to/how-to-make-an-ableton-live-pack and https://help.ableton.com/hc/en-us/articles/115001930644
- [30] Relocation: https://scriptingosx.com/2017/05/relocatable-package-installers-and-quickpkg-update/ and https://forum.juce.com/t/mac-installer-overwriting-all-copies-of-app/28508
- [36] Microsoft, Smart App Control questions: https://support.microsoft.com/windows/smart-app-control-faq-285ea03d-fa88-4d56-882e-6698afdb7003
- [37] Steinberg forum: https://forums.steinberg.net/t/windows-11-smart-app-control-blocks-unsigned-vst-3-plug-ins-please-sign-all-your-windows-binaries/1047801
- [40] SignPath Foundation conditions: https://signpath.org/terms (marked as a draft in part)
- [43] Certum: https://shop.certum.eu/code-signing.html and price comparison: https://my-ssl.com/learn/open-source-code-signing-certificate
- [45] Apple, opening apps safely: https://support.apple.com/en-us/102445 and https://support.apple.com/guide/mac-help/mh40616/mac
- [47] JUCE forum: https://forum.juce.com/t/mac-open-anyway-not-working-for-unsigned-mac-vst3/64574
- [48] Eclectic Light, 2021: https://eclecticlight.co/2021/03/16/how-to-slip-unsigned-apps-past-gatekeeper-in-big-sur/
- [50] Apple developer forum: https://developer.apple.com/forums/thread/817887
- [54] Inno Setup group: https://groups.google.com/g/innosetup/c/lvsb2vWhklk
- [58] Homebrew cask change: https://github.com/Homebrew/homebrew-cask/issues/224670 and https://github.com/ivoronin/TomatoBar/issues/102
