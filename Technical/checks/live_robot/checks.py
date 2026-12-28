"""The checks a to h, in the order of risk. Each gives a result file with one line per item."""
import gzip
import math
import os
import time

import measure
import phrases
from client import LiveGone, RobotError, live_memory_mb
from results import Results
from session import SILENT, clean_text, read_json, write_json

FLOOR = 0.4 / 100  # how far a control may be off after a round trip


def _fraction(control, x):
    """The place of a control as a part of its range; on a step if it has steps."""
    if control["steps"] > 1:
        return int(x * (control["steps"] - 1) + 0.5) / (control["steps"] - 1)
    return x


# --- a: is everything there? ---------------------------------------------------------------------


def find(s):
    """Live's browser shows every plugin, once, under our name as maker."""
    plugins, places = s.plugins(), {}
    r = Results(s.work, "a_find", "Does Live find our plugins?")
    s.client.wait(60, s.say)
    s.say("Reading Live's list of plugins. The first time takes a while.")
    everything = s.do("find", root="plugins", names=[p["name"] for p in plugins], depth=4, silence=600)
    names = {p["name"].lower(): p for p in plugins}
    by = {}
    for i in everything["items"]:
        stem = i["name"]
        by.setdefault(stem.lower(), []).append(i)
    makers = {p["vendor"].lower() for p in plugins}
    for p in plugins:
        hits = by.get(p["name"].lower(), [])
        ours = [h for h in hits if "vst3" in " ".join(h["path"][:-1]).lower() + h["uri"].lower() and any(m in "/".join(h["path"][:-1]).lower() + h["uri"].lower().replace("%20", " ") for m in makers)]
        if len(ours) == 1:
            places[p["slug"]] = ours[0]["path"]
            r.end(p["slug"], "pass", name=p["name"], place="/".join(ours[0]["path"][:-1]))
        elif ours:
            places[p["slug"]] = ours[0]["path"]
            r.end(p["slug"], "look", ["There are %d of it. Is an older copy installed?" % len(ours)], name=p["name"])
        elif hits:
            places[p["slug"]] = hits[0]["path"]
            r.end(p["slug"], "look", ["Found, but not as a VST3 of ours: %s" % "/".join(hits[0]["path"])], name=p["name"])
        else:
            r.end(p["slug"], "fail", ["Live does not show it."], name=p["name"])
    # Whatever else stands in our own folder does not belong to this version.
    folder = next((h["path"][:-1] for h in everything["items"] if any(m == h["path"][-2].lower() for m in makers)), None) if places else None
    extra = []
    if folder:
        extra = [i["name"] for i in s.do("find", root="plugins", under=folder, depth=1)["items"] if i["name"].lower() not in names]
    if not s.only:
        r.end("nothing else of ours", "look" if extra else "pass", ["Also there: " + ", ".join(extra[:20])] if extra else [])
    r.about(live=s.do("about")["live"], items_seen=everything["seen"])
    write_json(os.path.join(s.work, "places.json"), dict(read_json(os.path.join(s.work, "places.json")) if s.only and os.path.isfile(os.path.join(s.work, "places.json")) else {}, **places))
    s.say("Result: %s  %s" % (r.count(), r.path[:-5] + ".md"))
    return r


# --- b: loading ----------------------------------------------------------------------------------


def _first_eight(s, track, plugin, notes, device=0):
    """Names in the right order, and texts at a quarter and three quarters of the range."""
    d = s.do("device", track=track, device=device)
    ps, want = d["parameters"], plugin["controls"]
    names = [clean_text(x["name"]) for x in ps]
    first = [clean_text(c["name"]) for c in want[:8]]
    at = min((names.index(n) for n in first if n in names), default=None)
    if at is None:
        notes.append("None of the first eight controls is there. Live shows: %s" % ", ".join(names[:9]))
        return d, None
    if names[at : at + 8] != first:
        notes.append("First eight: %s. Expected: %s" % (", ".join(names[at : at + 8]), ", ".join(first)))
    missing = [clean_text(c["name"]) for c in want if clean_text(c["name"]) not in names]
    if missing:
        notes.append("%d controls are not shown by Live: %s" % (len(missing), ", ".join(missing[:8])))
    odd = []
    for x, place in ((0.25, 1), (0.75, 3)):
        values, texts = [], {}
        for k, c in enumerate(want[:8]):
            i = at + k
            if i < len(ps) and names[i] == first[k]:
                f = _fraction(c, x)
                values.append([i, ps[i]["min"] + f * (ps[i]["max"] - ps[i]["min"])])
                texts[i] = (c, f)
        for o in s.do("set", track=track, device=device, values=values):
            c, f = texts[o["i"]]
            p = ps[o["i"]]
            if "refused" in o:
                odd.append("%s cannot be set: %s" % (o["name"], o["refused"]))
            elif abs((o["now"] - p["min"]) / ((p["max"] - p["min"]) or 1) - f) > FLOOR:
                odd.append("%s stands at %.3f, not %.3f" % (o["name"], o["now"], o["asked"]))
            elif clean_text(o["text"]) != clean_text(c["texts"][place]):
                odd.append("%s says '%s', without Live it says '%s'" % (o["name"], o["text"], c["texts"][place]))
    if odd:
        notes.append("%d of 16 settings differ: %s" % (len(odd), "; ".join(odd[:4])))
    return d, at


