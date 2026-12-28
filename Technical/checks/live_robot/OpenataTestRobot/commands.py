"""What the robot can do in Live. Every command is a generator: `yield` means "go on at the next beat
of the clock", `yield MORE` means "go on now if there is time left".

Rules that this file keeps, whatever a client asks:
* Nothing changes in a Set with tracks that the robot did not make, unless the owner allowed it.
* Only tracks made by the robot are played, changed or deleted. On the Main track it may only add its
  own limiter, turn the volume down, and put both back.
* There is no command that saves, opens or closes a Set, or that touches Live's settings.
"""
import os
import sys
import time

MORE = object()
MARK = "openata_test_robot"  # stored inside each track that the robot makes
PREFIX = "ROBOT "

# From Live 12.3.6's own lists.
BAR = 4  # Song.Quantization.q_bar
MONITOR_OFF = 2  # Track.monitoring_states.OFF
RESAMPLING = 2  # RoutingTypeCategory.resampling
TYPES = {0: "undefined", 1: "instrument", 2: "audio effect", 4: "MIDI effect"}
ROOTS = ("plugins", "max_for_live", "user_library", "instruments", "audio_effects", "midi_effects", "current_project")


class Refusal(Exception):
    def __init__(self, kind, text):
        Exception.__init__(self, text)
        self.kind = kind


def plain(v):
    """Something that JSON can carry."""
    if v is None or isinstance(v, (bool, str)):
        return v
    if isinstance(v, int):
        return int(v)
    if isinstance(v, float):
        return v if v == v and abs(v) < 1e300 else str(v)
    try:
        return [plain(x) for x in v]
    except TypeError:
        return str(v)


