"""Asks our own plugin library for its list of controls and lets it play without Live.

It loads the installed `.clap` file, which holds the same plugins as the `.vst3` file that Live uses,
and talks to it directly. So the comparison is always made with the very build that is on this PC,
whatever the plugins are called and however many there are. Standard library only.

    python offline.py list                          what is inside
    python offline.py catalogue catalogue.json      names, controls and value texts of every plugin
    python offline.py play thud out.wav             the test phrase, as a sound file
    python offline.py play synth out.wav --rate 44100 --buffer 128 --library Openata.clap
"""
import argparse
import array
import ctypes as C
import json
import math
import os
import sys

import measure

PLACES = [
    r"%CommonProgramFiles%\CLAP",
    r"%LOCALAPPDATA%\Programs\Common\CLAP",
]
NAMES = ["Openata.clap", "CommonTone.clap"]
BLOCK = 256


def buffer_frames(n):
    n = int(n)
    if not 1 <= n <= 1048576:
        raise ValueError("buffer must be between 1 and 1048576 frames")
    return n


def sample_rate(n):
    n = int(n)
    if not 8000 <= n <= 384000:
        raise ValueError("sample rate must be between 8000 and 384000 Hz")
    return n

Ptr, U32, I32, Dbl, Str, Bool = C.c_void_p, C.c_uint32, C.c_int32, C.c_double, C.c_char_p, C.c_bool


class Version(C.Structure):
    _fields_ = [("major", U32), ("minor", U32), ("revision", U32)]


class Entry(C.Structure):
    _fields_ = [("version", Version), ("init", C.CFUNCTYPE(Bool, Str)), ("deinit", C.CFUNCTYPE(None)), ("get_factory", C.CFUNCTYPE(Ptr, Str))]


class Descriptor(C.Structure):
    _fields_ = [("version", Version), ("id", Str), ("name", Str), ("vendor", Str), ("url", Str), ("manual_url", Str), ("support_url", Str), ("release", Str), ("description", Str), ("features", C.POINTER(Str))]


class Factory(C.Structure):
    _fields_ = [("count", C.CFUNCTYPE(U32, Ptr)), ("descriptor", C.CFUNCTYPE(C.POINTER(Descriptor), Ptr, U32)), ("create", C.CFUNCTYPE(Ptr, Ptr, Ptr, Str))]


class Host(C.Structure):
    _fields_ = [("version", Version), ("data", Ptr), ("name", Str), ("vendor", Str), ("url", Str), ("release", Str), ("get_extension", C.CFUNCTYPE(Ptr, Ptr, Str)), ("request_restart", C.CFUNCTYPE(None, Ptr)), ("request_process", C.CFUNCTYPE(None, Ptr)), ("request_callback", C.CFUNCTYPE(None, Ptr))]


class PluginTable(C.Structure):
    _fields_ = [("desc", Ptr), ("data", Ptr), ("init", C.CFUNCTYPE(Bool, Ptr)), ("destroy", C.CFUNCTYPE(None, Ptr)), ("activate", C.CFUNCTYPE(Bool, Ptr, Dbl, U32, U32)), ("deactivate", C.CFUNCTYPE(None, Ptr)), ("start", C.CFUNCTYPE(Bool, Ptr)), ("stop", C.CFUNCTYPE(None, Ptr)), ("reset", C.CFUNCTYPE(None, Ptr)), ("process", C.CFUNCTYPE(I32, Ptr, Ptr)), ("get_extension", C.CFUNCTYPE(Ptr, Ptr, Str)), ("on_main_thread", C.CFUNCTYPE(None, Ptr))]


class Header(C.Structure):
    _fields_ = [("size", U32), ("time", U32), ("space", C.c_uint16), ("type", C.c_uint16), ("flags", U32)]


class Note(C.Structure):
    _fields_ = [("head", Header), ("note_id", I32), ("port", C.c_int16), ("channel", C.c_int16), ("key", C.c_int16), ("velocity", Dbl)]


class ParamValue(C.Structure):
    _fields_ = [("head", Header), ("param", U32), ("cookie", Ptr), ("note_id", I32), ("port", C.c_int16), ("channel", C.c_int16), ("key", C.c_int16), ("value", Dbl)]


class Transport(C.Structure):
    _fields_ = [("head", Header), ("flags", U32), ("beats", C.c_int64), ("seconds", C.c_int64), ("tempo", Dbl), ("tempo_inc", Dbl), ("loop_a", C.c_int64), ("loop_b", C.c_int64), ("loop_sa", C.c_int64), ("loop_sb", C.c_int64), ("bar_start", C.c_int64), ("bar", I32), ("num", C.c_uint16), ("den", C.c_uint16)]


