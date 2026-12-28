"""Small plugins in plain Python, so that the tests need neither Live nor our library."""
import array
import math


def _controls(names, stepped=()):
    out = []
    for i, n in enumerate(names):
        steps = 3 if n in stepped else 0
        text = (lambda v: ("Off", "2x", "4x")[int(v + 0.5)]) if steps else (lambda v: "%d %%" % round(100 * v))
        top = 2.0 if steps else 1.0
        start = 0.0 if steps else 0.5
        out.append({"id": 100 + i, "name": n, "group": "", "min": 0.0, "max": top, "default": start * top, "start": start, "start_text": text(start * top), "steps": steps, "automatable": True, "texts": [text(math.floor(x * top + 0.5) if steps else x) for x in (0, 0.25, 0.5, 0.75, 1)]})
    return out


NAMES = ["Tone", "Colour", "Decay", "Width", "Drive", "Shape", "Air", "Level", "Mix"]


def catalogue():
    out = []
    for slug, kind, delay in (("toy_keys", "instrument", 0), ("toy_organ", "instrument", 0), ("toy_echo", "effect", 0), ("toy_ahead", "effect", 512), ("toy_drive", "effect", 64)):
        names = NAMES[:8] + (["Oversampling"] if slug == "toy_drive" else ["Mix"])
        out.append({"id": "org.toy." + slug, "slug": slug, "name": slug.replace("_", " ").title(), "vendor": "Toy Maker", "version": "1", "kind": kind, "features": [kind], "controls": _controls(names, ("Oversampling",)), "latency_at_48k": delay})
    return {"made_from": "toys", "plugins": out}


class Library:
    path = "toys"

    def __init__(self):
        self.known = {p["id"]: p for p in catalogue()["plugins"]}

    def plugins(self):
        return [{k: v for k, v in p.items() if k not in ("controls", "latency_at_48k")} for p in self.known.values()]

    def open(self, id_):
        return Plugin(self.known[id_])

    @staticmethod
    def texter(plugin, c):
        if c["steps"]:
            return lambda v: ("Off", "2x", "4x")[int(v * 2 + 0.5)]
        return lambda v: "%d %%" % round(100 * v)


class Plugin:
    def __init__(self, p):
        self.p = p

    def close(self):
        pass

    def controls(self):
        return self.p["controls"]

    def latency_at(self, rate, buffer=256):
        return self.p["latency_at_48k"]

    def play(self, seconds, notes=(), sound=None, tempo=120.0, rate=48000, settings=(), silence=0, buffer=256):
        n, put = int(seconds * rate), dict(settings)
        tone, colour = put.get(100, 0.5), put.get(101, 0.5)
        l = array.array("f", bytes(4 * n))
        if self.p["kind"] == "instrument":
            slow = math.exp(-1.0 / rate) if self.p["slug"] == "toy_keys" else 1.0
            for a, length, key, vel in notes:
                w = 2 * math.pi * 440 * 2 ** ((key - 69) / 12.0) / rate
                g, first = 0.02 * vel / 127.0, int(a * rate)
                for i in range(first, min(n, int((a + length) * rate))):
                    x = math.sin(w * (i - first))
                    l[i] += g * (x + 2 * tone * x * x * x + (colour - 0.5) * math.sin(3 * w * (i - first)))
                    g *= slow
        elif sound:
            for i, x in enumerate(sound[0][:n]):
                l[i] = x
            if self.p["slug"] == "toy_echo":
                back = int(0.2 * rate)
                for i in range(back, n):
                    l[i] += 0.4 * l[i - back]
        return l, array.array("f", l), self.p["latency_at_48k"]


class Texts:
    """Gives the stand-in the value texts of our real library."""

    def __init__(self, lib):
        self.lib, self.kept = lib, {}

    def open(self, id_):
        return self.lib.open(id_)

    def texter(self, plugin, c):
        if plugin["id"] not in self.kept:
            self.kept[plugin["id"]] = self.lib.open(plugin["id"])
        p, span = self.kept[plugin["id"]], c["max"] - c["min"]
        return lambda v: p.text_of(c["id"], math.floor(c["min"] + v * span + 0.5) if c["steps"] else c["min"] + v * span)
