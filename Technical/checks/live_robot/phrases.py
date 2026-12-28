"""What is played: one phrase for every instrument, one piece of sound for every effect."""
import array
import math
import random

TEMPO = 120.0
BEAT = 60.0 / TEMPO

# A scale of eight notes, then chords of 10, 16 and 32 notes. (start, length, first and last beat looked at)
SCALE = [0, 2, 4, 5, 7, 9, 11, 12]
CHORDS = [(10, 9, 3.0), (16, 14, 3.0), (32, 19, 3.0)]
BEATS = 28
SECONDS = BEATS * BEAT
TAIL_FROM = 26.0


def base(plugin):
    """Drums answer on the pads from C1, all others around middle C."""
    return 36 if "drum" in plugin.get("features", ()) else 48


def chord(count, low):
    """As many keys as asked for, spread over the keyboard like two hands and more."""
    steps = [0, 7, 12, 16, 19, 24, 28, 31, 36, 40]
    keys = [low + s for s in steps[:count]]
    k = low + 1
    while len(keys) < count:
        if k not in keys:
            keys.append(k)
        k += 1
    return sorted(keys)


def notes(plugin):
    """[key, start in beats, length in beats, velocity], as the robot takes them. Never more than 32 keys at once."""
    low = base(plugin)
    out = [(low + s, i, 0.8, 60 + 8 * i) for i, s in enumerate(SCALE)]
    for count, at, length in CHORDS:
        out += [(k, at, length, 90) for k in chord(count, low)]
    return out


def notes_in_seconds(plugin):
    """(start, length, key, velocity), as offline.py takes them."""
    return [(a * BEAT, n * BEAT, k, v) for k, a, n, v in notes(plugin)]


def pieces():
    """Name, first and last beat of the stretches that are compared."""
    out = [("note %d" % (i + 1), i + 0.05, i + 0.8) for i in range(len(SCALE))]
    return out + [("chord of %d" % c, at + 0.2, at + n - 0.1) for c, at, n in CHORDS]


EFFECT_SECONDS = 6.0


def effect_sound(rate):
    """Six seconds: a click, struck chords, a noise that fades, a low tone. Loudest sample -9 dB."""
    n, rnd = int(EFFECT_SECONDS * rate), random.Random(7)
    # Noise made of tones, so that it is the same noise at every sample rate.
    hiss = [(2 * math.pi * 200 * 35 ** rnd.random(), 2 * math.pi * rnd.random()) for _ in range(90)]
    l, r = array.array("f", bytes(4 * n)), array.array("f", bytes(4 * n))

    def add(at, seconds, wave, left=1.0, right=1.0):
        a = int(at * rate)
        for i in range(min(int(seconds * rate), n - a)):
            v = wave(i / rate)
            l[a + i] += v * left
            r[a + i] += v * right

    add(0.25, 0.002, lambda t: 0.35 * (1 - t / 0.002))
    for k, root in enumerate((110.0, 146.83, 98.0)):
        for j, m in enumerate((1.0, 1.4983, 2.0, 2.5198)):
            f = root * m * 2 * math.pi
            add(1.0 + k * 0.75, 0.75, lambda t, f=f: 0.05 * math.exp(-4 * t) * min(1.0, t / 0.001) * (math.sin(f * t) + 0.5 * math.sin(2 * f * t) + 0.3 * math.sin(3 * f * t) + 0.2 * math.sin(5 * f * t)), 1.0 - 0.15 * j, 0.55 + 0.15 * j)
    add(3.5, 0.4, lambda t: 0.01 * math.exp(-10 * t) * sum(math.sin(f * t + p) for f, p in hiss))
    add(4.25, 0.9, lambda t: 0.25 * min(1.0, t / 0.01, (0.9 - t) / 0.05) * math.sin(2 * math.pi * 55 * t))
    return l, r


def effect_pieces():
    return [("chords", 1.0, 3.2), ("noise", 3.5, 3.9), ("low tone", 4.3, 5.1)]
