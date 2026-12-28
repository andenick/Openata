#!/usr/bin/env python3
"""Make the installer for this system from what bundle.py built.

usage: build.py [windows | macos | linux] [--plugins DIR] [--out DIR] [--allow-missing] ...

windows  CommonTone-<version>-Setup.exe      needs Inno Setup (windows/get-inno.ps1 fetches it)
macos    CommonTone-<version>.pkg            needs Apple's command line tools
linux    CommonTone-<version>-linux-x86_64.tar.xz

What goes in, and where, comes from parts.json. A part that was not built stops this, unless
--allow-missing says that an installer without it is wanted.
"""
import argparse
import os
import platform
import shutil
import subprocess
import sys
import tarfile
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

import devices
from parts import HERE, NAME, PARTS, SYSTEM, Computer, version

ROOT = HERE.parents[1]
DEVICES = ROOT / "Outputs/max_for_live"
VERSION = version()
LICENCES = {
    "LICENSE-MIT": "MIT.txt",
    "LICENSE-APACHE": "Apache 2.0.txt",
    "NOTICE.md": "Notices.txt",
    "Technical/crates/ct-ui/fonts/OFL.txt": "Fonts, Open Font License.txt",
    "Technical/crates/ct-camera/assets/LICENSE": "Hand models, Apache 2.0.txt",
}


def collect(system, plugins, allow_missing):
    """The parts that were built, as [(part, [file, ...])]."""
    ready, missing = [], []
    for p in Computer(system).parts():
        if p["kind"] == "devices":
            files = [DEVICES / kind for kind in devices.KINDS]
        else:
            files = [f for pattern in p["files"][system] for f in sorted([*plugins.glob(pattern), *(DEVICES / "agent").glob(pattern)])[: None if "*" in pattern else 1]]
        # The agent's helper for Max for Live is always there, and useless without the program.
        if any(f.parent != DEVICES / "agent" for f in files):
            ready.append((p, files))
        else:
            missing.append(p)
    if missing:
        text = f"Not built: {', '.join(p['title'] for p in missing)}."
        if not allow_missing or len(ready) < 2:
            sys.exit(f"{text} See Technical/scripts/bundle.py, or use --allow-missing.")
        print(text, "The installer will not have them.")
    return ready


def shipped():
    """The Max for Live devices of this version, as (kind, file)."""
    return [(kind, f) for kind in devices.KINDS for f in sorted((DEVICES / kind).glob("*.amxd"))]


def papers(folder):
    """The guide and the licences, which go along with every installer."""
    (folder / "Licences").mkdir(parents=True)
    shutil.copyfile(ROOT / "Technical/docs/INSTALL.md", folder / "Read me.txt")
    for src, name in LICENCES.items():
        shutil.copyfile(ROOT / src, folder / "Licences" / name)


# ------------------------------------------------------------------------------------ Windows

INNO = {"{ProgramFiles}/Common Tone": "{app}", "{CommonProgramFiles}": "{commoncf64}"}


def inno_folder(p, scope="everyone"):
    text = p["folders"]["windows"][scope]
    for ours_, theirs in INNO.items():
        text = text.replace(ours_, theirs)
    return text.replace("/", "\\")


def win(path):
    """A path as Windows sees it, also when the compiler runs under Wine."""
    return str(path) if os.name == "nt" else "Z:" + str(path).replace("/", "\\")


def pascal(text):
    return "'" + text.replace("'", "''") + "'"


def pascal_list(name, items):
    lines = "".join(f"  L[{i}] := {pascal(x)};\n" for i, x in enumerate(items))
    return f"procedure {name}(var L: TArrayOfString);\nbegin\n  SetArrayLength(L, {len(items)});\n{lines}end;\n"