def _same_state(a, b):
    """Controls that differ between two readings of a device."""
    out = []
    if len(a) != len(b):
        out.append("%d controls instead of %d" % (len(b), len(a)))
    for x, y in zip(a, b):
        if x["name"] != y["name"] or abs(x["value"] - y["value"]) > FLOOR * ((x["max"] - x["min"]) or 1):
            out.append("%s: %s became %s" % (x["name"], x["text"], y["text"]))
    return out


def load(s):
    """Every plugin alone: loads, shows its controls, keeps its state in a copy, goes away again."""
    plugins = {p["slug"]: p for p in s.plugins()}

    def one(slug):
        p, notes = plugins[slug], []
        t, r = s.load(p)
        if r["device"] is None:
            text = r["dialog"]["text"]
            s.drop(t)
            return "fail", ["Live loads nothing." + (" Message: " + text if text else "")], {}
        if r["elsewhere"]:
            notes.append("Live put it on a track of its own.")
        head = r["head"]
        want = "instrument" if p["kind"] == "instrument" else "audio effect"
        if head["type"] != want:
            notes.append("Live takes it for: %s" % head["type"])
        if clean_text(head["name"]) != clean_text(p["name"]):
            notes.append("Live calls it '%s'" % head["name"])
        _first_eight(s, t, p, notes, r["device"])
        before = s.do("device", track=t, device=r["device"])
        latency = before["latency"]
        c = s.do("duplicate", track=t, name=slug + " copy")["track"]
        time.sleep(0.2)
        lost = _same_state(before["parameters"], s.do("device", track=c, device=r["device"])["parameters"])
        if lost:
            notes.append("A copy of the track differs: " + "; ".join(lost[:4]))
        s.drop(c)
        gone = s.do("delete_device", track=t, device=r["device"])
        if not gone["gone"]:
            notes.append("The device does not go away.")
        if gone["dialog"]["open"]:
            notes.append("A message is open: " + gone["dialog"]["text"])
        s.drop(t)
        return "look" if notes else "pass", notes, {"load_seconds": r["seconds"], "controls": len(before["parameters"]), "latency": latency, "live_memory_MB": live_memory_mb()}

    return s.each("b_load", "Does each plugin load, show its controls and go away?", list(plugins), one)


def keep_prepare(s):
    """All plugins in one Set with changed controls. Then the owner saves, closes and opens the Set."""
    s.client.wait(60, s.say)
    s.do("protect")
    want, plugins = {}, s.plugins()
    path = os.path.join(s.work, "saved_state.json")
    for n, p in enumerate(plugins):
        try:
            t, r = s.load(p, name="keep " + p["slug"])
        except RobotError as e:
            s.say("%s: %s" % (p["slug"], e))
            continue
        if r["device"] is None:
            continue
        ps = s.do("device", track=t, device=r["device"])["parameters"]
        # A pattern that no plugin starts with. 'Device On' stays on.
        s.do("set", track=t, device=r["device"], values=[[i, x["min"] + (0.0 if (i + n) % 3 == 0 else 1.0 if (i + n) % 3 == 1 else 0.5) * (x["max"] - x["min"])] for i, x in enumerate(ps) if i > 0 and x["enabled"] and not x["quantized"]])
        time.sleep(0.1)
        want[p["slug"]] = {"track": t, "device": r["device"], "parameters": s.do("device", track=t, device=r["device"])["parameters"]}
        write_json(path, want)
        s.say("%d of %d: %s" % (n + 1, len(plugins), p["slug"]))
    s.do("say", text="now press Ctrl+S, close Live, and open this Set again")
    s.say("%d plugins stand in the Set. The owner now saves it in the test folder, closes Live, and opens the Set again. Then: keep-compare" % len(want))


