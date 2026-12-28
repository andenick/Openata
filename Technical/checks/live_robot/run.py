"""Test robot for Ableton Live: the commands of the day.

    python run.py <command> [names of plugins] [options]

Without Live:
  install        copies the robot into the User Library (needs --user-library)
  uninstall      takes away exactly what install put there
  prepare        list of our installed plugins, and how they sound without Live
  status         all results in one table
  why            what Live's own log says about the robot and our plugins

With Live open, a new empty Set, and the control surface chosen:
  about          version, edition, open messages, what is missing in this Live
  protect        limiter and a lower volume on the Main track
  a              does Live find our plugins?
  b              does each one load, show its controls, keep its state, go away?
  keep-set       all plugins in one Set, to be saved and opened again by the owner
  keep-compare   after opening: is every control where it was?
  c              instruments: scale and big chords against the same without Live
  d              effects: test sound against the same without Live, and the delay
  e              our Racks and their macros
  f              Max devices (needs --max-index)
  g-automation   does automation in a clip reach the sound?
  g-many         1, 8 and 20 at once (needs --buffer)
  h-gap          the hole in the sound when a plugin changes its delay
  h-watch NAME   notes what Live shows while the owner turns something (--note, --seconds)
  hand NAME      records what the owner plays on Push (--beats)
  hand-all       plays that gesture on every instrument
  listen         loads the sounds of the listening round
  play NUMBER    plays one of them
  answer CHECK KEY VERDICT TEXT   notes what the owner said (keep, change, drop, pass, fail, look)
  stop           stops the song
  undo           one step back in Live's history, directly after a step of the robot
  clean          takes away every track of the robot and what it did to the Main track
  do NAME JSON   one plain command of the robot, for example: do devices "{\\"track\\": 1}"

Every check goes on where it stopped. A plugin that took Live down is not tried again by itself.
"""
import argparse
import getpass
import hashlib
import json
import os
import re
import shutil
import sys

import checks
import offline
from client import LiveGone, RobotError
from results import WORDS, Results
from session import Session, read_json, write_json

HERE = os.path.dirname(os.path.abspath(__file__))
ROBOT = "OpenataTestRobot"
RACKS = "Openata robot test"
SIGN = "Test robot for Ableton Live"


