"""Notes and fingers of an instrument: what device.py says about them. The script behind it is voices.js. DEVICE_GUIDE.md, "Notes and fingers"."""
import json
from dataclasses import dataclass, field

from .device import Choice, Float, Group

# id: (name on the panel, what the player does, short name of the curve)
SOURCES = {
    "press": ("Press", "Pressing a held pad or key", "Press Crv"),
    "slide": ("Slide", "Moving a finger up the pad", "Slide Crv"),
    "side": ("Side", "Moving a finger left or right on the pad", "Side Crv"),
    "strip": ("Strip", "The touch strip or pitch wheel", "Strip Crv"),
    "wheel": ("Wheel", "The mod wheel", "Wheel Crv"),
    "lift": ("Lift", "Letting go fast or slowly", "Lift Crv"),
}
CHORDS = {
    "Off": (0,), "Octave": (0, 12), "Fifth": (0, 7), "Power": (0, 7, 12), "Major": (0, 4, 7), "Minor": (0, 3, 7), "Sus 2": (0, 2, 7), "Sus 4": (0, 5, 7), "Dim": (0, 3, 6), "Aug": (0, 4, 8),
    "Major 6": (0, 4, 7, 9), "Minor 6": (0, 3, 7, 9), "Major 7": (0, 4, 7, 11), "Minor 7": (0, 3, 7, 10), "Seventh": (0, 4, 7, 10), "Major 9": (0, 4, 7, 11, 14), "Minor 9": (0, 3, 7, 10, 14), "Ninth": (0, 4, 7, 10, 14),
}