def inno_parts(ready, paper):
    """The half of the setup script that follows from parts.json."""
    components, files, drops, icons, targets, old, run = [], [], [], [], [], [], []
    vst3 = next((f for p, fs in ready for f in fs if p["id"] == "vst3"), None)
    inner = next((vst3 / "Contents").glob("*-win/*.vst3")) if vst3 else None
    for p, sources in ready:
        ident = p["id"]
        # A plus sign would be read as an option, a quote as an end.
        components.append(f'Name: "{ident}"; Description: "{p["title"]}: {p["note"]}"; Types: full custom')
        dest = inno_folder(p)
        gone = f'Components: not {ident}; Check: HadPart(\'{ident}\')'
        for f in sources:
            if p["kind"] == "devices":
                files.append(f'Source: "{win(f)}\\*.amxd"; DestDir: "{dest}\\{p["files"]["windows"][0]}\\{f.name}"; Components: {ident}; Flags: ignoreversion')
            elif f.is_dir():
                files.append(f'Source: "{win(f)}\\*"; DestDir: "{dest}\\{f.name}"; Components: {ident}; Flags: ignoreversion recursesubdirs createallsubdirs')
                targets += [f"{dest}\\{f.name}\\{x.relative_to(f)}".replace("/", "\\") for x in sorted(f.rglob("*")) if x.is_file()]
                drops.append(f'Type: filesandordirs; Name: "{dest}\\{f.name}"; {gone}')
            else:
                # The CLAP file and the library inside the VST3 are the same. Named twice, it is stored once.
                same = f.suffix == ".clap" and inner and devices.checksum(f) == devices.checksum(inner)
                files.append(f'Source: "{win(inner if same else f)}"; DestDir: "{dest}"; DestName: "{f.name}"; Components: {ident}; Flags: ignoreversion')
                targets.append(f"{dest}\\{f.name}")
                drops.append(f'Type: files; Name: "{dest}\\{f.name}"; {gone}')
            if p["kind"] == "plugin" and "me" in p["folders"]["windows"]:
                old.append(inno_folder(p, "me").replace("{LocalAppData}", "") + f"\\{f.name}")
        if p["kind"] == "devices":
            # One by one: the person may keep devices of their own next to ours.
            top = f'{dest}\\{p["files"]["windows"][0]}'
            drops += [f'Type: files; Name: "{top}\\{kind}\\{f.name}"; {gone}' for kind, f in shipped()]
            drops += [f'Type: dirifempty; Name: "{f}"; {gone}' for f in [*(f"{top}\\{kind}" for kind in devices.KINDS), top]]
        menu = p.get("menu")
        if menu:
            exe = f"{dest}\\{sources[0].name}"
            start = f'Filename: "{exe}"'
            if "console" in menu:
                start = f'Filename: "{{cmd}}"; Parameters: "/k """"{exe}"" {menu["console"]}"""; IconFilename: "{exe}"'
            icons.append(f'Name: "{{group}}\\{menu["name"]}"; {start}; WorkingDir: "{{app}}"; Comment: "{p["note"]}"; Components: {ident}')
            drops.append(f'Type: files; Name: "{{group}}\\{menu["name"]}.lnk"; {gone}')
        if ident == "loader":
            run.append(f'Filename: "{dest}\\{sources[0].name}"; Description: "Open {p["title"]}"; Flags: postinstall nowait skipifsilent runasoriginaluser; Components: {ident}')
    files += [f'Source: "{win(paper)}\\Read me.txt"; DestDir: "{{app}}"; Flags: ignoreversion',
              f'Source: "{win(paper)}\\Licences\\*"; DestDir: "{{app}}\\Licences"; Flags: ignoreversion']
    icons.append(f'Name: "{{group}}\\{NAME}, read me"; Filename: "{{app}}\\Read me.txt"')
    live = PARTS["live"]
    defines = {
        "AppId": "{" + PARTS["windows_app_id"],
        "AppName": NAME,
        "AppVersion": VERSION,
        "DevicesSubfolder": devices.SUB,
        "DevicesRecord": devices.RECORD,
        "DevicesHead": devices.HEAD,
        "DevicesMade": devices.MADE,
        "DevicesSource": "{app}\\Max for Live",
        "LiveSettings": live["settings"]["windows"].replace("{AppData}/", "").replace("/", "\\"),
        "LiveLibrary": live["library"]["windows"].replace("{Documents}/", "").replace("/", "\\"),
    }
    if os.environ.get("GITHUB_REPOSITORY"):
        defines["Url"] = "https://github.com/" + os.environ["GITHUB_REPOSITORY"]
    out = ["; Written by build.py from parts.json. Do not edit."]
    out += [f'#define {k} "{v}"' for k, v in defines.items()]
    for section, lines in (("Components", components), ("Files", files), ("InstallDelete", drops), ("Icons", icons), ("Run", run)):
        out += ["", f"[{section}]", *lines]
    out += ["", "[Code]", pascal_list("ListKinds", list(devices.KINDS.values())), pascal_list("ListKindNames", list(devices.KINDS)),
            pascal_list("ListDevices", [f"{kind}/{f.name}" for kind, f in shipped()]), pascal_list("ListTargets", targets), pascal_list("ListOldCopies", old)]
    return "\n".join(out) + "\n"