def keep_compare(s):
    """After the Set was opened again: is every control where it was?"""
    r = Results(s.work, "b_saved_set", "Do the settings survive saving, closing and opening the Set?")
    s.client.wait(300, s.say)
    r.about(live=s.do("about")["live"], open_messages=s.do("dialog")["text"])
    for slug, w in read_json(os.path.join(s.work, "saved_state.json")).items():
        try:
            d = s.do("device", track=w["track"], device=w["device"])
            lost = _same_state(w["parameters"], d["parameters"])
            r.end(slug, "fail" if lost else "pass", ["; ".join(lost[:5])] if lost else [], controls=len(d["parameters"]), different=len(lost))
        except RobotError as e:
            r.end(slug, "fail", [str(e)])
    s.say("Result: %s  %s" % (r.count(), r.path[:-5] + ".md"))
    return r


# --- c and d: sound ------------------------------------------------------------------------------


def instruments(s):
    """A scale and three chords from every instrument, against the same notes without Live."""
    plugins = {p["slug"]: p for p in s.of_kind("instrument")}

    def one(slug):
        p = plugins[slug]
        t, r = s.load(p)
        if r["device"] is None:
            s.drop(t)
            return "fail", ["Live loads nothing."], {}
        notes = phrases.notes(p)
        made = s.do("clip", track=t, notes=notes, beats=phrases.BEATS)
        rec = s.do("record", sources=[t], beats=phrases.BEATS, via=s.route)
        f = rec["files"][0]
        sound, rate = s.recording(f)
        ref = s.reference(p, rate)
        s.drop(t)
        lag, sure = s.place(sound, ref["sound"], rate)
        if s.offset:
            sound = _louder(sound, -s.offset)
        verdict, notes_, numbers = s.compare(p, ref, sound, rate, lag)
        if made["notes"] != made["asked"]:
            verdict = "look"
            notes_.append("Live kept %d of %d notes" % (made["notes"], made["asked"]))
        # Notes and an audio clip on the same bar must sound at the same time.
        late = lag - s.zero
        if abs(late) > max(48, ref["steady"] + 48):
            notes_.append("The first sound comes %d samples late" % late)
            verdict = "look" if verdict == "pass" else verdict
        numbers.update(offset_samples=late, likeness=round(sure, 3), cpu_mean=_percent(rec["cpu_mean"]), cpu_peak=_percent(rec["cpu_peak"]), track_load=_percent(f["impact"]), file=f["file"])
        return verdict, notes_, numbers

    return s.each("c_instruments", "Do the instruments sound in Live as they do without it?", list(plugins), one, s.calibrate)


def _percent(x):
    """Live's load numbers. Their scale is not written down: a part of 1, or already percent."""
    return None if x is None else round(100.0 * x if x <= 2.0 else x, 1)


def _louder(sound, db):
    k = 10 ** (db / 20.0)
    return [measure.array.array("f", [x * k for x in c]) for c in sound]


def effects(s):
    """Our test sound through every effect, next to the same sound without effect."""
    plugins = {p["slug"]: p for p in s.of_kind("effect")}

    def once(t, p, via):
        beats = phrases.EFFECT_SECONDS / phrases.BEAT + 2
        if via == "resampling":  # only one sum can be recorded, so one after the other
            a = s.do("record", sources=[s.kept["dry"]], beats=beats, via=via)["files"][0]
            rec = s.do("record", sources=[t], beats=beats, via=via)
            b = rec["files"][0]
        else:
            rec = s.do("record", sources=[s.kept["dry"], t], beats=beats, via=via)
            a, b = rec["files"]
        dry, rate = s.recording(a)
        wet, _ = s.recording(b)
        ref = s.reference(p, rate)
        l_dry, _ = measure.delay(dry, phrases.effect_sound(rate), rate)
        l_wet, sure = s.place(wet, ref["sound"], rate)
        return rec, b, wet, rate, ref, l_wet, l_wet - l_dry, sure

    def one(slug):
        p, notes = plugins[slug], []
        t, r = s.load(p)
        if r["device"] is None:
            s.drop(t)
            return "fail", ["Live loads nothing."], {}
        s.do("audio_clip", track=t, file=s.sound_file)
        rec, f, wet, rate, ref, lag, late, sure = once(t, p, s.route)
        latency = s.do("device", track=t, device=r["device"])["latency"]
        may = 1 if sure > 0.8 and ref["steady"] <= 1 else 64 + ref["steady"]
        if abs(late) > may and s.route != "resampling":
            first = late
            _, _, _, _, _, _, late, _ = once(t, p, "resampling")
            notes.append("%d samples late when recorded from the track, %d at the Main output" % (first, late) if abs(late) > may else "Only the recording from the track is %d samples late, the Main output is right" % first)
        elif abs(late) > may:
            notes.append("%d samples late" % late)
        s.drop(t)
        if s.offset:
            wet = _louder(wet, -s.offset)
        verdict, more, numbers = s.compare(p, ref, wet, rate, lag)
        notes += more
        if latency is not None and latency != ref["latency"]:
            notes.append("Live knows a delay of %s samples, the plugin reports %d without Live" % (latency, ref["latency"]))
        numbers.update(latency=latency, late_samples=late, likeness=round(sure, 3), cpu_mean=_percent(rec["cpu_mean"]), cpu_peak=_percent(rec["cpu_peak"]), track_load=_percent(f["impact"]), file=f["file"])
        return "look" if notes and verdict == "pass" else verdict, notes, numbers

    return s.each("d_effects", "Do the effects sound in Live as they do without it, and in time?", list(plugins), one, s.calibrate)


