"""What all checks share: the connection, the list of plugins, the sounds they should make."""
import hashlib
import json
import os
import time

import measure
import offline
import phrases
from client import Client, LiveGone, RobotError
from results import Results

HERE = os.path.dirname(os.path.abspath(__file__))
LIMITS = {"level": 1.0, "colour": 1.5, "cents": 5.0}
SILENT = -80.0


def write_json(path, data):
    part = "%s.%d.part" % (path, os.getpid())
    with open(part, "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False, indent=1)
    os.replace(part, path)


def read_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def clean_text(t):
    return " ".join(str(t).replace("\u2212", "-").split())


class Session:
    def __init__(self, work, library=None, allow="nothing", again=(), only=(), minutes=None, say=print, extra=None):
        self.work, self.again, self.only, self.say = work, again, only, say
        self.extra = extra or {}
        self.until = time.time() + 60 * minutes if minutes else None
        self.client = Client(work, allow)
        self.path = offline.find_library(library)
        self.lib = self._list = self.rate = self.zero = None
        self.prepared_buffer = offline.BLOCK
        self.prepared_rate = 48000
        self.kept = {}  # tracks that stay for a whole check
        self._sounds = None  # our factory sounds in the User Library

    # --- our own library, without Live ---

    def library(self):
        if self.lib is None:
            if not self.path:
                raise RuntimeError("No .clap file of ours was found. Install it, or name it with --library.")
            self.lib = offline.Library(self.path)
        return self.lib

    def plugins(self, all_of_them=False):
        """The list made by `prepare`. Without it the list that came with this program, which may be
        older than the installed plugins."""
        if self._list is None:
            made = os.path.join(self.work, "catalogue.json")
            self.fallback = not os.path.isfile(made)
            catalogue = read_json(os.path.join(HERE, "catalogue_fallback.json") if self.fallback else made)
            self._list = catalogue["plugins"]
            self.prepared_buffer = offline.buffer_frames(catalogue.get("buffer", offline.BLOCK))
            self.prepared_rate = catalogue.get("rate", 48000)
        only = set(self.only)
        return [p for p in self._list if all_of_them or not only or p["slug"] in only or p["name"] in only]

    def of_kind(self, *kinds):
        return [p for p in self.plugins() if p["kind"] in kinds]

    @property
    def reference_buffer(self):
        return self.extra.get("buffer", self.prepared_buffer)

    def stamp(self):
        """Changes when another build is installed, so that old references are not used for it."""
        s = os.stat(self.path)
        return hashlib.sha256(("%d %d 4" % (s.st_size, int(s.st_mtime))).encode()).hexdigest()[:10]

    def reference(self, plugin, rate, settings=(), tag=""):
        """How the plugin sounds without Live, and how much it differs from itself from one time to
        the next. Kept on disk, because making it takes some seconds."""
        folder = os.path.join(self.work, "reference")
        os.makedirs(folder, exist_ok=True)
        buffer = self.reference_buffer
        base = os.path.join(folder, "%s%s-%d-b%d-%s" % (plugin["slug"], tag, rate, buffer, self.stamp()))
        if os.path.isfile(base + ".json") and os.path.isfile(base + ".wav"):
            ref = read_json(base + ".json")
            ref["sound"], _ = measure.read_sound(base + ".wav")
            return ref
        effect = plugin["kind"] == "effect"
        source = phrases.effect_sound(rate) if effect else None
        takes, wait = [], 0
        for silence in (0, 4111, 13007):
            p = self.library().open(plugin["id"])
            try:
                l, r, wait = p.play(phrases.EFFECT_SECONDS if effect else phrases.SECONDS, notes=() if effect else phrases.notes_in_seconds(plugin), sound=source, rate=rate, settings=settings, silence=silence, buffer=buffer)
            finally:
                p.close()
            # Live records files with whole numbers, which end at 0 dB.
            takes.append([measure.array.array("f", [max(-1.0, min(1.0, x)) for x in c]) for c in (l, r)])
        ref = {"rate": rate, "buffer": buffer, "latency": wait, "peak": measure.peak(takes[0]), "broken": any(measure.broken(t) for t in takes), "pieces": {}, "spread": {}, "steady": 0}
        for t in takes[1:]:
            lag, _ = measure.delay(t, takes[0], 2400)
            ref["steady"] = max(ref["steady"], abs(lag))
        for name, a, b in self.pieces(plugin, rate):
            got = [measure.piece(t, rate, a, b) for t in takes]
            far = [measure.distance(x, y) for x, y in ((got[1], got[0]), (got[2], got[0]), (got[2], got[1]))]
            ref["pieces"][name] = got
            for k in LIMITS:  # over all pieces: three takes say little about chance in a single one
                ref["spread"][k] = max(ref["spread"].get(k, 0.0), *(abs(d[k] or 0.0) for d in far))
        a, b = self.click_place(plugin, rate)
        ref["clicks"] = max(measure.clicks(t, rate, a, b) for t in takes)
        # `prepare` may be at the same plugin at the same time, so nothing half-written may be seen.
        part = "%s.%d.part" % (base, os.getpid())
        measure.write_wav(part, takes[0], rate)
        os.replace(part, base + ".wav")
        write_json(base + ".json", ref)
        ref["sound"] = takes[0]
        return ref

    def place(self, sound, ref, rate):
        """Where the recording begins, and how sure that is. It is looked for near the place that the
        dry sound has shown: a string machine sounds just like itself a second later, too."""
        zero, near = self.zero or 0, rate // 16
        lag, sure = measure.delay([c[zero:] for c in sound], ref, near)
        if sure < 0.3:
            far, better = measure.delay([c[zero:] for c in sound], ref, rate)
            if better > 0.8 and far > near:
                return zero + far, better
        return zero + lag, sure

    @staticmethod
    def pieces(plugin, rate):
        if plugin["kind"] == "effect":
            return [(n, int(a * rate), int(b * rate)) for n, a, b in phrases.effect_pieces()]
        return [(n, int(a * phrases.BEAT * rate), int(b * phrases.BEAT * rate)) for n, a, b in phrases.pieces()]

    @staticmethod
    def click_place(plugin, rate):
        return (rate, 3 * rate) if plugin["kind"] == "effect" else (int(9.2 * phrases.BEAT * rate), int(13.8 * phrases.BEAT * rate))

    def compare(self, plugin, ref, sound, rate, lag):
        """A recording against the reference: (verdict, notes, numbers)."""
        notes, worst, silent = [], {"level": 0.0, "colour": 0.0, "cents": 0.0}, 0
        if measure.broken(sound):
            return "fail", ["The recording holds values that are not a sound."], {}
        pieces = self.pieces(plugin, rate)
        for name, a, b in pieces:
            want = ref["pieces"][name]
            if b + lag > len(sound[0]):
                notes.append("%s: the recording is too short" % name)
                continue
            got = measure.piece(sound, rate, a + lag, b + lag)
            if want[0]["level"] < SILENT and got["level"] < SILENT:
                silent += 1
                continue
            if got["level"] < SILENT:
                notes.append("%s: silent in Live, %.1f dB without Live" % (name, want[0]["level"]))
                continue
            far = [measure.distance(got, w) for w in want]
            wrong = []
            for k, limit in LIMITS.items():
                v = min(abs(d[k]) if d[k] is not None else 0.0 for d in far)
                may = max(limit, 2.0 * ref["spread"][k])
                worst[k] = max(worst[k], v)
                if v > may:
                    wrong.append("%s %.1f instead of at most %.1f" % ({"level": "level (dB)", "colour": "colour (dB)", "cents": "pitch (cents)"}[k], v, may))
            if wrong:
                notes.append("%s: %s" % (name, ", ".join(wrong)))
        a, b = self.click_place(plugin, rate)
        c = measure.clicks(sound, rate, a + lag, b + lag)
        if c > ref["clicks"] + 6 and c > -40:
            notes.append("clicks: %.0f dB in Live, %.0f dB without Live" % (c, ref["clicks"]))
        numbers = {"level_dB": worst["level"], "colour_dB": worst["colour"], "pitch_cents": worst["cents"]}
        if silent == len(pieces):
            return "look", ["Silent with and without Live. The test phrase does not suit it."], numbers
        gone = [n for n in notes if "silent in Live" in n]
        return ("fail" if len(gone) + silent == len(pieces) else "look" if notes else "pass"), notes, numbers

    # --- Live ---

    def do(self, name, /, **args):
        return self.client.do(name, **args)

    def places(self):
        path = os.path.join(self.work, "places.json")
        if not os.path.isfile(path):
            raise RuntimeError("Please run check 'a' first. It finds the plugins in Live's browser.")
        return read_json(path)

    def load(self, plugin, kind=None, name=None):
        """A new track with this plugin: (track number, the answer of Live)."""
        place = self.places().get(plugin["slug"])
        if not place:
            raise RobotError("not found", "Live's browser does not show it.")
        t = self.do("new_track", kind=kind or ("audio" if plugin["kind"] == "effect" else "midi"), name=name or plugin["slug"])["track"]
        r = self.do("load", root="plugins", path=place, track=t)
        return r["track"], r

    def load_sound(self, plugin, name=None, sound=None):
        """Like `load`, but takes a factory sound of ours from the User Library if one is there. Those
        are Racks that switch MPE on, which Live does not do for a plugin alone. Third answer: was it one?"""
        if self._sounds is None:
            self._sounds = [i["path"] for i in self.do("find", root="user_library", text="", depth=8, silence=300)["items"] if "Sounds" in i["path"][:-1]]
        stem = lambda p: p[-1][:-4] if p[-1].lower().endswith(".adg") else p[-1]
        mine = [p for p in self._sounds if len(p) > 1 and p[-2] == plugin["name"] and (sound is None or stem(p) == sound)]
        if not mine:
            return self.load(plugin, name=name) + (False,)
        t = self.do("new_track", kind="audio" if plugin["kind"] == "effect" else "midi", name=name or plugin["slug"])["track"]
        r = self.do("load", root="user_library", path=mine[0], track=t)
        return r["track"], r, True

    def drop(self, *tracks):
        """Takes tracks away again; not worth an error if one is gone already."""
        for t in tracks:
            try:
                self.do("delete_track", track=t)
            except RobotError:
                pass

    def calibrate(self):
        """Plays our test sound through an empty track and records it. Gives Live's sample rate, the
        place where a recording begins, and proof that recording works before anything is judged."""
        if "dry" in self.kept:
            return
        self.do("tempo", bpm=phrases.TEMPO)
        t = self.do("new_track", kind="audio", name="dry sound")["track"]
        rate = self.rate or self.extra.get("rate", self.prepared_rate)
        while True:
            self.sound_file = self.test_sound(rate)
            self.do("audio_clip", track=t, file=self.sound_file)
            r = self.do("record", sources=[t], beats=phrases.EFFECT_SECONDS / phrases.BEAT + 1, via=self.route)
            sound, real = self.recording(r["files"][0])
            if real == rate:
                break
            self.do("delete_clip", track=t)  # Live runs at another rate: once more with a file at that rate
            rate = real
        want = phrases.effect_sound(rate)
        lag, sure = measure.delay(sound, want, rate)
        if sure < 0.8:
            raise RuntimeError("The first recording does not hold our test sound (likeness %.2f). Is a device of a default track in the way?" % sure)
        loud = measure.level(sound, rate + lag, 3 * rate + lag) - measure.level(want, rate, 3 * rate)
        if abs(loud) > 0.5:
            self.say("Attention: the dry sound comes back %.1f dB different. Levels below are corrected by that." % loud)
        self.rate, self.zero, self.offset = rate, lag, loud
        self.kept["dry"] = t
        self.say("Recording works: %d Hz, starts at sample %d, level %+.2f dB, route '%s'." % (rate, lag, loud, r["files"][0]["route"]))

    route = "post_fx"

    def test_sound(self, rate):
        path = os.path.join(self.work, "test_sound_%d.wav" % rate)
        if not os.path.isfile(path):
            measure.write_wav(path, phrases.effect_sound(rate), rate)
        return path

    def recording(self, f):
        if not f["file"]:
            raise RobotError("no file", "Live names no file for the recording.")
        channels, rate = measure.read_sound(f["file"])
        sound = measure.stereo(channels)
        if measure.peak(sound) < SILENT and f["meter"] > 0.01:
            raise RobotError("silent file", "The meter of the track moved, but the recording is silent. Try --route resampling.")
        return sound, rate

    def each(self, check, title, keys, work, setup=None):
        """Runs `work(key)` for every open item and writes each result at once. If Live stops, the item
        is marked, and the rest goes on as soon as Live and the robot are back."""
        r = Results(self.work, check, title)
        todo = r.todo(keys, self.again)
        self.say("%s: %d of %d to do" % (title, len(todo), len(keys)))
        ready = False
        for key in todo:
            if self.until and time.time() > self.until:
                self.say("Time is up. The same command goes on from here.")
                break
            if not ready:
                self.connect(r, setup)
                ready = True
            begin = time.time()
            r.begin(key)
            before = self.client.started
            try:
                verdict, notes, numbers = work(key)
            except RobotError as e:
                verdict, notes, numbers = "fail", ["%s: %s" % (e.kind, e)], {}
                if e.kind in ("not my set", "owner", "not playing"):
                    r.end(key, "skip", notes)
                    self.say(str(e))
                    break
                self.sweep()
            except (ValueError, OSError, RuntimeError) as e:
                verdict, notes, numbers = "fail", [str(e)], {}
                self.sweep()
            except LiveGone as e:
                self.say("%s: %s" % (key, e))
                self.kept = {}
                r.end(key, "crash", [str(e)])
                self.client.wait(float(self.extra.get("wait", 900)), self.say)
                if self.client.started == before:
                    r.end(key, "look", ["Live did not answer for a long time, but it did not stop."])
                ready = False
                continue
            numbers["seconds"] = round(time.time() - begin, 1)
            r.end(key, verdict, notes, **numbers)
            self.say("%-22s %-20s %s" % (key, r.data["items"][key]["verdict"], "; ".join(notes)[:150]))
        if self.client.sock is not None:
            r.about(missing_in_this_live=", ".join(self.do("about")["missing_in_this_live"]))
        self.finish()
        self.say("Result: %s  %s" % (r.count(), r.path[:-5] + ".md"))
        return r

    def connect(self, r, setup=None):
        if self.client.sock is None:
            self.client.wait(float(self.extra.get("wait", 900)), self.say)
        about = self.do("about")
        r.about(live=about["live"], edition=about["edition"], build=about["build"], python=about["python"], buffer=self.extra.get("buffer"), library=os.path.basename(self.path or ""), list_from="the installed library" if not getattr(self, "fallback", True) else "the list that came along", missing_in_this_live=", ".join(about["missing_in_this_live"]))
        self.do("protect")
        if setup:
            setup()
            if self.rate:
                r.about(rate=self.rate, reference_buffer=self.reference_buffer)

    def sweep(self):
        """After an error: everything of ours away, so that the next item starts clean."""
        self.kept = {}
        try:
            self.do("clean")
            self.do("protect")
        except RobotError as e:
            self.say("Could not tidy up: %s" % e)

    def finish(self):
        if self.client.sock is not None:
            try:
                self.do("clean")
            except (RobotError, LiveGone) as e:
                self.say("Could not tidy up: %s" % e)
        self.kept = {}