def find_iscc(given):
    # Ours before the one on the PATH, which on GitHub's machines is version 6 and does not know our script.
    tries = [given, os.environ.get("COMMON_TONE_ISCC"), ROOT / "tools/inno/tools/ISCC.exe",
             *(Path(os.environ.get(v, "C:/")) / "Inno Setup 7/ISCC.exe" for v in ("ProgramFiles", "ProgramFiles(x86)")), shutil.which("iscc")]
    return next((str(t) for t in tries if t and Path(t).exists()), None) or sys.exit("Inno Setup was not found. Run Technical/packaging/windows/get-inno.ps1, or give --iscc PATH.")


def windows(ready, work, out, o):
    papers(work / "papers")
    script = work / "parts.iss"
    # With a mark at the start, because the compiler reads other files in the PC's own old alphabet.
    script.write_text(inno_parts(ready, work / "papers"), encoding="utf-8-sig")
    name = f"CommonTone-{VERSION}-Setup"
    done = out / f"{name}.exe"
    done.unlink(missing_ok=True)
    options = [f"/DParts={win(script)}", f"/O{win(out)}", f"/F{name}", "/Q"]
    if o.uninstaller:
        o.uninstaller.mkdir(parents=True, exist_ok=True)
        options.append(f"/DUninstallerDir={win(o.uninstaller.resolve())}")
    wine = [os.environ["COMMON_TONE_WINE"]] if os.environ.get("COMMON_TONE_WINE") else []
    r = subprocess.run([*wine, find_iscc(o.iscc), *options, win(HERE / "windows/CommonTone.iss")])
    if r.returncode and o.uninstaller and list(o.uninstaller.glob("*.e*")) and not done.exists():
        print(f"That was as expected. Now sign the file in {o.uninstaller} and run this again. The removal program inside the setup will then be signed too.")
        return None
    if r.returncode:
        sys.exit("Inno Setup could not make the setup program. Its message is above.")
    return done


# ------------------------------------------------------------------------------------ macOS

def shell_parts(system, ready):
    """parts.json for the shell scripts of macOS and Linux, as variables."""
    def quoted(text):
        return "'" + text.replace("'", "'\\''") + "'"

    def menu(p):  # A dash and not nothing, because the shell reads two tabs in a row as one.
        entry = p.get("menu", {"console": ""})
        return "-" if "console" in entry else entry["name"]

    pc = Computer(system, {"Home": "{Home}"})
    rows = [[p["id"], p["kind"], str(pc.folder(p, pc.scope(p, "installer"))), pattern, p["title"], menu(p), p["note"]]
            for p, files in ready for pattern in p["files"][system] if any(f.match(pattern) for f in files) or p["kind"] == "devices"]
    copies = [[str(pc.folder(p, "me")), pattern] for p, _ in ready if p["kind"] == "plugin" for pattern in p["files"][system]]
    kinds = [[name, place] for name, place in devices.KINDS.items()]
    values = {
        "version": VERSION, "sub": devices.SUB, "record": devices.RECORD, "record_head": devices.HEAD, "made_mark": devices.MADE,
        "live_settings": PARTS["live"]["settings"].get(system, ""), "live_library": PARTS["live"]["library"].get(system, ""), "kept": PARTS["kept"][system],
        "identifiers": " ".join(PARTS["identifiers"]),
        # What the packages of this version bring, one file per line.
        "shipped": "\n".join(f"{kind}/{f.name}" for kind, f in shipped()), "units": "\n".join(f.name for p, files in ready if p["id"] == "au" for f in files),
        "papers": "\n".join(["Read me.txt", *(f"Licences/{name}" for name in LICENCES.values())]),
        "table": "\n".join("\t".join(r) for r in rows), "personal": "\n".join("\t".join(r) for r in copies), "kinds": "\n".join("\t".join(r) for r in kinds),
    }
    return "# Written by build.py from parts.json. Do not edit.\n" + "".join(f"{k}={quoted(v)}\n" for k, v in values.items())