@dataclass
class Play:
    """A goal is a Param that the voice (or, for those in `shared`, a gen~ that serves all notes) reads: 0 at rest, -1 to 1. The builder declares it."""
    goals: dict = field(default_factory=dict)     # {Param: name in the menus, at most 6 characters}
    shared: tuple = ()                            # goals that are one for all notes, such as a tremolo; the strongest finger decides
    press: tuple = ("", 0)                        # (goal, amount in %) to begin with. "pitch" is always there, "" is Off
    slide: tuple = ("", 0)
    side: tuple = ("pitch", 100)
    strip: tuple = ("pitch", 100)
    wheel: tuple = ("", 0)
    lift: tuple = ("", 0)
    menus: tuple = ("press", "slide", "side", "strip", "wheel")   # sources that the player can lead elsewhere; the others stay as they are above
    curves: tuple = ("press", "slide")            # sources with a Curve control
    chord: bool = False                           # adds Chord, Spread and Strum
    mode: object = "poly"                         # "poly", "mono" or "legato"; a tuple of two or three of them adds a menu, the first is the default
    priority: str = "last"                        # one voice: "last", "low" or "high"; with a menu for the mode there is one for this too
    pitch: str = "bend"                           # Param of the voice for the bend in semitones, -96 to 96
    raw: dict = field(default_factory=dict)       # {Param: source}: sends a source to the voice as it is. press, slide, wheel 0 to 1, side in semitones, strip and lift -1 to 1
    landing: bool = False                         # slide counts from where the finger landed (-1 to 1) instead of from the bottom of the pad (0 to 1)
    ring: float = 0                               # seconds a held note takes to fall by 60 dB; 0 for sounds that stay. Tells which note is the quietest

    def __post_init__(self):
        bad = [f"{s}: no goal '{getattr(self, s)[0]}'" for s in SOURCES if getattr(self, s)[0] not in ("", "pitch", *self.goals)]
        bad += [f"unknown source '{s}'" for s in (*self.menus, *self.curves, *self.raw.values()) if s not in SOURCES]
        bad += [f"curve of {s} needs its menu" for s in self.curves if s not in self.menus and s in SOURCES and self.goals]
        bad += [f"unknown goal '{g}' in shared" for g in self.shared if g not in self.goals]
        bad += [f"goal '{n}' is longer than 6 characters" for n in self.goals.values() if len(n) > 6]
        self.modes = (self.mode,) if isinstance(self.mode, str) else tuple(self.mode)
        bad += [f"unknown mode '{m}'" for m in self.modes if m not in MODES]
        if self.priority not in PRIORITIES:
            bad.append(f"unknown priority '{self.priority}'")
        if not self.goals:                        # nothing to choose from
            self.menus = self.curves = ()
        if bad:
            raise ValueError("Play: " + "; ".join(bad))

    @property
    def items(self):
        return ("Off", "Pitch", *self.goals.values())

    def _to(self, source):
        return ["", "pitch", *self.goals].index(getattr(self, source)[0])

    def params(self):
        """The controls, for Device.params."""
        out = []
        for s in self.menus:
            name, does, curve = SOURCES[s]
            pitch = "bends the note as far as the pad or wheel says" if s in ("side", "strip") else "moves it by up to an octave"
            out += [Choice(f"{s}_to", f"{name} To", f"What this changes: {does[0].lower() + does[1:]}. Pitch {pitch}.", self.items, self._to(s)),
                    Float(f"{s}_amt", f"{name} Depth", f"{does} counts this much. Below 0 it works the other way round.", -100, 100, getattr(self, s)[1], "%", short=name)]
            if s in self.curves:
                out.append(Float(f"{s}_curve", f"{name} Curve", "Above 0 the first part of the way does little and the end does a lot. Below 0 a light touch is enough.", -100, 100, 0, "%", short=curve))
        if self.chord:
            out += [Choice("chord", "Chord", "Adds notes to every key. They follow the finger on that key. Last Held plays the keys you last held together, from the key you press now.", (*CHORDS, "Last Held")),
                    Choice("spread", "Spread", "Close keeps the added notes together, Open lifts every second one by an octave, Wide spreads them over three octaves.", ("Close", "Open", "Wide")),
                    Float("strum", "Strum", "Time from one note of the chord to the next, from below. Below 0 it begins at the top. Let go early and the rest is not played.", -200, 200, 0, "ms")]
        if len(self.modes) > 1:
            out += [Choice("mode", "Voices", "Poly plays all keys. Mono plays one key at a time, and each new key strikes again. Legato strikes only when no other key is down, else it moves the pitch.",
                           [MODES[m] for m in MODE_ORDER], MODE_ORDER.index(self.modes[0]), short="Voices"),
                    Choice("priority", "Priority", "Which key sounds in Mono and Legato when several are down: the last, the lowest or the highest.", ("Last", "Low", "High"), PRIORITIES.index(self.priority))]
        return out

    def groups(self):
        """Two cards for Device.groups: the fingers, and what happens to keys."""
        ids = [p.id for p in self.params()]
        keys = [i for i in ids if i in ("chord", "spread", "strum", "mode", "priority")]
        return [Group(t, l) for t, l in (("Fingers", [i for i in ids if i not in keys]), ("Keys", keys)) if l]

    # ------------------------------------------------------------------ for the builder
    def signals(self):
        """{Param: (rest, lowest, highest)} of everything the script sends besides the controls."""
        return {self.pitch: (0, -96, 96), **{g: (0, -1, 1) for g in self.goals}, **{p: (0, -96, 96) if s == "side" else (0, -1, 1) for p, s in self.raw.items()}}

    def fixed(self):
        """What the script finds in P although there is no control for it."""
        return {} if len(self.modes) > 1 else {"mode": MODE_ORDER.index(self.modes[0]), "priority": PRIORITIES.index(self.priority)}

    def javascript(self):
        flat = lambda x: json.dumps(x, separators=(",", ":"))
        ids = [p.id for p in self.params()]
        table = dict(goals=list(self.goals), all=[int(g in self.shared) for g in self.goals], pitch=self.pitch, raw=list(self.raw), sources=[list(SOURCES).index(s) for s in self.raw.values()],
                     menu=[int(s in self.menus) for s in SOURCES], bends=[int(s in self.curves) for s in SOURCES], to=[self._to(s) for s in SOURCES], amount=[getattr(self, s)[1] for s in SOURCES], curve=[0] * 6,
                     route={i: 1 for i in ids if i.endswith(("_to", "_amt", "_curve"))}, landing=int(self.landing), ring=self.ring, stores=int(self.chord), chords=list(CHORDS.values()))
        return f"var PLAY = {flat(table)};\n"


MODES = {"poly": "Poly", "mono": "Mono", "legato": "Legato"}
MODE_ORDER, PRIORITIES = list(MODES), ["last", "low", "high"]