class Buffer(C.Structure):
    _fields_ = [("data32", Ptr), ("data64", Ptr), ("channels", U32), ("latency", U32), ("constant", C.c_uint64)]


class EventsIn(C.Structure):
    _fields_ = [("ctx", Ptr), ("size", C.CFUNCTYPE(U32, Ptr)), ("get", C.CFUNCTYPE(Ptr, Ptr, U32))]


class EventsOut(C.Structure):
    _fields_ = [("ctx", Ptr), ("push", C.CFUNCTYPE(Bool, Ptr, Ptr))]


class Process(C.Structure):
    _fields_ = [("steady", C.c_int64), ("frames", U32), ("transport", Ptr), ("inputs", Ptr), ("outputs", Ptr), ("n_in", U32), ("n_out", U32), ("events_in", Ptr), ("events_out", Ptr)]


class PortInfo(C.Structure):
    _fields_ = [("id", U32), ("name", C.c_char * 256), ("flags", U32), ("channels", U32), ("type", Str), ("in_place", U32)]


class ParamInfo(C.Structure):
    _fields_ = [("id", U32), ("flags", U32), ("cookie", Ptr), ("name", C.c_char * 256), ("module", C.c_char * 1024), ("min", Dbl), ("max", Dbl), ("default", Dbl)]


class Ports(C.Structure):
    _fields_ = [("count", C.CFUNCTYPE(U32, Ptr, Bool)), ("get", C.CFUNCTYPE(Bool, Ptr, U32, Bool, Ptr))]


class Params(C.Structure):
    _fields_ = [("count", C.CFUNCTYPE(U32, Ptr)), ("info", C.CFUNCTYPE(Bool, Ptr, U32, Ptr)), ("value", C.CFUNCTYPE(Bool, Ptr, U32, Ptr)), ("text", C.CFUNCTYPE(Bool, Ptr, U32, Dbl, Ptr, U32)), ("parse", C.CFUNCTYPE(Bool, Ptr, U32, Str, Ptr)), ("flush", C.CFUNCTYPE(None, Ptr, Ptr, Ptr))]


class Latency(C.Structure):
    _fields_ = [("get", C.CFUNCTYPE(U32, Ptr))]


STEPPED, AUTOMATABLE = 1, 1 << 5
TEMPO, BEATS, SECONDS, SIGNATURE, PLAYING = 1, 2, 4, 8, 16


def text(b):
    return b.decode("utf-8", "replace") if b else ""


class Library:
    """One `.clap` file. Keep it open as long as its plugins are used."""

    def __init__(self, path):
        self.path = path
        self.dll = C.CDLL(path)
        self.entry = Entry.in_dll(self.dll, "clap_entry")
        if not self.entry.init(os.fsencode(path) if os.name != "nt" else path.encode("utf-8")):
            raise RuntimeError("The library refuses to start.")
        f = self.entry.get_factory(b"clap.plugin-factory")
        if not f:
            raise RuntimeError("The library offers no plugins.")
        self.at, self.factory = f, C.cast(f, C.POINTER(Factory)).contents
        # Kept here, because the library may call back as long as it lives.
        self.host = Host(Version(1, 2, 2), None, b"Offline check", b"Openata", b"", b"1", C.CFUNCTYPE(Ptr, Ptr, Str)(lambda h, i: None), *(C.CFUNCTYPE(None, Ptr)(lambda h: None) for _ in range(3)))

    def plugins(self):
        out = []
        for i in range(self.factory.count(self.at)):
            d = self.factory.descriptor(self.at, i).contents
            features, k = [], 0
            while d.features and d.features[k]:
                features.append(text(d.features[k]))
                k += 1
            out.append({"id": text(d.id), "slug": text(d.id).split(".")[-1], "name": text(d.name), "vendor": text(d.vendor), "version": text(d.release), "kind": "instrument" if "instrument" in features else "midi" if "note-effect" in features else "effect", "features": features})
        return out

    def open(self, id_):
        p = self.factory.create(self.at, C.addressof(self.host), id_.encode())
        if not p:
            raise RuntimeError("The library does not make " + id_)
        return Plugin(self, p)