def script(src, dst):
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)
    dst.chmod(0o755)


def mac_stage(ready, work):
    """Lays out one folder per package, as it will be on the Mac. Returns [(id, folder on the Mac, part or None)]."""
    mac, table = HERE / "macos", shell_parts("macos", ready)
    support = work / "support/root"
    support.mkdir(parents=True)
    (support / "parts.sh").write_text(table)
    for name in ("devices.sh", "person.sh", "uninstall.sh"):
        script(mac / name, support / name)
    base = work / "base/root"
    papers(base)
    script(mac / "Uninstall Common Tone.command", base / "Uninstall Common Tone.command")
    packages = [("support", "/Library/Application Support/Common Tone", None), ("base", "/Applications/Common Tone", None)]
    for p, files in ready:
        root = work / p["id"] / "root"
        root.mkdir(parents=True)
        for f in files:
            if p["kind"] == "devices":
                shutil.copytree(f, root / p["files"]["macos"][0] / f.name, ignore=lambda d, names: [n for n in names if not n.endswith(".amxd")])
            elif f.is_dir():
                shutil.copytree(f, root / f.name, symlinks=True)
            else:
                shutil.copy2(f, root / f.name)
        packages.append((p["id"], p["folders"]["macos"]["everyone"], p))
    for ident, _, _ in packages:
        if (mac / ident / "postinstall").exists():
            for f in (mac / ident).iterdir():
                script(f, work / ident / "scripts" / f.name)
            (work / ident / "scripts/parts.sh").write_text(table)
            script(mac / "person.sh", work / ident / "scripts/person.sh")
    return packages


def mac_distribution(packages):
    ident = PARTS["identifiers"][0] + "pkg."
    lines = ['<?xml version="1.0" encoding="utf-8"?>', '<installer-gui-script minSpecVersion="2">', f"<title>{escape(NAME)} {VERSION}</title>",
             '<options customize="always" require-scripts="false" hostArchitectures="arm64,x86_64"/>',
             # Without this line the package could be put on any disk, where no program would find it.
             '<domains enable_anywhere="false" enable_currentUserHome="false" enable_localSystem="true"/>',
             '<volume-check><allowed-os-versions><os-version min="11.0"/></allowed-os-versions></volume-check>',
             '<readme file="Read me.txt" mime-type="text/plain"/>', '<conclusion file="conclusion.txt" mime-type="text/plain"/>', "<choices-outline>"]
    shown = [(i, p) for i, _, p in packages if p]
    lines += ['<line choice="base"/>', *(f'<line choice="{i}"/>' for i, _ in shown), "</choices-outline>"]
    lines += [f'<choice id="base" title={quoteattr(NAME)} description="Guide, licences and the program that removes everything" visible="false" start_selected="true">'
              f'<pkg-ref id="{ident}support"/><pkg-ref id="{ident}base"/></choice>']
    lines += [f'<choice id="{i}" title={quoteattr(p["title"])} description={quoteattr(p["note"])} start_selected="{str(p["default"]).lower()}"><pkg-ref id="{ident}{i}"/></choice>' for i, p in shown]
    lines += [f'<pkg-ref id="{ident}{i}" version="{VERSION}" onConclusion="none">{i}.pkg</pkg-ref>' for i, _, _ in packages]
    return "\n".join([*lines, "</installer-gui-script>"]) + "\n"


