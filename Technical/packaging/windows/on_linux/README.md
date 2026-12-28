# The Windows files, built and tried on Linux

GitHub builds the Windows files on Windows, see `.github/workflows/ci.yml`. These scripts make them on a Linux computer, for the days when that is not possible. The result needs nothing that Windows does not have.

**Copy this folder to a place outside the repository first and run it there.** It downloads and builds beside itself, about 4 GB.

```
cp -r Technical/packaging/windows/on_linux /some/empty/folder/work
/some/empty/folder/work/build_windows.sh /path/to/the/repository
/some/empty/folder/work/test_windows.sh
```

| File | What it does |
|---|---|
| `build_windows.sh` | Copies the repository, corrects the VST3 wrapper, compiles with mingw-w64, makes the setup program with Inno Setup under Wine. 40 to 50 minutes with two jobs |
| `test_windows.sh` | Plays all plugins in three hosts under Wine, opens their windows, saves and restores, installs, runs the doctors, removes. `--quick` leaves out the slow validators |
| `host/` | A small VST3 host and a comparison with a Linux build |
| `wine.sh`, `env.sh` | Used by the others |

Needed: Rust with the target `x86_64-pc-windows-gnu`, `gcc-mingw-w64-x86-64-win32`, `python3`, `patch`, Wine 9 (64-bit), `Xvfb`.

`test_windows.sh` also wants three things that it does not fetch itself: Python for Windows in `python/tools` (package `python` 3.13.9 from nuget.org, with `pedalboard` and `numpy`), and, without `--quick`, `pv/pluginval.exe` and `cv/clap-validator.exe`.

**What this does not show.** Wine is not Windows and none of the hosts is Live. The files are not signed, and they differ from those that Microsoft's compiler makes: they use `msvcrt.dll`, and a crash report shows no function names.