class Commands(object):
    def __init__(self, c_instance, live, log):
        self.c, self.live, self.log = c_instance, live, log
        self.allowed, self.gaps, self.steps, self.open_step = "nothing", set(), 0, False
        self.main = {}  # what the robot changed on the Main track

    # --- plumbing ---

    def start(self, name, args):
        job = getattr(self, "do_" + str(name), None)
        if job is None:
            raise_later = Refusal("unknown", "There is no command '%s'." % name)

            def nothing():
                raise raise_later
                yield

            return nothing()
        return self._run(job, name, args)

    def _run(self, job, name, args):
        changes = name in CHANGES
        if changes:
            self.guard()
        if changes and name not in NO_STEP:
            self.song.begin_undo_step()
            self.open_step = True
        try:
            try:
                steps = job(**args)
            except TypeError as e:
                raise Refusal("error", "Wrong arguments for '%s': %s" % (name, e))
            value = yield from steps
        finally:
            if self.open_step:
                self.close_step()
                self.steps += 1
        return value

    def close_step(self):
        if self.open_step:
            self.open_step = False
            try:
                self.song.end_undo_step()
            except Exception as e:
                self.log("end_undo_step: %s" % e)

    @property
    def song(self):
        return self.c.song()

    @property
    def app(self):
        return self.live.Application.get_application()

    def get(self, thing, name, other=None):
        """Reads something that this version of Live may not have, and remembers what is missing."""
        try:
            return getattr(thing, name)
        except AttributeError:
            self.gaps.add("%s.%s" % (type(thing).__name__, name))
        except Exception:
            pass
        return other

    def until(self, test, seconds):
        end = time.time() + seconds
        while True:
            if test():
                return True
            if time.time() > end:
                return False
            yield

    def same(self, a, b):
        if a is None or b is None:
            return a is b
        try:
            return a._live_ptr == b._live_ptr
        except AttributeError:
            return a == b

    # --- whose track is it? ---

    def mark_of(self, track):
        """The robot's number of this track, or 0 if it is not the robot's. Both marks must be there:
        a track that the owner renames is the owner's from then on."""
        name = track.name
        if not name.startswith(PREFIX):
            return 0
        try:
            n = track.get_data(MARK, 0)
        except Exception:
            self.gaps.add("Track.get_data")
            n = None
        if n is None:
            word = name[len(PREFIX):].split(" ")[0]
            n = int(word) if word.isdigit() else 0
        return n if isinstance(n, int) else 0

    def adopt(self, track, name):
        number = 1 + max([self.mark_of(t) for t in self.song.tracks] + [0])
        try:
            track.set_data(MARK, number)
        except Exception:
            self.gaps.add("Track.set_data")
        track.name = "%s%d %s" % (PREFIX, number, name)
        return number

    def used(self, track):
        """Does this track hold anything?"""
        if len(track.devices):
            return True
        if any(s.has_clip for s in track.clip_slots):
            return True
        try:
            return len(track.arrangement_clips) > 0
        except Exception:
            return bool(self.get(track, "is_foldable", False))

    def foreign(self):
        return [t for t in self.song.tracks if not self.mark_of(t)]

    def guard(self):
        others = self.foreign()
        if not others or self.allowed == "any":
            return
        busy = [t for t in others if self.used(t)]
        if self.allowed == "empty" and not busy:
            return
        raise Refusal("not my set", "This Set has %d tracks that the robot did not make, %d of them with something in them. Open a new Set. Only the owner may allow more." % (len(others), len(busy)))

    def allow(self, what):
        if what not in ("nothing", "empty", "any"):
            raise Refusal("error", "The owner can allow 'nothing', 'empty' or 'any'.")
        self.allowed = what

    def track(self, number):
        for t in self.song.tracks:
            if number and self.mark_of(t) == number:
                return t
        raise Refusal("no such track", "There is no track with the robot's number %s." % number)

    def index(self, track):
        for i, t in enumerate(self.song.tracks):
            if self.same(t, track):
                return i
        raise Refusal("no such track", "The track is gone.")

    def slot(self, track, n):
        slots = track.clip_slots
        if not 0 <= n < len(slots):
            raise Refusal("no such slot", "There are %d slots, not %d." % (len(slots), n + 1))
        return slots[n]

    def device(self, number, path):
        """`path`: 0 is the first device of the track; [0, 0, 1] is device 1 in chain 0 of device 0."""
        path = [path] if isinstance(path, int) else list(path)
        here = self.track(number).devices
        try:
            d = here[path[0]]
            for chain, k in zip(path[1::2], path[2::2]):
                d = d.chains[chain].devices[k]
        except (IndexError, AttributeError):
            raise Refusal("no such device", "There is no device at %s." % path)
        return d

    # --- reading ---

    def do_allow(self, what):
        self.allow(what)
        return {"allowed": what}
        yield

    def do_about(self):
        a, s = self.app, self.song
        tracks = [{"number": self.mark_of(t), "used": self.used(t), "midi": bool(t.has_midi_input)} for t in s.tracks]
        out = {
            "live": "%s.%s.%s" % (a.get_major_version(), a.get_minor_version(), a.get_bugfix_version()),
            "version": self._ask(a, "get_version_string"),
            "build": self._ask(a, "get_build_id"),
            "edition": self._ask(a, "get_variant"),
            "python": sys.version.split()[0],
            "missing_features": plain(self.get(a, "unavailable_features", ())),
            "push_apps": self.get(a, "number_of_push_apps_running"),
            "control_surfaces": [type(c).__name__ for c in (self.get(a, "control_surfaces", ()) or ()) if c is not None],
            "dialog": self._dialog(),
            "cpu": self.get(a, "average_process_usage"),
            "tempo": s.tempo,
            "playing": bool(s.is_playing),
            "saved": bool(self.get(s, "file_path", "")),
            "count_in": self.get(s, "count_in_duration"),
            "tracks": tracks,
            "returns": len(s.return_tracks),
            "allowed": self.allowed,
            "missing_in_this_live": sorted(self.gaps),
        }
        return out
        yield

    def _ask(self, thing, name):
        f = self.get(thing, name)
        try:
            return plain(f()) if f else None
        except Exception:
            return None

    def _dialog(self):
        a = self.app
        n = self.get(a, "open_dialog_count", 0)
        return {"open": n, "text": self.get(a, "current_dialog_message", "") if n else "", "buttons": self.get(a, "current_dialog_button_count", 0) if n else 0}

    def do_dialog(self, press_ok=False):
        """Reads an open message. It can only press a button that is alone, so never "save" or "don't"."""
        d = self._dialog()
        if press_ok and d["open"]:
            if d["buttons"] != 1:
                raise Refusal("owner", "This message has %d buttons. The owner has to answer it." % d["buttons"])
            self.app.press_current_dialog_button(0)
            yield
            d["pressed"] = True
        return d
        yield

    def _root(self, name):
        if name not in ROOTS:
            raise Refusal("error", "Browser places are: %s." % ", ".join(ROOTS))
        root = self.get(self.app.browser, name)
        if root is None:
            raise Refusal("missing", "This Live's browser has no '%s'." % name)
        return root

    def _walk(self, item, path, depth):
        for child in item.children:
            here = path + [child.name]
            yield child, here
            if depth > 1:
                for x in self._walk(child, here, depth - 1):
                    yield x

    def do_find(self, root, under=(), names=None, text=None, loadable=True, depth=8, limit=2000):
        """Items of the browser: under a folder (list of names), with one of `names`, or with `text`."""
        item, start = self._root(root), []
        for step in under:
            for c in item.children:
                if c.name.lower() == step.lower():
                    item, start = c, start + [c.name]
                    break
            else:
                raise Refusal("not found", "The browser has no '%s' under %s." % (step, "/".join([root] + start)))
            yield MORE
        wanted = None if names is None else {n.lower() for n in names}
        found, seen = [], 0
        for c, path in self._walk(item, start, depth):
            seen += 1
            name = c.name
            stem = name.rsplit(".", 1)[0] if name.lower().endswith((".adg", ".adv", ".amxd", ".vstpreset")) else name
            if (not loadable or c.is_loadable) and (wanted is None or name.lower() in wanted or stem.lower() in wanted) and (text is None or text.lower() in name.lower()):
                found.append({"root": root, "path": path, "name": name, "uri": self.get(c, "uri", ""), "loadable": bool(c.is_loadable), "folder": bool(c.is_folder)})
                if len(found) >= limit:
                    break
            if seen % 10 == 0:
                yield MORE
        return {"seen": seen, "items": found}

    def _item(self, root, path):
        item = self._root(root)
        for step in path:
            for c in item.children:
                if c.name == step:
                    item = c
                    break
            else:
                raise Refusal("not found", "The browser has no '%s' in %s." % (step, "/".join([root] + list(path))))
        return item

    def _text(self, p, v):
        try:
            return p.str_for_value(v)
        except Exception as e:
            return "? " + type(e).__name__

    def _parameter(self, i, p, points):
        low, high, q = p.min, p.max, bool(p.is_quantized)
        out = {"i": i, "name": p.name, "original": self.get(p, "original_name"), "min": low, "max": high, "value": p.value, "text": self._text(p, p.value), "quantized": q, "enabled": bool(self.get(p, "is_enabled", True))}
        if q:
            try:
                out["items"] = plain(p.value_items)
            except Exception:
                pass
        if points:
            v = [low + x * (high - low) for x in points]
            out["texts"] = [self._text(p, float(round(x)) if q else x) for x in v]
        return out

    def do_device(self, track, device=0, points=()):
        d = self.device(track, device)
        out = self._head(d)
        out["parameters"] = []
        for i, p in enumerate(d.parameters):
            out["parameters"].append(self._parameter(i, p, points))
            if i % 8 == 7:
                yield MORE
        if out["rack"]:
            out["chains"] = [[self._head(x) for x in c.devices] for c in d.chains]
            out["macros_mapped"] = plain(self.get(d, "macros_mapped"))
        out["dialog"] = self._dialog()
        return out

    def _head(self, d):
        kind = int(d.type)
        return {"name": d.name, "class": d.class_name, "display": self.get(d, "class_display_name"), "type": TYPES.get(kind, kind), "active": bool(self.get(d, "is_active", True)), "latency": self.get(d, "latency_in_samples"), "latency_ms": self.get(d, "latency_in_ms"), "rack": bool(d.can_have_chains)}

    def do_devices(self, track):
        return [self._head(d) for d in self.track(track).devices]
        yield

    def do_all_names(self, track, device=0):
        """Every control that the plugin itself reports, also those that Live does not show."""
        f = self.get(self.device(track, device), "get_parameter_names")
        return plain(f()) if f else None
        yield

    def do_cpu(self, seconds=3.0):
        a, seen, worst = self.app, [], 0.0
        end = time.time() + seconds
        while time.time() < end:
            v = self.get(a, "average_process_usage")
            if v is None:
                return {"mean": None, "peak": None}
            seen.append(v)
            worst = max(worst, self.get(a, "peak_process_usage", 0.0) or 0.0)
            yield
        return {"mean": sum(seen) / max(1, len(seen)), "peak": worst, "highest_mean": max(seen or [0])}

    def do_meter(self, track, seconds=1.0):
        t, top = self.track(track), 0.0
        end = time.time() + seconds
        while time.time() < end:
            top = max(top, self.get(t, "output_meter_level", 0.0) or 0.0)
            yield
        return {"top": top, "end": self.get(t, "output_meter_level", 0.0)}

    def do_watch(self, track, device=0, seconds=20.0, note=""):
        """Tells what changes on a device while the owner does something in its window."""
        d = self.device(track, device)
        if note:
            self._show(note)

        def look():
            return {i: (p.name, self._text(p, p.value), p.value) for i, p in enumerate(d.parameters)}

        old, changes, begin = look(), [], time.time()
        latency = self.get(d, "latency_in_samples")
        while time.time() - begin < seconds and len(changes) < 500:
            yield
            new, now = look(), round(time.time() - begin, 2)
            for i in sorted(set(old) | set(new)):
                a, b = old.get(i), new.get(i)
                if a != b:
                    changes.append({"at": now, "i": i, "before": plain(a), "after": plain(b)})
            old = new
            if self.get(d, "latency_in_samples") != latency:
                latency = self.get(d, "latency_in_samples")
                changes.append({"at": now, "latency": latency})
        return {"changes": changes}

    def _show(self, text):
        try:
            self.c.show_message("Openata test robot: " + text)
        except Exception:
            self.gaps.add("c_instance.show_message")

    def do_say(self, text):
        self._show(text)
        return True
        yield

    # --- changing: tracks and devices ---

    def do_new_track(self, kind, name):
        make = {"midi": self.song.create_midi_track, "audio": self.song.create_audio_track}.get(kind)
        if make is None:
            raise Refusal("error", "A track is 'midi' or 'audio'.")
        before = len(self.song.tracks)
        t = make(-1)
        yield
        # The answer should be the track. If this Live gives nothing back, the new one is the last.
        if t is None or not hasattr(t, "devices"):
            if len(self.song.tracks) != before + 1:
                raise Refusal("error", "Live made no track.")
            t = self.song.tracks[before]
        number = self.adopt(t, name)
        for i in range(len(t.devices) - 1, -1, -1):
            t.delete_device(i)  # a default track that somebody saved may bring devices along
        return {"track": number, "devices": len(t.devices)}

    def do_load(self, root, path, track, seconds=60.0):
        """Loads a browser item at the end of a track of the robot."""
        t, item = self.track(track), self._item(root, path)
        if not item.is_loadable:
            raise Refusal("not loadable", "Live says that '%s' cannot be loaded." % item.name)
        browser, view = self.app.browser, self.song.view
        if self.get(browser, "hotswap_target") is not None:
            browser.hotswap_target = None  # otherwise the item would replace a device
        view.selected_track = t
        if not (yield from self.until(lambda: self.same(view.selected_track, t), 2)):
            raise Refusal("error", "Live did not select the track.")
        before, tracks, begin = len(t.devices), list(self.song.tracks), time.time()
        browser.load_item(item)
        yield from self.until(lambda: len(t.devices) > before or len(self.song.tracks) > len(tracks) or self._dialog()["open"], seconds)
        out = {"track": track, "device": None, "seconds": round(time.time() - begin, 3), "elsewhere": False}
        yield
        # Live puts an instrument that does not fit on a track of its own.
        for x in self.song.tracks:
            if not any(self.same(x, old) for old in tracks):
                t, before = x, 0
                out.update(track=self.adopt(x, "landed here"), elsewhere=True)
        if len(t.devices) > before:
            out.update(device=len(t.devices) - 1, head=self._head(t.devices[len(t.devices) - 1]))
        out["dialog"] = self._dialog()
        return out

    def do_duplicate(self, track, name):
        t = self.track(track)
        at = self.index(t)
        before = len(self.song.tracks)
        self.song.duplicate_track(at)
        if not (yield from self.until(lambda: len(self.song.tracks) > before, 20)):
            raise Refusal("error", "Live made no copy of the track.")
        yield
        return {"track": self.adopt(self.song.tracks[at + 1], name)}

    def do_delete_device(self, track, device):
        t = self.track(track)
        before = len(t.devices)
        if not 0 <= device < before:
            raise Refusal("no such device", "There is no device %d." % device)
        t.delete_device(device)
        yield
        return {"left": len(t.devices), "gone": len(t.devices) == before - 1, "dialog": self._dialog()}

    def do_delete_track(self, track):
        i = self.index(self.track(track))
        if len(self.song.tracks) == 1:
            raise Refusal("last track", "Live needs at least one track, so this one stays.")
        self.song.delete_track(i)
        yield
        return {"left": len(self.song.tracks)}

    def do_clean(self):
        """Takes away every track of the robot, and what it did to the Main track."""
        gone = 0
        self.song.stop_playing()
        yield
        for i in range(len(self.song.tracks) - 1, -1, -1):
            if self.mark_of(self.song.tracks[i]) and len(self.song.tracks) > 1:
                self.song.delete_track(i)
                gone += 1
                yield
        yield from self._main_back()
        return {"deleted": gone, "robot_tracks_left": len(self.song.tracks) - len(self.foreign())}

    def do_rename_device(self, track, device, name):
        d = self.device(track, device)
        d.name = name
        yield
        return {"name": d.name}

    # --- changing: controls ---

    def do_set(self, track, values, device=0):
        """`values`: list of [index, value]. The answer is read again at the next beat of the clock."""
        ps = self.device(track, device).parameters
        out = []
        for i, v in values:
            if not 0 <= i < len(ps):
                raise Refusal("error", "There are %d controls, not %d." % (len(ps), i + 1))
            p = ps[i]
            if not p.min <= v <= p.max:
                raise Refusal("error", "'%s' goes from %s to %s." % (p.name, p.min, p.max))
            try:
                p.value = v
                out.append({"i": i, "asked": v})
            except Exception as e:
                out.append({"i": i, "asked": v, "refused": str(e)})
        yield
        yield
        for o in out:
            p = ps[o["i"]]
            o.update(name=p.name, now=p.value, text=self._text(p, p.value))
        return out

    def do_protect(self, volume_db=-12.0, limiter=True):
        """Main track: a limiter at the end, and the volume down. It never turns the volume up."""
        m, v = self.song.master_track, None
        out = {"limiter": False}
        if limiter and not any(d.name == PREFIX + "Limiter" for d in m.devices):
            before = len(m.devices)
            try:
                m.insert_device("Limiter")
            except Exception as e:
                self.gaps.add("Track.insert_device")
                self.log("insert_device: %s" % e)
                yield from self._limiter_from_browser(m)
            yield
            if len(m.devices) > before:
                m.devices[len(m.devices) - 1].name = PREFIX + "Limiter"
        out["limiter"] = any(d.name == PREFIX + "Limiter" for d in m.devices)
        p = m.mixer_device.volume
        # The fader has no plain dB scale in the API. Search the place whose text is nearest from below.
        low, high = p.min, p.value
        for _ in range(24):
            v = 0.5 * (low + high)
            if self._db(self._text(p, v)) > volume_db:
                high = v
            else:
                low = v
        if self._db(self._text(p, p.value)) > volume_db:
            self.main.setdefault("volume", p.value)
            p.value = low
            yield
        out["volume"] = self._text(p, p.value)
        return out

    def _limiter_from_browser(self, m):
        for c, _ in self._walk(self._root("audio_effects"), [], 3):
            if c.name == "Limiter" and c.is_loadable:
                self.song.view.selected_track = m
                yield
                if self.same(self.song.view.selected_track, m):
                    self.app.browser.load_item(c)
                    yield
                return
            yield MORE

    @staticmethod
    def _db(text):
        t = text.lower().replace("db", "").replace(",", ".").replace("\u2212", "-").strip()
        try:
            return float(t)
        except ValueError:
            return -200.0 if "inf" in t else 200.0

    def _main_back(self):
        m = self.song.master_track
        for i in range(len(m.devices) - 1, -1, -1):
            if m.devices[i].name == PREFIX + "Limiter":
                m.delete_device(i)
                yield
        old = self.main.pop("volume", None)
        if old is not None:
            m.mixer_device.volume.value = old

    # --- changing: clips and playing ---

    def do_clip(self, track, notes, beats, slot=0, name="", loop=False):
        """A new MIDI clip. A note: [key, start, length, velocity] or a dictionary with more.

        The API of Live 12.3.6 knows no bend, slide or pressure per note. Only key, start, length,
        velocity, release velocity, chance and velocity range can be written."""
        s = self.slot(self.track(track), slot)
        if s.has_clip:
            raise Refusal("not empty", "There is already a clip in slot %d." % slot)
        s.create_clip(float(beats))
        yield
        c = s.clip
        c.name, c.looping = name or "robot", bool(loop)
        rows = [dict(zip(("pitch", "start_time", "duration", "velocity"), n)) if isinstance(n, (list, tuple)) else dict(n) for n in notes]
        try:
            c.add_new_notes(tuple(self.live.Clip.MidiNoteSpecification(**r) for r in rows))
        except AttributeError:
            self.gaps.add("Clip.add_new_notes")
            c.set_notes(tuple((r["pitch"], r["start_time"], r["duration"], r.get("velocity", 100), False) for r in rows))
        yield
        try:
            n = len(c.get_all_notes_extended())
        except Exception:
            n = len(c.get_notes(0.0, 0, float(beats), 128))
        return {"asked": len(rows), "notes": n}

    def do_audio_clip(self, track, file, slot=0, name=""):
        s = self.slot(self.track(track), slot)
        if s.has_clip:
            raise Refusal("not empty", "There is already a clip in slot %d." % slot)
        if not os.path.isfile(file):
            raise Refusal("error", "There is no such sound file.")
        make = self.get(s, "create_audio_clip")
        if make is None:
            raise Refusal("missing", "This Live cannot make an audio clip from a file. Drag the file onto the track by hand.")
        make(file)
        yield
        c = s.clip
        c.name = name or "robot"
        c.warping = False  # at its own speed, untouched
        yield
        return {"rate": self.get(c, "sample_rate"), "samples": self.get(c, "sample_length"), "gain": self.get(c, "gain_display_string")}

    def do_copy_clip(self, track, to_track, slot=0, to_slot=0):
        """Copies a clip as it is, bends and pressure included if Live keeps them."""
        source = self.slot(self.track(track), slot)
        target = self.slot(self.track(to_track), to_slot)
        if target.has_clip:
            raise Refusal("not empty", "There is already a clip in slot %d." % to_slot)
        source.duplicate_clip_to(target)
        yield from self.until(lambda: target.has_clip, 5)
        return {"copied": bool(target.has_clip), "beats": target.clip.length if target.has_clip else None}

    def do_delete_clip(self, track, slot=0):
        s = self.slot(self.track(track), slot)
        if s.has_clip:
            s.delete_clip()
        yield
        return {"empty": not s.has_clip}

    def do_automate(self, track, index, steps, device=0, slot=0):
        """Automation inside a clip: `steps` is a list of [start beat, length, value]."""
        s = self.slot(self.track(track), slot)
        p = self.device(track, device).parameters[index]
        if not s.has_clip:
            raise Refusal("error", "There is no clip in slot %d." % slot)
        c = s.clip
        e = c.automation_envelope(p)
        if e is None:
            e = c.create_automation_envelope(p)
        for i, (at, length, v) in enumerate(steps):
            e.insert_step(float(at), float(length), float(v))
            if i % 16 == 15:
                yield MORE
        p.re_enable_automation()
        yield
        return {"name": p.name, "state": int(p.automation_state), "values": [e.value_at_time(float(a) + 0.5 * float(n)) for a, n, _ in steps[:64]]}

    def do_volume(self, track, text_db):
        """The fader of a robot's track, at most 0 dB."""
        p = self.track(track).mixer_device.volume
        low, high = p.min, p.max
        for _ in range(24):
            v = 0.5 * (low + high)
            low, high = (low, v) if self._db(self._text(p, v)) > min(0.0, text_db) else (v, high)
        p.value = low
        yield
        return {"now": self._text(p, p.value)}

    def do_tempo(self, bpm):
        old = self.song.tempo
        self.song.tempo = float(bpm)
        yield
        return {"before": old, "now": self.song.tempo}

    def do_play(self, tracks=(), slot=0):
        """Starts the song, and the clips of these tracks together at the next bar."""
        yield from self._roll()
        for n in tracks:
            self.slot(self.track(n), slot).fire()
        yield
        return {"playing": bool(self.song.is_playing)}

    def do_stop(self):
        self.song.stop_all_clips(False)
        self.song.stop_playing()
        ok = yield from self.until(lambda: not self.song.is_playing, 5)
        return {"stopped": ok}

    def _roll(self):
        s = self.song
        s.clip_trigger_quantization = BAR
        if not s.is_playing:
            s.current_song_time = 0.0
            s.start_playing()
            if not (yield from self.until(lambda: s.is_playing and s.current_song_time > 0.05, 10)):
                raise Refusal("not playing", "Live does not start to play. Is an audio device chosen in Live's settings?")
        # Not in the last beat before a bar, so that all clips surely catch the same one.
        yield from self.until(lambda: s.current_song_time % 4.0 < 2.5, 10)

    def do_undo(self, steps=1):
        """Steps back, at most as often as the robot has changed something since Live loaded it. Live
        keeps one history for everybody: what the owner did after the robot goes first."""
        done = 0
        while done < min(steps, self.steps) and self.song.can_undo:
            self.song.undo()
            done += 1
            yield
        self.steps -= done
        return {"undone": done}

    # --- recording ---

    def _listen_to(self, rec, source, via):
        """Points the input of a recording track at another track, or at the Main output."""
        kinds = list(rec.available_input_routing_types)
        pick = None
        if via != "resampling" and source is not None:
            for k in kinds:
                if self.same(self.get(k, "attached_object"), source):
                    pick = k
                    break
            else:
                for k in kinds:
                    if k.display_name == source.name or k.display_name.endswith("-" + source.name):
                        pick = k
                        break
        if pick is None:
            for k in kinds:
                if self.get(k, "category") == RESAMPLING or k.display_name == "Resampling":
                    pick = k
                    break
        if pick is None:
            raise Refusal("no route", "None of the %d inputs that Live offers is this track or the Main output." % len(kinds))
        rec.input_routing_type = pick
        yield
        word = {"post_fx": "post fx", "pre_fx": "pre fx", "post_mixer": "post mixer"}.get(via)
        channels = list(rec.available_input_routing_channels)
        if word:
            for c in channels:
                if word in c.display_name.lower():
                    rec.input_routing_channel = c
                    yield
                    break
        return "%s, %s" % (pick.display_name if pick.display_name == "Resampling" else "track", rec.input_routing_channel.display_name)

    def do_record(self, sources, beats, via="post_fx", slot=0, events=()):
        """Plays the clips in `slot` of the source tracks and records each on a track of its own.
        `events`: [beat, track, device, index, value], controls that are turned on the way.

        Everything starts on the same bar, so the files can be compared sample by sample. The files
        stay on disk where Live put them; the answer names them."""
        s = self.song
        if s.is_playing:
            s.stop_playing()
            yield from self.until(lambda: not s.is_playing, 5)
        old = (s.clip_trigger_quantization, s.metronome)
        pairs, answer = [], []
        try:
            s.metronome = False
            for n in sources:
                t = self.track(n)
                rec = yield from self._recorder(len(pairs))
                route = yield from self._listen_to(rec, t, via)
                rec.current_monitoring_state = MONITOR_OFF
                if not rec.can_be_armed:
                    raise Refusal("error", "The recording track cannot be armed.")
                pairs.append((t, rec, route))
            for _, rec, _ in pairs:
                rec.arm = True
            yield
            if not all(rec.arm for _, rec, _ in pairs):
                raise Refusal("error", "Live armed only %d of %d recording tracks." % (sum(bool(r.arm) for _, r, _ in pairs), len(pairs)))
            yield from self._roll()
            for t, rec, _ in pairs:
                rec.clip_slots[0].fire()
                self.slot(t, slot).fire()
            if not (yield from self.until(lambda: all(r.clip_slots[0].is_recording for _, r, _ in pairs), 20)):
                raise Refusal("not recording", "The recording did not start.")
            start, loads, worst, meters, impact = s.current_song_time, [], 0.0, [0.0] * len(pairs), [0.0] * len(pairs)
            events = sorted(list(e) for e in events)
            while s.current_song_time < start + beats:
                if not s.is_playing:
                    raise Refusal("stopped", "Somebody stopped the song while it was recording.")
                while events and s.current_song_time >= start + events[0][0]:
                    _, n, device, i, v = events.pop(0)
                    self.device(n, device).parameters[i].value = v
                loads.append(self.get(self.app, "average_process_usage", 0.0) or 0.0)
                worst = max(worst, self.get(self.app, "peak_process_usage", 0.0) or 0.0)
                for i, (t, _, _) in enumerate(pairs):
                    meters[i] = max(meters[i], self.get(t, "output_meter_level", 0.0) or 0.0)
                    impact[i] = max(impact[i], self.get(t, "performance_impact", 0.0) or 0.0)
                yield
            for t, rec, _ in pairs:
                rec.stop_all_clips(False)
                t.stop_all_clips(False)
            still = lambda: any(r.clip_slots[0].has_clip and r.clip_slots[0].clip.is_recording for _, r, _ in pairs)
            if not (yield from self.until(lambda: not still(), 3)):
                s.stop_playing()  # stopping the song ends a recording for certain
                if not (yield from self.until(lambda: not still(), 5)):
                    raise Refusal("error", "The recording does not stop.")
            s.stop_playing()
            yield from self.until(lambda: not s.is_playing, 5)
            for i, (t, rec, route) in enumerate(pairs):
                c = rec.clip_slots[0].clip if rec.clip_slots[0].has_clip else None
                path = yield from self._file_of(c)
                answer.append({"track": self.mark_of(t), "file": path, "route": route, "rate": self.get(c, "sample_rate"), "samples": self.get(c, "sample_length"), "meter": meters[i], "impact": impact[i]})
            return {"files": answer, "first_beat": int(start // 4) * 4, "cpu_mean": sum(loads) / max(1, len(loads)), "cpu_peak": worst, "dialog": self._dialog()}
        finally:
            s.clip_trigger_quantization, s.metronome = old
            for _, rec, _ in pairs:
                try:
                    rec.arm = False
                except Exception:
                    pass

    def do_record_hand(self, track, beats, slot=0, note="play now"):
        """The owner plays, the robot records it into a clip on its own track."""
        s, t = self.song, self.track(track)
        where = self.slot(t, slot)
        if where.has_clip:
            raise Refusal("not empty", "There is already a clip in slot %d." % slot)
        old = s.clip_trigger_quantization
        try:
            s.view.selected_track = t
            t.arm = True
            yield
            yield from self._roll()
            where.fire()
            self._show(note)
            if not (yield from self.until(lambda: where.is_recording, 20)):
                raise Refusal("not recording", "The recording did not start.")
            start = s.current_song_time
            yield from self.until(lambda: s.current_song_time >= start + beats or not s.is_playing, beats * 60.0 / s.tempo + 10)
            t.stop_all_clips(False)
            yield from self.until(lambda: not (where.has_clip and where.clip.is_recording), 5)
            s.stop_playing()
            yield
        finally:
            s.clip_trigger_quantization = old
            t.arm = False
        c = where.clip if where.has_clip else None
        n = len(c.get_all_notes_extended()) if c is not None else 0
        return {"notes": n, "beats": c.length if c is not None else 0}

    def _recorder(self, n):
        """Recording track number n, new or used again with its slot emptied."""
        name = "recorder %d" % (n + 1)
        for t in self.song.tracks:
            if self.mark_of(t) and t.name.endswith(name):
                if t.clip_slots[0].has_clip:
                    t.clip_slots[0].delete_clip()
                    yield
                return t
        made = yield from self.do_new_track("audio", name)
        return self.track(made["track"])

    def _file_of(self, clip):
        """The path of a finished recording, once the file has stopped growing."""
        if clip is None:
            return None
        path = [None]

        def there():
            path[0] = self.get(clip, "file_path") or None
            return bool(path[0]) and os.path.isfile(path[0])

        if not (yield from self.until(there, 10)):
            return path[0]
        size, quiet = -1, 0
        while quiet < 5:
            new = os.path.getsize(path[0])
            size, quiet = new, quiet + 1 if new == size else 0
            yield
        return path[0]


# Commands that change the Set. Each one is refused in a Set that is not the robot's.
CHANGES = {"new_track", "load", "duplicate", "delete_device", "delete_track", "clean", "rename_device", "set", "protect", "clip", "audio_clip", "copy_clip", "delete_clip", "automate", "volume", "tempo", "play", "stop", "record", "record_hand", "undo"}
NO_STEP = {"play", "stop", "undo"}