class Plugin:
    def __init__(self, lib, at):
        self.lib, self.at = lib, at
        self.table = C.cast(at, C.POINTER(PluginTable)).contents
        if not self.table.init(at):
            raise RuntimeError("The plugin refuses to start.")
        self.ports, self.params, self.lat = self._ext(b"clap.audio-ports", Ports), self._ext(b"clap.params", Params), self._ext(b"clap.latency", Latency)

    def _ext(self, name, kind):
        p = self.table.get_extension(self.at, name)
        return C.cast(p, C.POINTER(kind)).contents if p else None

    def close(self):
        self.table.destroy(self.at)

    def text_of(self, id_, value):
        b = C.create_string_buffer(256)
        return text(b.value) if self.params.text(self.at, id_, value, b, 256) else ""

    def controls(self):
        """Every control in the host's order: name, range, and its text at five places."""
        out = []
        for i in range(self.params.count(self.at) if self.params else 0):
            p = ParamInfo()
            if not self.params.info(self.at, i, C.addressof(p)):
                continue
            span = p.max - p.min
            stepped = bool(p.flags & STEPPED)
            texts = []
            for x in (0.0, 0.25, 0.5, 0.75, 1.0):
                v = p.min + x * span
                texts.append(self.text_of(p.id, math.floor(v + 0.5) if stepped else v))
            out.append({"id": p.id, "name": text(p.name), "group": text(p.module), "min": p.min, "max": p.max, "default": p.default, "start": (p.default - p.min) / span if span else 0.0, "start_text": self.text_of(p.id, p.default), "steps": round(span) + 1 if stepped else 0, "automatable": bool(p.flags & AUTOMATABLE), "texts": texts})
        return out

    def latency(self):
        return self.lat.get(self.at) if self.lat else 0

    def _activate(self, rate, buffer):
        if not self.table.activate(self.at, float(rate), 1, buffer):
            raise RuntimeError("The plugin refuses %s Hz with a %s-frame buffer." % (rate, buffer))

    def latency_at(self, rate, buffer=BLOCK):
        self._activate(rate, buffer_frames(buffer))
        try:
            return self.latency()
        finally:
            self.table.deactivate(self.at)

    def _count(self, is_input):
        out = []
        for i in range(self.ports.count(self.at, is_input) if self.ports else 0):
            p = PortInfo()
            self.ports.get(self.at, i, is_input, C.addressof(p))
            out.append(p.channels)
        return out

    def play(self, seconds, notes=(), sound=None, tempo=120.0, rate=48000, settings=(), silence=0, buffer=BLOCK):
        """Left and right as float arrays. `notes`: (start in seconds, length, key, velocity 0 to 127).
        `sound`: (left, right) for an effect. `settings`: (control id, value) before the first sample.
        `silence`: samples played before the song starts, so that free oscillators stand elsewhere."""
        buffer = buffer_frames(buffer)
        ins, outs = self._count(True), self._count(False)
        total, lead = int(seconds * rate), int(silence)
        n_all = total + lead

        def side(channels):
            data = [[(C.c_float * buffer)() for _ in range(n)] for n in channels]
            tables = [(Ptr * len(p))(*[C.addressof(c) for c in p]) for p in data]
            bufs = (Buffer * max(1, len(data)))(*[Buffer(C.addressof(t), None, len(p), 0, 0) for t, p in zip(tables, data)])
            return data, tables, bufs

        in_data, _keep1, in_bufs = side(ins)
        out_data, _keep2, out_bufs = side(outs)
        events = []
        for i, (pid, v) in enumerate(settings):
            events.append((0, -1, ParamValue(Header(C.sizeof(ParamValue), 0, 0, 5, 0), pid, None, -1, -1, -1, -1, v)))
        for i, (at, length, key, vel) in enumerate(notes):
            a = lead + int(round(at * rate))
            b = lead + int(round((at + length) * rate))
            events.append((a, 1, Note(Header(C.sizeof(Note), 0, 0, 0, 0), i, 0, 0, key, vel / 127.0)))
            events.append((max(a + 1, b), 0, Note(Header(C.sizeof(Note), 0, 0, 1, 0), i, 0, 0, key, 0.5)))
        events.sort(key=lambda e: (e[0], e[1]))
        now = []
        size = C.CFUNCTYPE(U32, Ptr)(lambda _: len(now))
        get = C.CFUNCTYPE(Ptr, Ptr, U32)(lambda _, i: C.addressof(now[i]))
        push = C.CFUNCTYPE(Bool, Ptr, Ptr)(lambda _, e: True)
        ein, eout = EventsIn(None, size, get), EventsOut(None, push)
        t = Transport(Header(C.sizeof(Transport), 0, 0, 9, 0), TEMPO | BEATS | SECONDS | SIGNATURE)
        t.tempo, t.num, t.den = tempo, 4, 4
        left, right = array.array("f"), array.array("f")
        self._activate(rate, buffer)
        started = False
        k = 0
        try:
            wait = self.latency()
            started = self.table.start(self.at)
            if not started:
                raise RuntimeError("The plugin refuses to start processing.")
            pos = 0
            while pos < n_all + wait:
                n = min(buffer, n_all + wait - pos)
                if pos < lead:
                    n = min(n, lead - pos)
                now[:] = []
                while k < len(events) and events[k][0] < pos + n:
                    events[k][2].head.time = max(0, events[k][0] - pos)
                    now.append(events[k][2])
                    k += 1
                song = pos - lead
                if song >= 0:
                    t.flags |= PLAYING
                    beats = song / rate * tempo / 60.0
                    t.beats, t.seconds = int(beats * (1 << 31)), int(song / rate * (1 << 31))
                    t.bar = int(beats // 4)
                    t.bar_start = t.bar * 4 * (1 << 31)
                if sound and in_data:
                    for c, wave in zip(in_data[0], sound):
                        part = wave[max(0, song):song + n] if song >= 0 else array.array("f")
                        part = array.array("f", part)
                        part.extend([0.0] * (n - len(part)))
                        C.memmove(c, part.tobytes(), 4 * n)
                job = Process(pos, n, C.addressof(t), C.addressof(in_bufs) if ins else None, C.addressof(out_bufs) if outs else None, len(ins), len(outs), C.addressof(ein), C.addressof(eout))
                if self.table.process(self.at, C.addressof(job)) == 0:
                    raise RuntimeError("The plugin reports an error while playing.")
                for store, c in zip((left, right), out_data[0]):
                    store.frombytes(C.string_at(c, 4 * n))
                pos += n
        finally:
            if started:
                self.table.stop(self.at)
            self.table.deactivate(self.at)
        if len(outs) and outs[0] == 1:
            right = array.array("f", left)
        # The delay that the plugin reports is taken out, as Live promises to do.
        return left[lead + wait:], right[lead + wait:], wait


def find_library(given=None):
    if given:
        return given
    for place in PLACES:
        for name in NAMES:
            p = os.path.join(os.path.expandvars(place), name)
            if os.path.isfile(p):
                return p
    return None


def catalogue(lib, rate=48000, buffer=BLOCK):
    out = []
    for d in lib.plugins():
        p = lib.open(d["id"])
        try:
            d["controls"] = p.controls()
            d["latency_samples"] = p.latency_at(rate, buffer=buffer)
            # Preserve the older field for tools that expect a 48 kHz measurement.
            d["latency_at_48k"] = d["latency_samples"] if rate == 48000 else p.latency_at(48000, buffer=buffer)
        finally:
            p.close()
        out.append(d)
    return {"made_from": os.path.basename(lib.path), "rate": rate, "buffer": buffer, "plugins": out}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("args", nargs="*")
    parser.add_argument("--library")
    parser.add_argument("--rate", type=sample_rate, default=48000)
    parser.add_argument("--buffer", type=buffer_frames, default=BLOCK)
    options = parser.parse_intermixed_args(argv)
    a = options.args
    path = find_library(options.library)
    if not a or not path:
        print(__doc__ if path else "No .clap file of ours was found. Name it with --library.")
        return 1
    if len(a) != {"list": 1, "catalogue": 2, "play": 3}.get(a[0]):
        parser.error("Expected list, catalogue FILE, or play SLUG FILE.")
    lib = Library(path)
    if a[0] == "list":
        for d in lib.plugins():
            print(d["slug"], d["kind"], d["name"], d["vendor"], sep="\t")
    elif a[0] == "catalogue":
        with open(a[1], "w", encoding="utf-8") as f:
            json.dump(catalogue(lib, options.rate, options.buffer), f, ensure_ascii=False, indent=1)
    elif a[0] == "play":
        d = next((d for d in lib.plugins() if d["slug"] == a[1]), None)
        if d is None:
            parser.error("Unknown plugin %s. Use list to see the installed slugs." % a[1])
        import phrases
        p = lib.open(d["id"])
        try:
            effect = d["kind"] == "effect"
            l, r, wait = p.play(phrases.EFFECT_SECONDS if effect else phrases.SECONDS,
                                sound=phrases.effect_sound(options.rate) if effect else None,
                                notes=() if effect else phrases.notes_in_seconds(d),
                                rate=options.rate, buffer=options.buffer)
        finally:
            p.close()
        measure.write_wav(a[2], (l, r), options.rate)
        print(d["name"], "delay", wait, "peak", round(measure.db(max(map(abs, l))), 1), "dB")
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.exit(main())
