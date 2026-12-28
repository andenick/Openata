"""A stand-in for the module `Live` that Ableton Live gives to its control surfaces.

It has only the parts that the robot uses, written after the descriptions in Live 12.3.6's own lists
(package ableton-live-stubs, MIT). It is strict where Live is strict: other threads, unknown names,
read-only values and wrong ranges give errors. Many answers come late, as in Live. It is not Live:
whatever passes here still has to pass there.
"""
import array
import os
import sys
import threading
import types

import measure

HOME = threading.get_ident()
TRACE = set()  # "Class.name" of everything that the robot touched


class Thing(object):
    """An object of Live: one thread only, and only known names can be set."""

    _settable = ()

    def __getattribute__(self, name):
        if not name.startswith("_") or name == "_live_ptr":
            frame = sys._getframe(1)
            if "OpenataTestRobot" in frame.f_code.co_filename:
                if threading.get_ident() != HOME:
                    raise RuntimeError("Live's objects may only be used in Live's main thread")
                cls = object.__getattribute__(self, "_public")()
                if "%s.%s" % (cls, name) in WORLD.faults.get("missing_names", ()):
                    raise AttributeError("'%s' object has no attribute '%s'" % (cls, name))
                TRACE.add("%s.%s" % (cls, name))
        return object.__getattribute__(self, name)

    def __setattr__(self, name, value):
        if not name.startswith("_") and "OpenataTestRobot" in sys._getframe(1).f_code.co_filename:
            cls = self._public()
            if name not in self._settable:
                raise AttributeError("can't set attribute '%s' of %s" % (name, cls))
            TRACE.add("%s.%s=" % (cls, name))
            WORLD.changed(cls + "." + name)
        object.__setattr__(self, name, value)

    def _public(self):
        return type(self).__name__

    @property
    def _live_ptr(self):
        return id(self)


class Vector(object):
    """Read only, no comparison and no negative places: the lists do not promise them."""

    def __init__(self, items):
        self._items = list(items)

    def __iter__(self):
        return iter(self._items)

    def __len__(self):
        return len(self._items)

    def __getitem__(self, i):
        if isinstance(i, int) and i < 0:
            raise IndexError("a negative place")
        return self._items[i]


# --- controls and devices ------------------------------------------------------------------------


class DeviceParameter(Thing):
    _settable = ("value",)

    def __init__(self, name, low=0.0, high=1.0, value=0.0, text=None, quantized=False, items=(), key=None):
        self._now = self._start = value
        self.name = self.original_name = name
        self.min, self.max, self.is_quantized, self._text, self._items = low, high, quantized, text or (lambda v: "%.2f" % v), items
        self.is_enabled, self.automation_state, self._key, self._follow = True, 0, key, []

    @property
    def value(self):
        return self._now

    @value.setter
    def value(self, v):
        if not isinstance(v, (int, float)):
            raise TypeError("a number is needed")
        if not self.min <= v <= self.max:
            raise RuntimeError("Invalid value. Check the parameters range with min/max")
        if not self.is_enabled:
            raise RuntimeError("Value cannot be set: the parameter is controlled by a macro")
        self._put(v)

    def _put(self, v):
        self._now = float(v)
        WORLD.touched(self)
        # What a macro turns moves with the next beat of the clock, not at once.
        for p in self._follow:
            WORLD.later(1, lambda p=p: p._put(p.min + (v - self.min) / (self.max - self.min) * (p.max - p.min)))

    @property
    def value_items(self):
        if not self.is_quantized:
            raise RuntimeError("only quantized parameters have value items")
        return Vector(self._items)

    def str_for_value(self, v):
        return self._text(v)

    def re_enable_automation(self):
        if self.automation_state == 2:
            self.automation_state = 1


class Device(Thing):
    _settable = ("name",)

    def __init__(self, name, class_name, type_, parameters):
        self.name, self.class_name, self.class_display_name, self.type = name, class_name, name, type_
        self.is_active, self.can_have_chains = True, False
        self.latency_in_samples, self.latency_in_ms = 0, 0.0
        self._parameters = [DeviceParameter("Device On", 0.0, 1.0, 1.0, lambda v: "On" if v else "Off", True, ("Off", "On"))] + parameters

    @property
    def parameters(self):
        return Vector(self._parameters)

    def _copy(self):
        d = self._make()
        for a, b in zip(self._parameters, d._parameters):
            if self._slug() not in WORLD.faults.get("forgets", ()):
                b._now = a._now
        d.name = self.name
        return d

    def _slug(self):
        return getattr(self, "_plugin", {}).get("slug")

    def _sound(self, sound, notes, seconds, rate, settings):
        return sound


