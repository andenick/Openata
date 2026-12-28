"""Runs the stand-in: time, sound, clips that start on the bar, faults on demand."""
import array
import json
import math
import os
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.dirname(HERE)]

import Live as fake  # noqa: E402
import measure  # noqa: E402
import toys  # noqa: E402


class World:
    PRE_ROLL = 113  # samples in a recorded file before the bar
    IDLE = 34567  # a plugin in Live has been running for a while before its first note

    def __init__(self, folder, plugins, library, faults=None, rate=48000, tracks="default", max_devices=(), racks=None, speed=0.02):
        self.folder, self.plugins, self.library, self.faults = folder, plugins, library, faults or {}
        self.rate, self.speed, self.waiting, self.timers, self.deleted, self.changes = rate, speed, [], [], [], []
        self.recordings, self.playing, self.turns, self.messages = {}, {}, [], []
        fake.WORLD = self
        self.song = fake.Song([])
        self.song._tracks += {
            "none": lambda: [],
            "default": lambda: [fake.Track(True, "1-MIDI"), fake.Track(True, "2-MIDI"), fake.Track(False, "3-Audio"), fake.Track(False, "4-Audio")],
            "music": lambda: [self._with_clip(fake.Track(True, "Verse"))],
        }[tracks]()
        self.app = fake.ApplicationObject(self._places(max_devices, racks or {}))
        self.changes[:] = []

    @staticmethod
    def _with_clip(track):
        track.clip_slots[0].create_clip(4.0)
        return track

    def _places(self, max_devices, racks):
        item, by = fake.BrowserItem, {}
        for p in self.plugins:
            if p["slug"] not in self.faults.get("not_listed", ()):
                by.setdefault(p["vendor"], []).append(item(p["name"], make=lambda p=p: self._plugin(p), uri="query:Plugins#VST3:%s:%s" % (p["vendor"], p["name"].replace(" ", "%20"))))
        known = {p["slug"]: p for p in self.plugins}
        rack_items = [item(n, make=lambda n=n, s=s: fake.RackDevice(n, known[s])) for n, s in racks.items()]
        tools = [item(d["name"], make=lambda d=d: fake.MaxDevice(d)) for d in max_devices]
        sounds = {}
        for path, slug in self.faults.get("sounds", {}).items():  # "Plugin/Sound": slug
            sounds.setdefault(path.split("/")[0], []).append(item(path.split("/")[1] + ".adg", make=lambda path=path, slug=slug: fake.RackDevice(path, known[slug])))
        library = [item("Openata", [item("Sounds", [item(k, v) for k, v in sounds.items()])])] if sounds else []
        if rack_items:
            library.append(item("Openata robot test", rack_items))
        if tools:
            library.append(item("Common Tone", [item("Max", tools)]))
        return {"plugins": [item("VST2", [item("Old thing", make=lambda: None)]), item("VST3", [item("Another maker", [item("Reverb", make=lambda: None)])] + [item(v, x) for v, x in by.items()])], "user_library": library}

    def _plugin(self, p):
        slug = p["slug"]
        if slug in self.faults.get("crash", ()):
            os._exit(3)
        if slug in self.faults.get("message", ()):
            self.app.open_dialog_count, self.app.current_dialog_message, self.app.current_dialog_button_count = 1, "The plug-in could not be opened.", 1
            return None
        return fake.PluginDevice(p)

    # --- called by the stand-in ---

    def changed(self, what):
        self.changes.append(what)

    def later(self, ticks, do):
        self.waiting.append([ticks, do])

    def touched(self, p):
        self.turns.append((self.song._time, p))

    def text_of(self, plugin, c):
        if self.library is None:
            return lambda v: "%.2f" % v
        return self.library.texter(plugin, c)

    def load(self, item):
        t = self.song.view.selected_track
        d = item._make()
        if d is None:
            return
        if d.type == 1 and not t.has_midi_input:  # an instrument does not fit on an audio track
            t = fake.Track(True, "%d-MIDI" % (len(self.song._tracks) + 1))
            self.song._tracks.append(t)
        t._devices.append(d)

    def fire(self, slot):
        t, now = slot.canonical_parent, self.song._time
        bar = math.ceil(now / 4.0 + 1e-9) * 4.0
        self.later_at(bar, lambda: self._begin(slot, t, bar))

    def later_at(self, beat, do):
        self.waiting.append([None, do, beat])

    def _begin(self, slot, t, bar):
        if slot.clip is not None:
            self.playing[t] = (slot.clip, bar)
        elif t.arm:
            c = fake.Clip(slot)
            c.is_recording, c._ready = True, False
            object.__setattr__(slot, "clip", c)
            self.recordings[t] = (c, bar)

    def stop_track(self, t):
        self.playing_before = dict(self.playing)
        if t in self.recordings:
            c, bar = self.recordings.pop(t)
            self._write(t, c, bar)
        self.later(1, lambda: self.playing.pop(t, None))

    def stop_everything(self):
        for t in list(self.recordings):
            self.stop_track(t)
        self.playing.clear()

    # --- sound ---

    def render(self, plugin, sound, notes, seconds, rate, settings):
        if plugin["slug"] in self.faults.get("silent", ()):
            e = array.array("f", bytes(4 * int(seconds * rate)))
            return e, e
        p = self.library.open(plugin["id"])
        try:
            l, r, wait = p.play(seconds, notes=notes, sound=sound, rate=rate, settings=settings, tempo=self.song.tempo, silence=self.IDLE)
        finally:
            p.close()
        k = 0.5 if plugin["slug"] in self.faults.get("quiet", ()) else 1.0
        if plugin["slug"] in self.faults.get("late", ()):
            l, r = (array.array("f", bytes(4 * wait)) + c for c in (l, r))
        return tuple(array.array("f", [k * x for x in c]) if k != 1.0 else c for c in (l, r))

    def beep(self, notes, seconds, rate):
        n = int(seconds * rate)
        out = array.array("f", bytes(4 * n))
        for a, length, key, _ in notes:
            f = 2 * math.pi * 440 * 2 ** ((key - 69) / 12.0) / rate
            for i in range(int(a * rate), min(n, int((a + length) * rate))):
                out[i] += 0.1 * math.sin(f * i)
        return out, out

    def _write(self, rec, clip, bar):
        """A finished recording becomes a file, and its path is known some beats later."""
        t = rec.input_routing_type
        sources = [t.attached_object] if t.category == 4 else [x for x in self.song._tracks if x is not rec and x in self.playing_before]
        seconds = (self.song._time - bar) * 60.0 / self.song.tempo
        n = int(seconds * self.rate)
        mix = [array.array("f", bytes(4 * (n + self.PRE_ROLL))) for _ in range(2)]
        for s in sources:
            source = self.playing_before.get(s)
            sound = s._post_fx(seconds, self.rate, source[0] if source else None)
            if t.category != 4 or rec.input_routing_channel.display_name == "Post FX":
                for m, c in zip(mix, sound):
                    k = min(len(c), n)
                    m[self.PRE_ROLL : self.PRE_ROLL + k] = array.array("f", [a + b for a, b in zip(m[self.PRE_ROLL : self.PRE_ROLL + k], c)])
        for at, p in self.turns:  # a change of oversampling tears a hole of 12 ms
            if at > bar and "versampl" in p.name:
                a = self.PRE_ROLL + int((at - bar) * 60.0 / self.song.tempo * self.rate)
                for m in mix:
                    m[a : a + int(0.012 * self.rate)] = array.array("f", bytes(4 * len(m[a : a + int(0.012 * self.rate)])))
        os.makedirs(self.folder, exist_ok=True)
        path = os.path.join(self.folder, "%04d %d.wav" % (len(os.listdir(self.folder)) + 1, time.time()))
        measure.write_wav(path, mix, self.rate)
        clip._file, clip.sample_rate, clip.sample_length = path, self.rate, len(mix[0])
        clip.length = self.song._time - bar
        self.later(2, lambda: object.__setattr__(clip, "is_recording", False))
        self.later(5, lambda: object.__setattr__(clip, "_ready", True))

    # --- time ---

    def tick(self):
        if self.song.is_playing:
            self.song._time += self.speed * self.song.tempo / 60.0
            for t in self.song._tracks:
                t.output_meter_level = 0.5 if t in self.playing else 0.0
        due = []
        for w in self.waiting:
            if w[0] is None:
                if self.song._time >= w[2]:
                    due.append(w)
            else:
                w[0] -= 1
                if w[0] <= 0:
                    due.append(w)
        self.waiting = [w for w in self.waiting if not any(w is d for d in due)]
        for d in due:
            d[1]()
        for t in self.timers:
            if t.running:
                t._callback()