# --- e: our Racks --------------------------------------------------------------------------------


def _rack_kind(folder, path):
    """'midi' or 'audio' track, read from the file itself where it can be found."""
    p = os.path.join(folder, *path) if folder else ""
    for q in (p, p + ".adg"):
        if os.path.isfile(q):
            with gzip.open(q, "rb") as f:
                start = f.read(600)
            return "audio" if b"<AudioEffectGroupDevice" in start else "midi"
    return None


def _macro_target(rack, index, label):
    """Only Stack renames the six native Mix controls to Wet on its Rack."""
    if not rack.startswith("FX Stack - "):
        return clean_text(label)
    macro = ["Wet " + c for c in "ABCDEF"] + ["Stack mix", "Output"]
    if clean_text(label) != macro[index - 1]:
        return None
    return "Mix " + "ABCDEF"[index - 1] if index <= 6 else macro[index - 1]


def racks(s):
    """Our Racks open, and each macro turns the control whose name it bears."""
    s.client.wait(60, s.say)
    top = s.extra.get("racks", "Openata robot test")
    items = {"/".join(i["path"]): i for i in s.do("find", root="user_library", under=[top], text="", depth=6, silence=300)["items"] if not i["folder"] and not i["name"].lower().endswith((".vstpreset", ".txt", ".md", ".amxd"))}

    def one(key):
        i, notes = items[key], []
        stack = i["name"].startswith("FX Stack - ")
        kind = _rack_kind(s.extra.get("user_library"), i["path"]) or ("audio" if stack else "midi")
        t = s.do("new_track", kind=kind, name="rack")["track"]
        r = s.do("load", root="user_library", path=i["path"], track=t)
        t = r["track"]
        if r["device"] is None:
            s.drop(t)
            return "fail", ["Live loads nothing. " + r["dialog"]["text"]], {}
        d = s.do("device", track=t, device=r["device"])
        if not d["rack"] or not d.get("chains") or not d["chains"][0]:
            s.drop(t)
            return "fail", ["It opens as '%s' with nothing inside" % d["class"]], {}
        inner = [[r["device"], c, k] for c, chain in enumerate(d["chains"]) for k, x in enumerate(chain) if x["class"] == "PluginDevice"]
        if not inner:
            notes.append("There is no plugin inside: " + ", ".join(x["class"] for x in d["chains"][0]))
        read = lambda: {(j, x["i"]): x for j, path in enumerate(inner) for x in s.do("device", track=t, device=path)["parameters"]}
        base, right, mapped = read(), 0, d.get("macros_mapped") or []
        for m in range(1, 9):
            macro = d["parameters"][m]
            if mapped and (m > len(mapped) or not mapped[m - 1]):
                if stack:
                    notes.append("No mapping for " + macro["name"])
                continue
            moved = {}
            for x in (0.25, 0.75):
                s.do("set", track=t, device=r["device"], values=[[m, macro["min"] + x * (macro["max"] - macro["min"])]])
                time.sleep(0.05)
                now = read()
                for k, v in now.items():
                    if abs(v["value"] - base[k]["value"]) > 1e-4:
                        moved[k] = v
                base = now
            hit = [v["name"] for v in moved.values()]
            expected = _macro_target(i["name"], m, macro["name"])
            if expected in map(clean_text, hit):
                right += 1
                if len(hit) > 1:
                    notes.append("%s also moves %s" % (macro["name"], ", ".join(h for h in hit if clean_text(h) != expected)))
            else:
                notes.append("%s moves %s" % (macro["name"], ", ".join(hit) or "nothing"))
        s.drop(t)
        return "look" if notes else "pass", notes, {"macros_right": right, "plugins": len(inner)}

    return s.each("e_racks", "Do our Racks open, and do the macros turn the right knobs?", list(items), one)