class PluginDevice(Device):
    def __init__(self, plugin):
        self._plugin = plugin
        ps = []
        for c in plugin["controls"]:
            span = c["max"] - c["min"]
            ps.append(DeviceParameter(c["name"], 0.0, 1.0, c["start"], WORLD.text_of(plugin, c), key=(c["id"], c["min"], span)))
        if plugin["slug"] in WORLD.faults.get("wrong_order", ()):
            ps[0], ps[1] = ps[1], ps[0]
        if plugin["slug"] in WORLD.faults.get("wrong_text", ()):
            ps[2]._text = lambda v: "%.6f" % v
        Device.__init__(self, plugin["name"], "PluginDevice", 1 if plugin["kind"] == "instrument" else 2, ps)
        self._latency = plugin.get("latency_samples", plugin["latency_at_48k"])
        self.latency_in_ms = self._latency * 1000.0 / WORLD.rate

    @property
    def latency_in_samples(self):
        return self._latency + sum(int(32 * p._now) for p in self._parameters if "versampl" in p.name)

    @latency_in_samples.setter
    def latency_in_samples(self, v):
        pass

    def get_parameter_names(self, begin=0, end=-1):
        return Vector([p.name for p in self._parameters[1:]])

    def _make(self):
        return PluginDevice(self._plugin)

    def _sound(self, sound, notes, seconds, rate, settings):
        put = [(p._key[0], p._key[1] + settings.get(p, p._now) * p._key[2]) for p in self._parameters if p._key and (abs(settings.get(p, p._now) - p._start) > 1e-9)]
        return WORLD.render(self._plugin, sound, notes, seconds, rate, put)


class MaxDevice(Device):
    def __init__(self, entry):
        self._entry = entry
        ps = [DeviceParameter(p["name"], float(p.get("min") or 0), float(p.get("max") or 1), float(p.get("min") or 0)) for p in entry["parameters"]]
        self._kind = entry["type"]
        name, type_ = {"instrument": ("MxDeviceInstrument", 1), "audio_effect": ("MxDeviceAudioEffect", 2)}.get(entry["type"], ("MxDeviceMidiEffect", 4))
        Device.__init__(self, entry["name"], name, type_, ps)

    def _make(self):
        return MaxDevice(self._entry)

    def _sound(self, sound, notes, seconds, rate, settings):
        return WORLD.beep(notes, seconds, rate) if self._kind == "instrument" else sound


class Limiter(Device):
    def __init__(self):
        Device.__init__(self, "Limiter", "Limiter", 2, [DeviceParameter("Ceiling")])

    def _make(self):
        return Limiter()


class Chain(Thing):
    def __init__(self, devices):
        self._devices = devices

    @property
    def devices(self):
        return Vector(self._devices)


class RackDevice(Device):
    def __init__(self, name, plugin):
        inner = PluginDevice(plugin)
        macros = []
        for p in inner._parameters[1:9]:
            m = DeviceParameter(p.name, 0.0, 127.0, p._now * 127.0, lambda v: "%d" % v)
            m._follow.append(p)
            p.is_enabled = False
            macros.append(m)
        if name in WORLD.faults.get("wrong_macros", ()):
            macros[0]._follow, macros[1]._follow = macros[1]._follow, macros[0]._follow
        macros += [DeviceParameter("Macro %d" % (i + 1), 0.0, 127.0, 0.0) for i in range(8, 16)]
        Device.__init__(self, name, "InstrumentGroupDevice" if plugin["kind"] == "instrument" else "AudioEffectGroupDevice", 1 if plugin["kind"] == "instrument" else 2, macros)
        self._plugin, self._inner = plugin, inner
        self.can_have_chains, self.chains = True, Vector([Chain([inner])])
        self.macros_mapped = tuple(i < 8 for i in range(16))

    def _make(self):
        return RackDevice(self.name, self._plugin)

    def _sound(self, *a):
        return self._inner._sound(*a)