CONCLUSION = """Common Tone is installed. Now show it to Live:

1. Start Live and open Settings > Plug-Ins.
2. Switch on "Use VST3 Plug-In System Folders".
3. Click Rescan. The plugins are in the browser under Plug-Ins, Common Tone.

To remove everything again, open "Uninstall Common Tone" in Applications > Common Tone.
"""


def macos(ready, work, out, o):
    packages = mac_stage(ready, work)
    (work / "distribution.xml").write_text(mac_distribution(packages), encoding="utf-8")
    papers(work / "resources")
    (work / "resources/conclusion.txt").write_text(CONCLUSION)
    if o.stage_only:
        return work
    for ident, place, _ in packages:
        root, listing = work / ident / "root", work / ident / "components.plist"
        run("pkgbuild", "--analyze", "--root", root, listing)
        fix_components(listing)
        scripts = ["--scripts", work / ident / "scripts"] if (work / ident / "scripts").exists() else []
        run("pkgbuild", "--root", root, "--component-plist", listing, "--install-location", place, *scripts,
            "--identifier", f"{PARTS['identifiers'][0]}pkg.{ident}", "--version", VERSION, "--ownership", "recommended", work / f"{ident}.pkg")
    done = out / f"CommonTone-{VERSION}.pkg"
    # Optional signing: with the name of a "Developer ID Installer" certificate in INSTALLER_IDENTITY.
    who = os.environ.get("INSTALLER_IDENTITY")
    run("productbuild", "--distribution", work / "distribution.xml", "--package-path", work, "--resources", work / "resources",
        *(["--sign", who, "--timestamp"] if who else []), done)
    return done


def fix_components(listing):
    """Installs where we say, even if macOS knows a copy elsewhere, and also over a newer version."""
    import plistlib

    bundles = plistlib.loads(listing.read_bytes())
    for b in bundles:
        b.update(BundleIsRelocatable=False, BundleIsVersionChecked=False, BundleOverwriteAction="upgrade")
    listing.write_bytes(plistlib.dumps(bundles))


def run(*cmd):
    subprocess.run([str(c) for c in cmd], check=True)


# ------------------------------------------------------------------------------------ Linux

def linux(ready, work, out, o):
    machine = platform.machine().lower() if SYSTEM == "linux" else "x86_64"
    name = f"CommonTone-{VERSION}-linux-{machine}"
    top = work / name
    papers(top)
    script(HERE / "linux/install.sh", top / "install.sh")
    (top / "parts.sh").write_text(shell_parts("linux", ready))
    (top / "files").mkdir()
    for _, files in ready:
        for f in files:
            (shutil.copytree if f.is_dir() else shutil.copy2)(f, top / "files" / f.name)
    done = out / f"{name}.tar.xz"
    # The CLAP and the VST3 library are the same; this setting looks far enough back to notice.
    with tarfile.open(done, "w:xz", preset=9) as tar:
        tar.add(top, name, filter=lambda i: i.replace(uid=0, gid=0, uname="", gname="", deep=False))
    return done


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, usage=argparse.SUPPRESS)
    a.add_argument("system", nargs="?", choices=["windows", "macos", "linux"], default=SYSTEM)
    a.add_argument("--plugins", type=Path, default=ROOT / "Outputs/plugins", help="where bundle.py put its results")
    a.add_argument("--out", type=Path, default=ROOT / "Outputs/bundles")
    a.add_argument("--allow-missing", action="store_true")
    a.add_argument("--iscc", type=Path, help="windows: Inno Setup's compiler")
    a.add_argument("--uninstaller", type=Path, help="windows, for signing only: folder for the removal program, which is signed between two runs")
    a.add_argument("--stage-only", action="store_true", help="macos: lay out the package but do not build it")
    o = a.parse_args()
    out, plugins = o.out.resolve(), o.plugins.resolve()
    out.mkdir(parents=True, exist_ok=True)
    work = out / f"work-{o.system}"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir()
    ready = collect(o.system, plugins, o.allow_missing)
    done = {"windows": windows, "macos": macos, "linux": linux}[o.system](ready, work, out, o)
    if done and not o.stage_only:
        shutil.rmtree(work)
        print(f"{done} ({done.stat().st_size / 1e6:.1f} MB)")


if __name__ == "__main__":
    main()