class Instance:
    """What Live hands to a control surface."""

    def __init__(self, world):
        self.world, self.lines = world, []

    def song(self):
        return self.world.song

    def show_message(self, text):
        self.world.messages.append(text)

    def log_message(self, *text):
        self.lines.append(" ".join(map(str, text)))


def start(world, robot_folder):
    """Loads the robot as Live would."""
    import importlib

    sys.modules["Live"] = fake.as_module()
    parent, name = os.path.split(robot_folder)
    sys.path.insert(0, parent)
    for m in [m for m in sys.modules if m.split(".")[0] == name]:
        del sys.modules[m]
    c = Instance(world)
    return importlib.import_module(name).create_instance(c), c


def main():
    """python world.py settings.json: a stand-in that runs as a program of its own."""
    with open(sys.argv[1], encoding="utf-8") as f:
        o = json.load(f)
    if o.get("library"):
        import offline

        lib = toys.Texts(offline.Library(o["library"]))
    else:
        lib = toys.Library()
    with open(o["catalogue"], encoding="utf-8") as f:
        plugins = json.load(f)["plugins"]
    max_devices = []
    if o.get("max_index"):
        with open(o["max_index"], encoding="utf-8") as f:
            max_devices = json.load(f)["devices"]
    w = World(o["recordings"], plugins, lib, o.get("faults"), o.get("rate", 48000), o.get("tracks", "default"), max_devices, o.get("racks"), o.get("speed", 0.02))
    robot, c = start(w, o["robot"])
    print("ready", flush=True)
    seen = 0
    while os.getppid() == o["parent"] and not os.path.exists(o["stop"]):
        w.tick()
        robot.update_display()
        if len(fake.TRACE) != seen:
            seen = len(fake.TRACE)
            with open(o["trace"], "w", encoding="utf-8") as f:
                f.write("\n".join(sorted(fake.TRACE)))
        time.sleep(0.001)
    robot.disconnect()
    for line in c.lines:
        print(line)


if __name__ == "__main__":
    main()