# --- f: Max devices ------------------------------------------------------------------------------


def max_devices(s):
    """Every Max device loads, shows its controls, and lets sound or notes through."""
    index = read_json(s.extra["max_index"])["devices"]
    index = {d["slug"]: d for d in index if not s.only or d["slug"] in s.only}
    tools = [k for k, d in index.items() if d["type"].startswith("midi_") and d["type"] != "midi_effect"]
    s.client.wait(60, s.say)
    lacks = s.do("about")["missing_features"]
    if lacks:
        s.say("This Live lacks: %s" % ", ".join(map(str, lacks)))
    places = {}
    for root in ("user_library", "max_for_live"):
        for i in s.do("find", root=root, names=[d["name"] for d in index.values()] + [d["name"] + ".amxd" for d in index.values()], silence=300)["items"]:
            stem = i["name"][:-5] if i["name"].lower().endswith(".amxd") else i["name"]
            for k, d in index.items():
                if d["name"] == stem:
                    places.setdefault(k, i)
    # What a device for notes plays: any instrument of ours that is not a drum.
    # An effects-only CLAP catalogue is sufficient for audio Max devices.
    low = next((p for p in s.plugins(all_of_them=True) if p["kind"] == "instrument" and "drum" not in p["features"]), None)

    def one(slug):
        d, notes = index[slug], []
        i = places.get(slug)
        if slug in tools:
            return ("look", ["Listed. A MIDI tool opens only in a clip, by hand (Push or the Clip View)."], {}) if i else ("fail", ["Live's browser does not show it."], {})
        if not i:
            return "fail", ["Live's browser does not show it."], {}
        kind = d["type"]
        t = s.do("new_track", kind="audio" if kind == "audio_effect" else "midi", name=slug)["track"]
        r = s.do("load", root=i["root"], path=i["path"], track=t)
        t = r["track"]
        if r["device"] is None:
            s.drop(t)
            return "fail", ["Live loads nothing. " + r["dialog"]["text"]], {}
        shown = s.do("device", track=t, device=r["device"])
        names = [clean_text(x["name"]) for x in shown["parameters"]]
        want = [clean_text(p["name"]) for p in d["parameters"]]
        missing = [n for n in want if n not in names]
        if missing:
            notes.append("%d of %d controls are missing: %s" % (len(missing), len(want), ", ".join(missing[:6])))
        if kind == "audio_effect":
            s.do("audio_clip", track=t, file=s.sound_file)
        else:
            s.do("clip", track=t, notes=[[60 + k if kind == "midi_effect" else 36 + 5 * k, k, 0.9, 100] for k in range(8)], beats=12)
        if kind == "midi_effect":
            if not low:
                s.drop(t)
                return "look", notes + ["Prepare an instrument catalogue before testing MIDI effects."], {}
            place = s.places().get(low["slug"])
            s.do("load", root="plugins", path=place, track=t)
        time.sleep(0.5)  # a Max device may still be starting
        rec = s.do("record", sources=[t], beats=13, via=s.route)
        f = rec["files"][0]
        sound, rate = s.recording(f)
        s.drop(t)
        loud = measure.level(sound)
        if measure.broken(sound):
            return "fail", notes + ["The recording holds values that are not a sound."], {}
        if loud < SILENT:
            notes.append("Silent. Some devices wait for a setting or the transport: see DEVICE_GUIDE.md")
        top = measure.peak(sound)
        if top > -0.1:
            notes.append("It reaches 0 dB")
        return "look" if notes else "pass", notes, {"load_seconds": r["seconds"], "controls": len(names) - 1, "level_dB": round(loud, 1), "peak_dB": round(top, 1), "cpu_mean": _percent(rec["cpu_mean"]), "file": f["file"]}

    return s.each("f_max_devices", "Do the Max devices load and let sound or notes through?", list(index), one, s.calibrate)


# --- g: automation and many at once --------------------------------------------------------------


