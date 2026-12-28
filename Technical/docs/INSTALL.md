# Install Common Tone

Common Tone is free. It has no licence keys, and the installers send nothing anywhere: you can install without an internet connection.

**What is tested and what is not.** The Windows setup was only tried under Wine, a program that imitates Windows. The macOS package has not been tried on a Mac yet, only its scripts. The Linux script was tried on Linux. None of it has been tried together with a real Ableton Live. If something goes wrong, please report it.

## Which file

On the release page, take the one for your system.

- Windows 10 and 11: `CommonTone-(version)-Setup.exe`
- macOS 11 or newer: `CommonTone-(version).pkg`
- Linux: `CommonTone-(version)-linux-x86_64.tar.xz`

The parts to choose from:

- **VST3 plugins.** The ones for Ableton Live. You need these.
- **CLAP plugins.** The same plugins for Bitwig, Reaper and others. Live does not use them.
- **Audio Units** (macOS). The same plugins for Logic and GarageBand. Not chosen by default.
- **Max for Live devices** (Windows, macOS). For Live Suite, or Live with Max for Live.
- **Common Tone Loader.** Browse plugins and sounds, and check the installation.
- **Common Tone Camera.** Hand movements in front of a webcam as control.
- **Program for AI agents.** Agents stay locked out until you allow them in a plugin.

## These files are not signed yet

A signature proves who made a file. Certificates cost money or need an application, and Common Tone has none so far. Your computer will therefore warn you. That warning is right: it does not know us. Please leave your computer's protection switched on.

First make sure that your download is the file we published. The release page has a list called `SHA256SUMS` with a long number for every file. Compare it with the number your computer gives you:

- Windows, in the Terminal: `Get-FileHash .\CommonTone-(version)-Setup.exe`
- macOS, in the Terminal: `shasum -a 256 CommonTone-(version).pkg`
- Linux: `sha256sum CommonTone-(version)-linux-x86_64.tar.xz`

If the numbers differ, delete the file.

## Windows

1. Save your work and close Live.
2. Start the setup. Windows may say "Windows protected your PC". "More info" shows the file name and a button to run it. Only do that if the number above was right.
3. Windows asks for administrator rights. Live looks for VST3 plugins in one folder only, and that folder belongs to all people who use the PC.
4. Choose the parts. If you pick a program folder that already holds files, the setup makes its own folder "Common Tone" in it. For the Max for Live devices, the setup shows the User Library that your Live uses. You can pick another folder.
5. Then show the plugins to Live, see below.

**If nothing starts, or Live finds no plugins: Smart App Control.** Some Windows 11 PCs have this extra protection. Look in Windows Security > App & browser control. If it is on, it blocks unsigned plugins, and there is no exception for a single program. Please leave it on. Wait for a signed version.

**If the setup says a file is in use**, a music program is still open. Nothing has been changed at that moment. Close the program and go on.

## macOS

1. Close Live.
2. Open the package. macOS will say that it could not check it. Close that window.
3. Open System Settings > Privacy & Security and scroll down. There is a line about the package with the button "Open Anyway". It is there for about an hour. Only use it if the number above was right.
4. In the installer, "Customise" shows the parts. macOS asks for your password, because the plugins are for all people who use the Mac.
5. At the end you see the User Library that your Live uses, for the Max for Live devices. You can pick another folder or leave them out.
6. Then show the plugins to Live, see below.

## Linux

```
tar -xf CommonTone-(version)-linux-x86_64.tar.xz
cd CommonTone-(version)-linux-x86_64
./install.sh
```

It shows what goes where and asks first. It installs for you alone and needs no administrator rights: plugins in `~/.vst3` and `~/.clap`, programs in `~/.local/bin`. `./install.sh --help` shows more, such as installing only some parts. The files need a system about as new as Ubuntu 22.04.

## Show the plugins to Live

1. Start Live and open Settings > Plug-Ins.
2. Switch on "Use VST3 Plug-In System Folders".
3. Click "Rescan". The plugins are in the browser under Plug-Ins, Common Tone.

The Max for Live devices are in the browser under User Library, in folders called "Common Tone".

**Push 3 without a computer** cannot run plugins, only the Max for Live devices. No installer can reach it. Connect it to Live and copy the devices to it in Live's browser.

## Update

Install the new version over the old one. You need not remove anything first. Your own presets and settings stay. On Windows and Linux, what you do not tick is taken away. The macOS package leaves it where it is.

If you changed one of our Max for Live devices, the update keeps your version. It is renamed to, for example, "Ebb (my version)".

## Remove

- Windows: Settings > Apps > Installed apps > Common Tone > Uninstall.
- macOS: Applications > Common Tone > Uninstall Common Tone. It asks for your password in the Terminal.
- Linux: `sh ~/.local/share/common-tone/install.sh --remove`

This takes away what was installed and nothing else. These stay:

- Your own presets and settings. Windows: `%APPDATA%\Common Tone`. macOS: `~/Library/Application Support/Common Tone`. Linux: `~/.config/Common Tone`. Delete that folder yourself if you no longer want it.
- Max for Live devices that you changed.
- Racks that you made with Common Tone Loader. Take them out in the Loader before you remove it.
- On Linux, a program of somebody else that had the same name as ours. The script renames it to `common-tone.before-common-tone` and says so.

Live Sets that use Common Tone show gaps until you install it again.

## Something is wrong

Open Common Tone Loader. It checks the installation and says what is wrong and what to do. If you have the source code and Python, this does the same check:

```
python3 Technical/scripts/install.py doctor
```

The most common causes:

- **Live does not show the plugins.** Do the three steps under "Show the plugins to Live" again.
- **An old version keeps coming back.** There is a second copy in your own plugin folder. The check names it.
- **The Max for Live devices are missing.** They went to another User Library. In Live, Settings > Library shows the right one. Install again and choose it.

## Where everything goes

Windows:

- VST3: `C:\Program Files\Common Files\VST3\CommonTone.vst3`
- CLAP: `C:\Program Files\Common Files\CLAP\CommonTone.clap`
- Programs: `C:\Program Files\Common Tone`

macOS:

- VST3, CLAP, Audio Units: `/Library/Audio/Plug-Ins`, in `VST3`, `CLAP` and `Components`
- Programs: `/Applications/Common Tone`

In the User Library: `Presets` and `MIDI Tools`, each time in a folder called "Common Tone". The file "Common Tone files.txt" at the top lists what we put there. Updating and removing need it.

## Without questions, for many computers

```
CommonTone-(version)-Setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /COMPONENTS="vst3,m4l" /USERLIBRARY="D:\Music\User Library"
sudo installer -pkg CommonTone-(version).pkg -target /
./install.sh --yes --parts vst3,clap
```

The names of the parts are `vst3`, `clap`, `au`, `m4l`, `loader`, `camera` and `agent`. The Windows setup ends with 0 if all went well, with 7 if a program was using the plugins and nothing was changed, and with 20 if only the Max for Live devices could not be written. To remove silently on Windows, run `unins000.exe` in the program folder with the same first three options. On macOS: `sudo sh "/Library/Application Support/Common Tone/uninstall.sh" --yes`.

## Build it yourself

You need Rust and Python 3.9 or newer.

```
python3 Technical/scripts/bundle.py              # the plugins and the agent program
python3 Technical/scripts/bundle.py --programs   # Loader and Camera
python3 Technical/scripts/install.py             # puts them in place, without an installer
python3 Technical/packaging/build.py             # or: makes the installer for your system
```

On Windows, start the Terminal as administrator for `install.py`, and run `Technical/packaging/windows/get-inno.ps1` once before `build.py`.