# --- clips and tracks ----------------------------------------------------------------------------


class MidiNoteSpecification(object):
    def __init__(self, pitch, start_time, duration, velocity=100.0, mute=False, probability=1.0, velocity_deviation=0.0, release_velocity=64.0):
        if not 0 <= pitch <= 127 or duration <= 0:
            raise ValueError("not a note")
        self.row = (pitch, float(start_time), float(duration), float(velocity))


class Envelope(Thing):
    def __init__(self):
        self._steps = []

    def insert_step(self, start, length, value):
        self._steps.append((start, length, value))

    def value_at_time(self, t):
        return next((v for a, n, v in reversed(self._steps) if a <= t < a + n), 0.0)


class Clip(Thing):
    _settable = ("name", "looping", "warping")

    def __init__(self, slot, length=4.0, file=None):
        self.name, self.length, self.looping, self.warping, self.is_recording = "", length, True, True, False
        self._notes, self._envelopes, self._file, self.canonical_parent, self._ready = [], {}, file, slot, True
        self.gain_display_string = "0.00 dB"
        if file:
            channels, self.sample_rate = measure.read_sound(file)
            self.sample_length = len(channels[0])

    @property
    def file_path(self):
        return self._file if self._ready and self._file else ""

    def add_new_notes(self, notes):
        if self._file:
            raise RuntimeError("Only MIDI clips have notes")
        self._notes += [n.row for n in notes]

    def get_all_notes_extended(self):
        return Vector(self._notes)

    def automation_envelope(self, p):
        return self._envelopes.get(p)

    def create_automation_envelope(self, p):
        self._envelopes[p] = Envelope()
        p.automation_state = 1
        return self._envelopes[p]


class ClipSlot(Thing):
    def __init__(self, track):
        self.clip, self.canonical_parent = None, track

    @property
    def has_clip(self):
        return self.clip is not None

    @property
    def is_recording(self):
        return self.clip is not None and self.clip.is_recording

    def _empty(self):
        if self.clip is not None:
            raise RuntimeError("The slot is not empty")

    def create_clip(self, length):
        self._empty()
        if not self.canonical_parent.has_midi_input:
            raise RuntimeError("Only MIDI tracks")
        self.clip = Clip(self, length)
        return self.clip

    def create_audio_clip(self, path):
        self._empty()
        if self.canonical_parent.has_midi_input:
            raise RuntimeError("Only audio tracks")
        self.clip = Clip(self, 12.0, path)
        return self.clip

    def delete_clip(self):
        if self.clip is None:
            raise RuntimeError("The slot is empty")
        self.clip = None

    def duplicate_clip_to(self, target):
        if self.clip is None:
            raise RuntimeError("The slot is empty")
        if target.canonical_parent.has_midi_input != self.canonical_parent.has_midi_input:
            raise RuntimeError("different kinds of tracks")
        c = Clip(target, self.clip.length, self.clip._file)
        c._notes = list(self.clip._notes)
        WORLD.later(2, lambda: object.__setattr__(target, "clip", c))

    def fire(self):
        WORLD.fire(self)


class RoutingChannel(Thing):
    def __init__(self, name):
        self.display_name = name


class RoutingType(Thing):
    def __init__(self, name, category, attached=None):
        self.display_name, self.category, self.attached_object = name, category, attached


class MixerDevice(Thing):
    def __init__(self):
        text = lambda v: "-inf dB" if v <= 0.0 else "%.1f dB" % ((v - 0.85) * 40.0 if v >= 0.4 else -18.0 - (0.4 - v) * 130.0)
        self.volume = DeviceParameter("Track Volume", 0.0, 1.0, 0.85, text)