def automation(s):
    """A curve in a clip must reach the sound, not only the picture of the knob."""
    chosen = {p["slug"]: p for p in (s.of_kind("instrument") if s.only else s.of_kind("instrument")[:4])}

    def one(slug):
        p, notes = chosen[slug], []
        plain = s.reference(p, s.rate)
        # The control among the first six that changes the sound most, tried without Live.
        best = None
        for k, c in enumerate(p["controls"][:6]):
            if c["steps"]:
                continue
            f = 0.9 if c["start"] < 0.5 else 0.1
            ref = s.reference(p, s.rate, ((c["id"], c["min"] + f * (c["max"] - c["min"])),), "-control%d" % (k + 1))
            far = sum(abs(d["level"]) + d["colour"] for d in (measure.distance(ref["pieces"][n][0], plain["pieces"][n][0]) for n in plain["pieces"] if plain["pieces"][n][0]["level"] > SILENT and ref["pieces"][n][0]["level"] > SILENT))
            if best is None or far > best[0]:
                best = (far, k, c, f, ref)
            if far > 40:
                break
        _, k, c, f, ref = best
        t, r = s.load(p)
        d = s.do("device", track=t, device=r["device"])
        i = [clean_text(x["name"]) for x in d["parameters"]].index(clean_text(c["name"]))
        x = d["parameters"][i]
        s.do("clip", track=t, notes=phrases.notes(p), beats=phrases.BEATS)
        a = s.do("automate", track=t, device=r["device"], index=i, steps=[[0, phrases.BEATS, x["min"] + f * (x["max"] - x["min"])]])
        rec = s.do("record", sources=[t], beats=phrases.BEATS, via=s.route)
        sound, rate = s.recording(rec["files"][0])
        s.drop(t)
        lag, _ = s.place(sound, ref["sound"], rate)
        if s.offset:
            sound = _louder(sound, -s.offset)
        verdict, more, numbers = s.compare(p, ref, sound, rate, lag)
        if verdict != "pass" and s.compare(p, plain, sound, rate, lag)[0] == "pass":
            verdict, more = "fail", ["The automation does not reach the sound."]
        numbers.update(control=c["name"], file=rec["files"][0]["file"])
        return verdict, notes + more, numbers

    return s.each("g_automation", "Does automation in a clip reach the sound?", list(chosen), one, s.calibrate)


def many(s):
    """1, 8 and 20 at once, at the buffer size that the owner has just chosen."""
    size = s.extra.get("buffer")
    if not size:
        raise SystemExit("Supply the current audio buffer in frames, for example --buffer 64.")
    chosen = s.plugins() if s.only else _heaviest(s)
    table = {"%s, %d at %s samples" % (p["slug"], n, size): (p, n) for p in chosen for n in (1, 8, 20)}

    def one(key):
        p, n = table[key]
        t, r = s.load(p)
        if r["device"] is None:
            s.drop(t)
            return "fail", ["Live loads nothing."], {}
        if p["kind"] == "effect":
            s.do("audio_clip", track=t, file=s.test_sound(48000))
        else:
            low = phrases.base(p)
            s.do("clip", track=t, notes=[[k, b, 3.8, 90] for b in (0, 4) for k in phrases.chord(6, low)], beats=8, loop=True)
        tracks = [t] + [s.do("duplicate", track=t, name="%s %d" % (p["slug"], k + 2))["track"] for k in range(n - 1)]
        idle = s.do("cpu", seconds=2)
        s.do("play", tracks=tracks)
        time.sleep(0.5)
        busy = s.do("cpu", seconds=5)
        s.do("stop")
        s.drop(*reversed(tracks))
        top = _percent(busy["peak"])
        notes = ["Listen: does it crackle?"] if top is None or top > 80 else []
        return "look" if notes else "pass", notes, {"cpu_idle": _percent(idle["mean"]), "cpu_mean": _percent(busy["mean"]), "cpu_peak": top, "live_memory_MB": live_memory_mb()}

    return s.each("g_many", "How many run at once, at which buffer size?", list(table), one)


def _heaviest(s):
    """The two instruments and one effect that cost most in the checks before."""
    out = []
    for check, kind, n in (("c_instruments", "instrument", 2), ("d_effects", "effect", 1)):
        path = os.path.join(s.work, "results", check + ".json")
        items = read_json(path)["items"] if os.path.isfile(path) else {}
        load = lambda p: items.get(p["slug"], {}).get("numbers", {}).get("track_load") or 0
        out += sorted(s.of_kind(kind), key=load, reverse=True)[:n]
    return out


# --- h: open questions ---------------------------------------------------------------------------