def _sum(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def install(work, user_library, racks=None, say=print):
    """Puts the robot, and our test Racks, into the User Library. Replaces only what it put there."""
    if not os.path.isdir(user_library):
        raise SystemExit("There is no such folder. look_around.ps1 names the User Library.")
    lists = os.path.join(work, "installed.json")
    ours = read_json(lists) if os.path.isfile(lists) else {}
    target = os.path.join(user_library, "Remote Scripts", ROBOT)
    first = os.path.join(target, "__init__.py")
    if os.path.isdir(target) and os.listdir(target):
        text = ""
        if os.path.isfile(first):
            with open(first, encoding="utf-8") as f:
                text = f.read()
        if SIGN not in text:
            raise SystemExit("There is already a folder with this name that is not ours. Nothing was changed.")
    jobs = [(os.path.join(HERE, ROBOT, n), os.path.join(target, n)) for n in sorted(os.listdir(os.path.join(HERE, ROBOT))) if n.endswith(".py")]
    if racks:
        for root, _, files in os.walk(racks):
            jobs += [(os.path.join(root, n), os.path.join(user_library, RACKS, os.path.relpath(root, racks), n)) for n in files if n.endswith((".adg", ".vstpreset"))]
    for source, to in jobs:
        to = os.path.normpath(to)
        if os.path.exists(to) and to not in ours and ROBOT not in to:
            raise SystemExit("A file with this name is there and not ours: %s. Nothing more was changed." % os.path.basename(to))
        os.makedirs(os.path.dirname(to), exist_ok=True)
        shutil.copyfile(source, to)
        ours[to] = _sum(to)
        write_json(lists, ours)
    place = os.path.join(target, "work_folder.txt")
    with open(place, "w", encoding="utf-8") as f:
        f.write(os.path.abspath(work))
    ours[place] = _sum(place)
    write_json(lists, ours)
    say("%d files are in the User Library. Now start Live again and choose %s in Settings > Link, Tempo & MIDI > Control Surface, with Input and Output on None." % (len(ours), ROBOT))


def uninstall(work, say=print):
    lists = os.path.join(work, "installed.json")
    ours, kept = read_json(lists) if os.path.isfile(lists) else {}, 0
    folders = set()
    for path, was in ours.items():
        if os.path.isfile(path):
            if _sum(path) == was:
                os.remove(path)
            else:
                kept += 1
        folders.add(os.path.dirname(path))
    for f in sorted(folders, key=len, reverse=True):
        cache = os.path.join(f, "__pycache__")
        if os.path.basename(f) == ROBOT and os.path.isdir(cache):
            shutil.rmtree(cache)
        while os.path.isdir(f) and not os.listdir(f) and (ROBOT in f or RACKS in f):
            os.rmdir(f)
            f = os.path.dirname(f)
    if ours:
        os.remove(lists)
    say("Taken away." + (" %d files were changed by somebody and stay." % kept if kept else ""))


def prepare(s, rate):
    lib = s.library()
    buffer = s.extra.get("buffer", offline.BLOCK)
    write_json(os.path.join(s.work, "catalogue.json"), offline.catalogue(lib, rate, buffer))
    s._list = None
    todo = s.plugins()
    s.say("%d plugins in %s. Now their sound without Live, some seconds each." % (len(todo), os.path.basename(s.path)))
    r = Results(s.work, "0_without_live", "Our plugins without Live")
    r.about(rate=rate, buffer=buffer)
    for p in todo:
        ref = s.reference(p, rate)
        worst = ref["spread"]
        heard = sum(v[0]["level"] > -80 for v in ref["pieces"].values())
        r.end(p["slug"], "fail" if ref["broken"] or not heard else "pass", [] if heard else ["Silent"], kind=p["kind"], controls=len(p["controls"]), rate=rate, buffer=buffer, delay=ref["latency"], peak_dB=ref["peak"], own_level_dB=worst["level"], own_colour_dB=worst["colour"], own_pitch_cents=worst["cents"])
        s.say("  " + p["slug"])
    s.say("Ready: %s" % r.count())


def status(work, say=print):
    folder = os.path.join(work, "results")
    rows = ["# All results", "", "| Check | " + " | ".join(WORDS.values()) + " |", "|---|" + "---:|" * len(WORDS)]
    bad = []
    for n in sorted(os.listdir(folder)) if os.path.isdir(folder) else []:
        if n.endswith(".json"):
            d = read_json(os.path.join(folder, n))
            count = [sum(v["verdict"] == w for v in d["items"].values()) for w in WORDS]
            rows.append("| [%s](%s) | %s |" % (d["title"], n[:-5] + ".md", " | ".join(map(str, count))))
            bad += ["- %s, %s: %s. %s" % (d["check"], k, WORDS[v["verdict"]], "; ".join(v["notes"])[:200]) for k, v in d["items"].items() if v["verdict"] in ("fail", "crash")]
    text = "\n".join(rows + ["", "## Failures first", ""] + (bad or ["None."])) + "\n"
    if os.path.isdir(folder):
        with open(os.path.join(folder, "ALL.md"), "w", encoding="utf-8") as f:
            f.write(text)
    say(text)


def why(say=print):
    """The lines of Live's log that speak of us. The Windows user name is taken out."""
    base = os.path.join(os.environ.get("APPDATA", ""), "Ableton")
    logs = [os.path.join(base, d, "Preferences", "Log.txt") for d in (os.listdir(base) if os.path.isdir(base) else [])]
    logs = sorted((p for p in logs if os.path.isfile(p)), key=os.path.getmtime)
    if not logs:
        return say("No log of Live was found.")
    with open(logs[-1], encoding="utf-8", errors="replace") as f:
        lines = f.readlines()[-20000:]
    user = getpass.getuser()
    hits = [l.rstrip() for l in lines if re.search(r"RemoteScriptError|OpenataTestRobot|Common ?Tone|Openata", l)]
    for l in hits[-60:]:
        say(re.sub(re.escape(user), "(user)", l, flags=re.I))
    say("%d lines" % len(hits))


def main(argv=None, session=None):
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("command")
    a.add_argument("names", nargs="*")
    a.add_argument("--work", default="work", help="folder for key, results and sounds (default: work)")
    a.add_argument("--library", help="our .clap file, if it is not in the usual place")
    a.add_argument("--user-library", help="Live's User Library")
    a.add_argument("--racks", help="for install: folder with our test Racks")
    a.add_argument("--max-index", help="index.json of our Max devices")
    a.add_argument("--rate", type=offline.sample_rate, help="sample rate in Hz for prepare and initial calibration (default 48000)")
    a.add_argument("--route", choices=("post_fx", "resampling"), default="post_fx", help="how sound is recorded")
    a.add_argument("--buffer", type=offline.buffer_frames, help="current audio buffer in frames (prepare defaults to 256, g-many requires it)")
    a.add_argument("--again", nargs="*", default=[], help="do again: names, verdicts (fail, crash, look) or all")
    a.add_argument("--minutes", type=float, help="stop after this time; the same command goes on later")
    a.add_argument("--wait", type=float, default=900, help="seconds to wait for Live to come back")
    a.add_argument("--note", default="")
    a.add_argument("--seconds", type=float, default=30)
    a.add_argument("--beats", type=float, default=16)
    a.add_argument("--empty-tracks-ok", action="store_true", help="OWNER ONLY: the Set may hold empty tracks that the robot did not make, as every new Set does")
    a.add_argument("--any-set", action="store_true", help="OWNER ONLY: the robot may work in a Set with other people's tracks in it")
    o = a.parse_args(argv)
    work = os.path.abspath(o.work)
    os.makedirs(work, exist_ok=True)
    allow = "any" if o.any_set else "empty" if o.empty_tracks_ok else "nothing"
    c = o.command
    if c == "install":
        if not o.user_library:
            raise SystemExit("Name the User Library: --user-library")
        return install(work, o.user_library, o.racks)
    if c == "uninstall":
        return uninstall(work)
    if c == "status":
        return status(work)
    if c == "why":
        return why()
    names = o.names if c in ("prepare", "a", "b", "keep-set", "c", "d", "f", "g-automation", "g-many", "h-gap") else ()
    s = session or Session(work, o.library, allow, o.again, names, o.minutes)
    s.extra.update({k: v for k, v in dict(rate=o.rate, buffer=o.buffer, max_index=o.max_index, user_library=o.user_library, wait=o.wait, here=HERE, racks=RACKS).items() if v is not None})
    s.route = o.route
    if names:
        s.only = names
    s.again = o.again
    whole = {"a": checks.find, "b": checks.load, "keep-set": checks.keep_prepare, "keep-compare": checks.keep_compare, "c": checks.instruments, "d": checks.effects, "e": checks.racks, "f": checks.max_devices, "g-automation": checks.automation, "g-many": checks.many, "h-gap": checks.gap, "hand-all": checks.hand_all}
    if c == "f" and not o.max_index:
        raise SystemExit("Name the list of our Max devices: --max-index")
    if c == "prepare":
        return prepare(s, o.rate or 48000)
    if c in whole:
        return whole[c](s)
    if c == "answer":
        if len(o.names) < 3 or o.names[2] not in ("keep", "change", "drop", "pass", "fail", "look"):
            raise SystemExit("answer CHECK KEY keep|change|drop|pass|fail|look TEXT")
        verdict = {"keep": "pass", "change": "look", "drop": "fail"}.get(o.names[2], o.names[2])
        return checks.answer(s, o.names[0], o.names[1], verdict, " ".join([o.names[2]] + o.names[3:]))
    if c == "h-watch":
        return checks.watch(s, o.names[0], o.seconds, o.note or "turn something in the plugin's window")
    if c == "hand":
        return checks.hand(s, o.names[0], o.beats)
    if c == "listen":
        return checks.listen(s)
    if c == "play":
        return checks.listen(s, o.names[0])
    if c == "wait":
        return s.client.wait(o.wait)
    s.client.connect()
    if c in ("about", "stop", "protect", "clean", "undo"):
        print(json.dumps(s.do(c), indent=1, ensure_ascii=False))
    elif c == "do":
        print(json.dumps(s.do(o.names[0], **(json.loads(o.names[1]) if len(o.names) > 1 else {})), indent=1, ensure_ascii=False))
    else:
        raise SystemExit("There is no command '%s'. See: python run.py --help" % c)


if __name__ == "__main__":
    # Windows' console may not know every sign in our value texts.
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    try:
        main()
    except (RobotError, LiveGone, RuntimeError) as e:
        print("Stopped: %s" % e)
        sys.exit(2)