class Track(Thing):
    _settable = ("name", "arm", "current_monitoring_state", "input_routing_type", "input_routing_channel")

    def __init__(self, midi, name):
        self.name, self.has_midi_input, self._devices, self._data = name, midi, [], {}
        self.can_be_armed, self.arm, self.is_foldable, self.current_monitoring_state = True, False, False, 1
        self.clip_slots, self.mixer_device = Vector([ClipSlot(self) for _ in range(8)]), MixerDevice()
        self.arrangement_clips, self.output_meter_level, self.performance_impact = Vector([]), 0.0, 0.0
        self._type, self._channel = RoutingType("Ext. In", 0), RoutingChannel("1/2")

    @property
    def devices(self):
        return Vector(self._devices)

    def set_data(self, key, value):
        self._data[key] = value

    def get_data(self, key, default):
        return self._data.get(key, default)

    def delete_device(self, i):
        del self._devices[i]
        WORLD.changed("Track.delete_device")

    def insert_device(self, name, index=-1):
        if name != "Limiter":
            raise RuntimeError("unknown device")
        self._devices.append(Limiter())
        WORLD.changed("Track.insert_device")

    @property
    def available_input_routing_types(self):
        out = [RoutingType("Ext. In", 0), RoutingType("Resampling", 2)]
        out += [RoutingType("%d-%s" % (i + 1, t.name), 4, t) for i, t in enumerate(WORLD.song._tracks) if t is not self]
        return Vector(out + [RoutingType("No Input", 6)])

    @property
    def input_routing_type(self):
        return self._type

    @input_routing_type.setter
    def input_routing_type(self, kind):
        if not isinstance(kind, RoutingType):
            raise ValueError("not an available routing type")
        self._type, self._channel = kind, self.available_input_routing_channels[0]

    @property
    def available_input_routing_channels(self):
        kind = self._type.category
        return Vector([RoutingChannel(n) for n in (("Pre FX", "Post FX", "Post Mixer") if kind == 4 else ("1/2",) if kind == 0 else ("",))])

    @property
    def input_routing_channel(self):
        return self._channel

    @input_routing_channel.setter
    def input_routing_channel(self, channel):
        if channel.display_name not in [c.display_name for c in self.available_input_routing_channels]:
            raise ValueError("not an available routing channel")
        self._channel = channel

    def stop_all_clips(self, quantized=True):
        WORLD.stop_track(self)

    def _post_fx(self, seconds, rate, clip):
        """What comes out of the devices of this track while this clip plays."""
        sound, notes, settings = None, [], {}
        if clip is not None and clip._file:
            channels, r = measure.read_sound(clip._file)
            l, rr = measure.stereo(channels)
            if r != rate:  # good enough for a stand-in
                l, rr = (array.array("f", [c[int(i * r / rate)] for i in range(int(len(c) * rate / r))]) for c in (l, rr))
            sound = (l, rr)
        elif clip is not None:
            beat = 60.0 / WORLD.song.tempo
            notes = [(a * beat, n * beat, k, v) for k, a, n, v in clip._notes]
            settings = {p: e.value_at_time(0.0) for p, e in clip._envelopes.items()}
        for d in self._devices:
            if d.type != 4:
                sound = d._sound(sound, notes, seconds, rate, settings)
        empty = array.array("f", bytes(4 * int(seconds * rate)))
        return sound or (empty, empty)


class SongView(Thing):
    _settable = ("selected_track",)

    def __init__(self):
        self.selected_track = None

    def _public(self):
        return "Song.View"


class Song(Thing):
    _settable = ("tempo", "current_song_time", "metronome", "clip_trigger_quantization")

    def __init__(self, tracks):
        self._tracks, self.return_tracks, self.master_track = tracks, Vector([]), Track(False, "Main")
        self.view, self.tempo, self.metronome, self.clip_trigger_quantization = SongView(), 100.0, True, 4
        self.is_playing, self._time, self.file_path, self.count_in_duration = False, 0.0, "", 0
        self._undo, self._depth = [], 0

    @property
    def tracks(self):
        return Vector(self._tracks)

    @property
    def current_song_time(self):
        return self._time

    @current_song_time.setter
    def current_song_time(self, t):
        self._time = t

    def _new(self, midi, index):
        if index not in (-1, None) and not 0 <= index <= len(self._tracks):
            raise RuntimeError("Invalid track index")
        WORLD.changed("Song.create_track")
        t = Track(midi, "%d-%s" % (len(self._tracks) + 1, "MIDI" if midi else "Audio"))
        self._tracks.insert(len(self._tracks) if index in (-1, None) else index, t)
        return t

    def create_midi_track(self, index=None):
        return self._new(True, index)

    def create_audio_track(self, index=None):
        return self._new(False, index)

    def delete_track(self, i):
        if len(self._tracks) == 1:
            raise RuntimeError("The last track cannot be deleted")
        if not 0 <= i < len(self._tracks):
            raise RuntimeError("Invalid track index")
        WORLD.changed("Song.delete_track")
        WORLD.deleted.append(self._tracks.pop(i).name)

    def duplicate_track(self, i):
        old = self._tracks[i]
        t = Track(old.has_midi_input, old.name)
        t._data = dict(old._data)
        t._devices = [d._copy() for d in old._devices]
        for a, b in zip(old.clip_slots, t.clip_slots):
            if a.clip is not None:
                c = Clip(b, a.clip.length, a.clip._file)
                c._notes = list(a.clip._notes)
                object.__setattr__(b, "clip", c)
        WORLD.later(2, lambda: self._tracks.insert(i + 1, t))

    def begin_undo_step(self):
        if self._depth == 0:
            self._undo.append(list(self._tracks))
        self._depth += 1

    def end_undo_step(self):
        self._depth = max(0, self._depth - 1)

    @property
    def can_undo(self):
        return bool(self._undo)

    def undo(self):
        self._tracks[:] = self._undo.pop()
        return "Undo"

    def start_playing(self):
        WORLD.later(2, lambda: object.__setattr__(self, "is_playing", True))

    def stop_playing(self):
        WORLD.stop_everything()
        WORLD.later(2, lambda: object.__setattr__(self, "is_playing", False))

    def stop_all_clips(self, quantized=True):
        WORLD.stop_everything()