def gap(s):
    """How long is the hole in the sound when a plugin changes its delay while it plays?"""
    chosen = {}
    for p in s.plugins():
        for c in p["controls"]:
            if c["steps"] and any(w in c["name"].lower() for w in ("oversampl", "quality", "look ahead", "mode")):
                chosen["%s: %s" % (p["slug"], c["name"])] = (p, c)

    def one(key):
        p, c = chosen[key]
        t, r = s.load(p)
        s.do("audio_clip", track=t, file=_steady(s))
        d = s.do("device", track=t, device=r["device"])
        i = [clean_text(x["name"]) for x in d["parameters"]].index(clean_text(c["name"]))
        x, before = d["parameters"][i], d["latency"]
        low, high = x["min"], x["max"]
        s.do("set", track=t, device=r["device"], values=[[i, low]])
        rec = s.do("record", sources=[t], beats=12, via=s.route, events=[[4, t, r["device"], i, high], [8, t, r["device"], i, low]])
        after = [s.do("set", track=t, device=r["device"], values=[[i, v]]) and s.do("device", track=t, device=r["device"])["latency"] for v in (low, high)]
        sound, rate = s.recording(rec["files"][0])
        s.drop(t)
        # A steady tone: any 0.5 ms that is much quieter than the middle one belongs to a hole.
        hop = rate // 2000
        hull = measure._hull(sound, hop)[rate // hop // 2 : int(5.5 * rate) // hop]
        middle = sorted(hull)[len(hull) // 2]
        holes, run = [], 0
        for v in hull + [middle]:
            if v < 0.25 * middle:
                run += 1
            elif run:
                holes.append(run * 0.5)
                run = 0
        notes = [] if after[0] != after[1] else ["The delay stays %s samples, so this says nothing" % after[0]]
        return "look", notes, {"delay_low": after[0], "delay_high": after[1], "holes": len(holes), "longest_hole_ms": max(holes or [0]), "file": rec["files"][0]["file"]}

    return s.each("h_gap", "How long is the hole when the delay of a plugin changes?", list(chosen), one, s.calibrate)


def _steady(s):
    path = os.path.join(s.work, "steady_tone.wav")
    if not os.path.isfile(path):
        w = measure.array.array("f", [0.2 * math.sin(2 * math.pi * 1000 * i / 48000.0) for i in range(8 * 48000)])
        measure.write_wav(path, (w, w), 48000)
    return path


def watch(s, slug, seconds, note):
    """The owner turns something in the plugin's own window; the program notes what Live shows."""
    s.client.wait(60, s.say)
    p = next(p for p in s.plugins() if p["slug"] == slug)
    t, r = s.load(p, name="watch " + slug)
    s.say("Track %d is ready. %s (%d seconds)" % (t, note, seconds))
    got = s.do("watch", track=t, device=r["device"], seconds=seconds, note=note)["changes"]
    for c in got[:80]:
        s.say(str(c))
    x = Results(s.work, "h_watch", "What changes in Live when something is turned in the plugin's window?")
    x.end("%s: %s" % (slug, note), "look", ["%d changes" % len(got)] + [str(c) for c in got[:12]], changes_seen=len(got))
    s.say("The track stays, so that the owner can look at it. Take it away with: clean")


# --- the owner's hands ---------------------------------------------------------------------------


def hand(s, slug, beats):
    """The owner plays one gesture on Push; the robot keeps it as a clip."""
    s.client.wait(60, s.say)
    s.do("protect")
    p = next(p for p in s.plugins() if p["slug"] == slug)
    path = os.path.join(s.work, "hand.json")
    old = read_json(path) if os.path.isfile(path) else {}
    try:
        waiting = old.get("slug") == slug and "notes" not in old and bool(s.do("devices", track=old["track"]))
    except RobotError:
        waiting = False
    if waiting:
        t = old["track"]
    else:
        t, r, rack = s.load_sound(p, name="hand " + slug)
        if not rack:
            write_json(path, {"track": t, "slug": slug})
            return s.say("No Rack of ours is in the User Library, so MPE is off. The owner right-clicks the device's title bar > Enable MPE Mode. Then the same command again.")
    s.say("Recording %d beats, starting at the next bar." % beats)
    got = s.do("record_hand", track=t, beats=beats, note="play now")
    write_json(path, {"track": t, "beats": got["beats"], "notes": got["notes"], "slug": slug})
    s.say("%d notes in %.1f beats. Next: hand-all" % (got["notes"], got["beats"] or 0))


def hand_all(s):
    """The same gesture on every instrument: does the pitch bend, does pressure change the level?"""
    h = read_json(os.path.join(s.work, "hand.json"))
    plugins = {p["slug"]: p for p in s.of_kind("instrument")}
    r = Results(s.work, "push_gesture", "Does one gesture from Push reach every instrument?")
    s.client.wait(60, s.say)
    s.rate = None
    for slug in r.todo(list(plugins), s.again):
        r.begin(slug)
        try:
            t, a, rack = s.load_sound(plugins[slug])
            s.do("copy_clip", track=h["track"], to_track=t)
            f = s.do("record", sources=[t], beats=h["beats"], via=s.route)["files"][0]
            sound, rate = s.recording(f)
            s.drop(t)
        except RobotError as e:
            r.end(slug, "fail", [str(e)])
            continue
        tones, levels, step = [], [], rate // 8
        for at in range(0, len(sound[0]) - step, step):
            loud = measure.level(sound, at, at + step)
            tone = measure.pitch(sound, rate, at) if loud > -60 else None
            if tone:
                tones.append(tone)
                levels.append(loud)
        # The outermost tenth is left out: starts, ends, and mistakes of an octave.
        tones.sort()
        cut = len(tones) // 10
        bend = 1200 * math.log2(tones[-1 - cut] / tones[cut]) if tones else 0
        notes = [] if tones else ["Silent"]
        if tones and bend < 20:
            notes.append("The pitch does not move" + ("" if rack else "; MPE is off, because no Rack of ours was found for it"))
        r.end(slug, "look" if notes else "pass", notes, pitch_range_cents=round(bend), level_range_dB=round(max(levels) - min(levels), 1) if levels else None, file=f["file"])
        s.say("%-14s %s" % (slug, r.data["items"][slug]["numbers"]))
    s.say("Result: %s  %s" % (r.count(), r.path[:-5] + ".md"))


# --- the owner's ears ----------------------------------------------------------------------------


def _music(kind):
    """Short phrases for listening: [key, start, length, velocity], twelve beats."""
    if kind == "drums":
        return [[36, b, 0.4, 110 if b % 4 == 0 else 95] for b in range(12)] + [[38, b, 0.4, 100] for b in (1, 3, 5, 7, 9, 11)] + [[42, b * 0.5 + 0.5, 0.2, 60 + 20 * (b % 2)] for b in range(23)]
    if kind == "bass":
        return [[k - 24, b, n, v] for b, k, n, v in ((0, 45, 1.4, 105), (1.5, 45, 0.4, 80), (2, 48, 0.9, 95), (3, 52, 0.9, 90), (4, 41, 2.4, 105), (6.5, 43, 1.4, 95), (8, 45, 3.8, 110))]
    if kind == "line":
        return [[k, b, n, v] for b, k, n, v in ((0, 69, 1.5, 90), (1.5, 72, 0.5, 75), (2, 76, 1.8, 105), (4, 74, 1, 85), (5, 71, 1, 80), (6, 69, 2, 95), (8, 64, 3.8, 70))]
    out = []
    for b, chord_ in ((0, (45, 60, 64, 67, 71)), (4, (41, 60, 64, 69, 72)), (8, (43, 59, 62, 69, 74))):
        out += [[k, b + 0.02 * j, 3.7, 70 + 6 * j] for j, k in enumerate(chord_)]
    return out


def listen(s, number=None):
    """Loads the sounds of the listening round, or plays one of them."""
    rows = read_json(os.path.join(s.extra.get("here", "."), "listening.json"))["sounds"]
    path = os.path.join(s.work, "listening_tracks.json")
    s.client.wait(60, s.say)
    if number is None:
        s.do("protect")
        known, tracks = {p["slug"]: p for p in s.plugins()}, {}
        for n, row in enumerate(rows, 1):
            p = known.get(row["plugin"])
            if not p:
                s.say("%d: there is no '%s' in this version, left out" % (n, row["plugin"]))
                continue
            effect = known.get(row.get("effect", ""))
            t, r, _ = s.load_sound(p, "sound %d" % n, row["sound"]) if row.get("sound") else s.load(p, name="sound %d" % n) + (False,)
            if p["kind"] == "effect":
                s.do("audio_clip", track=t, file=s.test_sound(48000))
            else:
                s.do("clip", track=t, notes=_music(row["phrase"]), beats=12, loop=True)
            if effect:
                s.do("load", root="plugins", path=s.places()[effect["slug"]], track=t)
            tracks[str(n)] = t
            write_json(path, tracks)
            s.say("%d: %s ready" % (n, p["name"]))
        return
    t = read_json(path)[str(number)]
    s.do("stop")
    s.do("play", tracks=[t])
    s.say("Playing %s: %s" % (number, rows[int(number) - 1]["ask"]))


def answer(s, check, key, verdict, text):
    """Writes down what the owner saw, felt or heard."""
    r = Results(s.work, check, {"ears": "The owner's ears", "push": "Push, by hand", "questions": "Questions that only a look at Live answers"}.get(check, check))
    r.end(key, verdict, [text] if text else [])
    s.say("Noted in " + r.path[:-5] + ".md")