# --- browser and program -------------------------------------------------------------------------


class BrowserItem(Thing):
    def __init__(self, name, children=(), make=None, uri=""):
        self.name, self._make, self.uri = name, make, uri
        self.is_folder, self.is_loadable, self.is_device, self.source = bool(children), make is not None, make is not None, ""
        self.children = Vector(children)


class Browser(Thing):
    _settable = ("hotswap_target",)

    def __init__(self, places):
        self.hotswap_target = None
        for name in ("plugins", "max_for_live", "user_library", "instruments", "audio_effects", "midi_effects", "current_project"):
            setattr(self, name, BrowserItem(name, places.get(name, ())))

    def load_item(self, item):
        if self.hotswap_target is not None:
            raise RuntimeError("the stand-in would now replace a device: hotswap is on")
        WORLD.changed("Browser.load_item")
        WORLD.load(item)


class ApplicationObject(Thing):
    def __init__(self, places):
        self.browser, self.unavailable_features = Browser(places), Vector([])
        self.number_of_push_apps_running, self.control_surfaces = 0, Vector([])
        self.open_dialog_count, self.current_dialog_message, self.current_dialog_button_count = 0, "", 0

    def _public(self):
        return "Application"

    average_process_usage = property(lambda self: 0.12 * WORLD.song.is_playing)
    peak_process_usage = property(lambda self: 0.2 * WORLD.song.is_playing)

    def get_major_version(self):
        return 12

    def get_minor_version(self):
        return 3

    def get_bugfix_version(self):
        return 6

    def get_version_string(self):
        return "12.3.6"

    def get_build_id(self):
        return "stand-in"

    def get_variant(self):
        return "Suite"

    def press_current_dialog_button(self, i):
        if not 0 <= i < self.current_dialog_button_count:
            raise RuntimeError("no such button")
        self.open_dialog_count, self.current_dialog_message, self.current_dialog_button_count = 0, "", 0


ApplicationObject.__name__ = "Application"  # as Live names it; the module has the plain name


class Timer(object):
    def __init__(self, callback, interval, repeat=False, start=False):
        self._callback, self.running = callback, start
        WORLD.timers.append(self)

    def stop(self):
        self.running = False

    def start(self):
        self.running = True


# The names under which the robot finds things, as in Live: Live.Song.Song, Live.Base.Timer ...
WORLD = None
Application = types.SimpleNamespace(get_application=lambda: WORLD.app)
Base = types.SimpleNamespace(Timer=Timer)
ClipModule = types.SimpleNamespace(MidiNoteSpecification=MidiNoteSpecification)


def as_module():
    """The module as the robot imports it. `Live.Clip` is a module there, not the class."""
    m = types.ModuleType("Live")
    m.Application, m.Clip, m.Base = Application, ClipModule, Base
    if "Base.Timer" in WORLD.faults.get("missing_names", ()):
        m.Base = types.SimpleNamespace()
    return m
