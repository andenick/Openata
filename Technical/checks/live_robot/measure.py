"""Reads sound files and compares two sounds by numbers: level, colour, pitch, delay, clicks.

Standard library only, and slow but plain. A comparison says how far two sounds are apart. It cannot
say whether a sound is good.
"""
import array
import cmath
import math
import os
import struct
import sys

FLOOR = 1e-12


def db(x):
    return 20.0 * math.log10(max(abs(x), 1e-10))


def power_db(x):
    return 10.0 * math.log10(max(x, 1e-20))


# --- files -------------------------------------------------------------------------------------


def _floats(raw, bits, is_float, big):
    """Any usual sample format as an array of floats, -1 to 1."""
    swap = big == (sys.byteorder == "little")
    if is_float:
        a = array.array("f" if bits == 32 else "d")
        a.frombytes(raw[: len(raw) // a.itemsize * a.itemsize])
        if swap:
            a.byteswap()
        return array.array("f", a)
    if bits == 24:
        n = len(raw) // 3
        raw = raw[: n * 3]
        wide = bytearray(4 * n)
        low, mid, high = (2, 1, 0) if big else (0, 1, 2)
        wide[1::4], wide[2::4], wide[3::4] = raw[low::3], raw[mid::3], raw[high::3]
        a = array.array("i")
        a.frombytes(bytes(wide))
        if sys.byteorder == "big":
            a.byteswap()
        scale = 2.0**-31
    else:
        a = array.array("h" if bits == 16 else "i")
        a.frombytes(raw[: len(raw) // a.itemsize * a.itemsize])
        if swap:
            a.byteswap()
        scale = 2.0**-15 if bits == 16 else 2.0**-31
    return array.array("f", [x * scale for x in a])


def _chunks(data, start, big):
    at = start
    while at + 8 <= len(data):
        name = data[at : at + 4]
        size = struct.unpack((">" if big else "<") + "I", data[at + 4 : at + 8])[0]
        # A file that was not closed properly may name no size or too big a one. Then the rest counts.
        size = min(size, len(data) - at - 8) if size else (len(data) - at - 8 if name in (b"data", b"SSND") else 0)
        yield name, data[at + 8 : at + 8 + size]
        at += 8 + size + (size & 1)


def read_sound(path):
    """(channels, rate): a list of float arrays, and samples per second. WAV and AIFF."""
    with open(path, "rb") as f:
        data = f.read()
    kind, form = data[:4], data[8:12]
    if kind in (b"RIFF", b"RF64") and form == b"WAVE":
        fmt = raw = None
        for name, body in _chunks(data, 12, False):
            if name == b"fmt ":
                code, n, rate, _, _, bits = struct.unpack("<HHIIHH", body[:16])
                if code == 0xFFFE and len(body) >= 26:
                    code = struct.unpack("<H", body[24:26])[0]
                fmt = (n, rate, bits, code == 3)
            elif name == b"data" and raw is None:
                raw = body
        if not fmt or raw is None:
            raise ValueError("The sound file is not complete.")
        n, rate, bits, is_float = fmt
        big = False
    elif kind == b"FORM" and form in (b"AIFF", b"AIFC"):
        fmt = raw = None
        for name, body in _chunks(data, 12, True):
            if name == b"COMM":
                n, _, bits = struct.unpack(">hIh", body[:8])
                e, m = struct.unpack(">HQ", body[8:18])
                rate = int(round(m * 2.0 ** ((e & 0x7FFF) - 16383 - 63)))
                code = body[18:22] if form == b"AIFC" else b"NONE"
                fmt = (n, rate, bits, code in (b"fl32", b"FL32", b"fl64"))
                big = code != b"sowt"
            elif name == b"SSND":
                raw = body[8 + struct.unpack(">I", body[:4])[0] :]
        if not fmt or raw is None:
            raise ValueError("The sound file is not complete.")
        n, rate, bits, is_float = fmt
    else:
        raise ValueError("This is neither a WAV nor an AIFF file.")
    if bits not in (16, 24, 32, 64) or n < 1:
        raise ValueError("Unknown sample format: %s bits, %s channels." % (bits, n))
    a = _floats(raw, bits, is_float, big)
    return [a[c::n] for c in range(n)], rate


def stereo(channels):
    return (channels[0], channels[1]) if len(channels) > 1 else (channels[0], channels[0])


def write_wav(path, channels, rate):
    """24 bit, which every Live reads. Never replaces a file."""
    n = min(len(c) for c in channels)
    ints = array.array("i", [0]) * (n * len(channels))
    for i, c in enumerate(channels):
        ints[i :: len(channels)] = array.array("i", [int(max(-1.0, min(0.99999988, x)) * 8388608.0) << 8 for x in c[:n]])
    if sys.byteorder == "big":
        ints.byteswap()
    wide = ints.tobytes()
    raw = bytearray(3 * len(ints))
    raw[0::3], raw[1::3], raw[2::3] = wide[1::4], wide[2::4], wide[3::4]
    w = 3 * len(channels)
    with open(path, "xb") as f:
        f.write(b"RIFF" + struct.pack("<I", 36 + len(raw)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, len(channels), rate, rate * w, w, 24) + b"data" + struct.pack("<I", len(raw)) + bytes(raw))


# --- one sound ---------------------------------------------------------------------------------


def fft(x):
    n = len(x)
    if n == 1:
        return x
    a, b = fft(x[0::2]), fft(x[1::2])
    t = [w * v for w, v in zip(_turns(n), b)]
    return [p + q for p, q in zip(a, t)] + [p - q for p, q in zip(a, t)]


_TURNS = {}


def _turns(n):
    if n not in _TURNS:
        _TURNS[n] = [cmath.exp(-2j * math.pi * k / n) for k in range(n // 2)]
    return _TURNS[n]


_WINDOW = {}


def _window(n):
    if n not in _WINDOW:
        _WINDOW[n] = [0.5 - 0.5 * math.cos(2 * math.pi * i / n) for i in range(n)]
    return _WINDOW[n]


def spectrum(sound, a, b, size=8192):
    """Mean power of both channels per line, over at most eight pieces between samples a and b."""
    l, r = sound
    a, b = max(0, a), min(b, len(l), len(r))
    count = max(1, min(8, (b - a) // size))
    step = (b - a - size) // max(1, count - 1) if count > 1 else 0
    w, out = _window(size), [0.0] * (size // 2 + 1)
    for i in range(count):
        s = a + i * step
        x = [complex(p, q) * k for p, q, k in zip(l[s : s + size], r[s : s + size], w)]
        x += [0j] * (size - len(x))
        z = fft(x)
        # Two real channels fit into one complex transform; the power of both is what counts here.
        for k in range(size // 2 + 1):
            p, q = z[k], z[-k % size]
            out[k] += p.real * p.real + p.imag * p.imag + q.real * q.real + q.imag * q.imag
    scale = 1.0 / (4.0 * count * 0.375 * size * size)
    return [v * scale for v in out]


BANDS = [31.5 * 2 ** (i / 3.0) for i in range(28)]


def bands(spec, rate):
    """Level in third-octave bands in dB, from 31.5 Hz to 16 kHz. None where the band holds no line."""
    size, out = (len(spec) - 1) * 2, []
    for f in BANDS:
        a, b = f / 2 ** (1 / 6.0) * size / rate, f * 2 ** (1 / 6.0) * size / rate
        k = range(int(math.ceil(a)), min(len(spec), int(math.ceil(b))))
        out.append(power_db(2 * sum(spec[i] for i in k)) if len(k) else None)
    return out


def level(sound, a=0, b=None):
    """Mean level (rms) of both channels in dB."""
    l, r = (c[max(0, a) : b] for c in sound)
    n = max(1, min(len(l), len(r)))
    return power_db((sum(x * x for x in l) + sum(x * x for x in r)) / (2 * n))


def peak(sound):
    return db(max((max(max(c), -min(c)) for c in sound if len(c)), default=0.0))


def broken(sound):
    return any(x != x or abs(x) > 1e6 for c in sound for x in c)


def peaks(spec, rate, most=6):
    """The strongest lines as (frequency, dB), placed between the bins with a parabola."""
    size = (len(spec) - 1) * 2
    top, found = max(spec) if spec else 0, []
    for k in range(3, len(spec) - 1):
        if spec[k] > spec[k - 1] and spec[k] >= spec[k + 1] and spec[k] > top * 1e-4:
            a, b, c = (math.log(max(v, 1e-30)) for v in spec[k - 1 : k + 2])
            d = a - 2 * b + c
            found.append(((k + (0.5 * (a - c) / d if d else 0.0)) * rate / size, power_db(spec[k])))
    found.sort(key=lambda p: -p[1])
    return found[:most]


def pitch(sound, rate, at, size=4096):
    """The pitch of one note in Hz at a place, or None: where the wave looks most like itself again."""
    x = [p + q for p, q in zip(sound[0][at : at + size], sound[1][at : at + size])]
    if len(x) < size:
        return None
    z = fft([complex(v * w) for v, w in zip(x, _window(size))] + [0j] * size)
    r = fft([complex(v.real * v.real + v.imag * v.imag) for v in z])
    first, last = max(2, rate // 1200), min(size // 2, rate // 50)
    # A window makes far places look less alike. This takes that out again, well enough up to half of it.
    w = _window(size)
    fade = sum(p * q for p, q in zip(w[last:], w)) / sum(v * v for v in w)
    like = [r[k].real / (r[0].real or 1.0) / (1 - (1 - fade) * (k / float(last)) ** 2) for k in range(last + 1)]
    tops = [k for k in range(first, last) if like[k] > like[k - 1] and like[k] >= like[k + 1]]
    best = max((like[k] for k in tops), default=0.0)
    if best < 0.5:
        return None
    k = next(k for k in tops if like[k] > 0.85 * best)
    p, q, s = like[k - 1 : k + 2]
    d = p - 2 * q + s
    return rate / (k + (0.5 * (p - s) / d if d else 0.0))


def clicks(sound, rate, a=0, b=None):
    """Loudest millisecond above about 6 kHz against the peak of the sound, in dB."""
    worst, ms = 0.0, max(1, rate // 1000)
    k = math.exp(-2 * math.pi * 6000.0 / rate)
    for c in sound:
        x = c[max(0, a) : b]
        for _ in range(3):  # three plain high-passes, 18 dB per octave
            low, y = 0.0, []
            for v in x:
                low += (1 - k) * (v - low)
                y.append(v - low)
            x = y
        for i in range(ms, len(x) - ms, ms):
            worst = max(worst, sum(v * v for v in x[i : i + ms]) / ms)
    return power_db(worst) - peak([c[max(0, a) : b] for c in sound])


# --- two sounds --------------------------------------------------------------------------------


def _hull(sound, hop):
    l, r = sound
    n = min(len(l), len(r)) // hop
    return [math.sqrt(sum(x * x for x in l[i * hop : (i + 1) * hop]) + sum(x * x for x in r[i * hop : (i + 1) * hop])) for i in range(n)]


def _attacks(hull):
    """How much louder the next five places are than the five before. Held low tones ripple; this does
    not follow them as much as the difference of neighbours would."""
    s = [0.0]
    for v in hull:
        s.append(s[-1] + v)
    n = len(hull)
    return [max(0.0, (s[min(n, i + 5)] - s[i]) - (s[i] - s[max(0, i - 5)])) for i in range(n)]


def delay(late, early, most):
    """How many samples `late` lags behind `early`, up to `most` either way, and how sure that is
    (1 = the same wave, 0 = nothing in common). First by loudness over time, then by the wave."""
    hop = 64
    a, b = _attacks(_hull(late, hop)), _attacks(_hull(early, hop))
    # The piece around the hardest attack of the early sound.
    mid = max(range(len(b)), key=b.__getitem__) if b else 0
    if not b or b[mid] <= 0 or not a or max(a) <= 0:
        return 0, 0.0
    size, start = 6144, max(0, mid * hop - 1024)
    e = [x + 0.7 * y for x, y in zip(early[0][start : start + size], early[1][start : start + size])]
    norm_e = math.sqrt(sum(x * x for x in e)) or 1.0
    scores = []
    for s in range(-(most // hop) - 1, most // hop + 2):
        p, q = (a[s:], b) if s >= 0 else (a, b[-s:])
        scores.append((sum(x * y for x, y in zip(p, q)), s))
    tried, best, lag = [], -1.0, 0
    for _, at in sorted(scores, reverse=True):
        # A few places that fit the loudness, none next to another. The wave decides between them.
        if any(abs(at - t) < 4 for t in tried):
            continue
        tried.append(at)
        for s in range((at - 2) * hop, (at + 2) * hop + 1):
            p = start + s
            if p < 0 or p + size // 2 > len(late[0]):
                continue
            v = sum(x * (y + 0.7 * z) for x, y, z in zip(e, late[0][p : p + size], late[1][p : p + size]))
            if v <= 0:
                continue
            if len(tried) == 1 or v > 0.5 * best * norm_e:  # only then is the exact likeness worth the work
                n = math.sqrt(sum((y + 0.7 * z) ** 2 for y, z in zip(late[0][p : p + size], late[1][p : p + size]))) or 1.0
                if v / n > best:
                    best, lag = v / n, s
        if best > 0.9 * norm_e or len(tried) == 5:
            break
    if best < 0.6 * norm_e:  # another wave: a free oscillator, for instance. Then loudness alone decides
        return tried[0] * hop, max(0.0, best / norm_e)
    return lag, best / norm_e


def piece(sound, rate, a, b):
    """What is compared of one stretch of sound."""
    spec = spectrum(sound, a, b)
    fine = spectrum(sound, a, min(b, a + 16384 + 8192), 16384) if b - a >= 16384 else spec
    return {"level": level(sound, a, b), "bands": bands(spec, rate), "peaks": peaks(fine, rate)}


def distance(x, y):
    """Two pieces: difference in level (dB), in colour (dB, mean over the bands that can be heard at
    equal level) and in pitch (cents, or None if the strongest lines have no partner)."""
    lv = x["level"] - y["level"]
    top = max((v for v in y["bands"] if v is not None), default=-200)
    use = [(p, q) for p, q in zip(x["bands"], y["bands"]) if p is not None and q is not None and max(q, p - lv) > top - 40]
    colour = sum(abs(p - lv - q) for p, q in use) / len(use) if use else 0.0
    cents = []
    for f, _ in y["peaks"]:
        near = [1200 * math.log2(g / f) for g, _ in x["peaks"] if g > 0 and abs(math.log2(g / f)) < 0.125]
        if near:
            cents.append(min(near, key=abs))
    cents.sort()
    n = len(cents)
    # Lines that moved by different amounts are no change of pitch: noise, or a sound full of beats.
    if n < len(y["peaks"]) / 2.0 or (n > 2 and cents[(3 * n) // 4] - cents[n // 4] > 8):
        cents = []
    return {"level": lv, "colour": colour, "cents": cents[len(cents) // 2] if cents else None}


def newest_sound(folder, after=0.0):
    """The newest sound file under a folder, for the case that Live names no path."""
    best = None
    for root, _, files in os.walk(folder):
        for n in files:
            if n.lower().endswith((".wav", ".aif", ".aiff")):
                p = os.path.join(root, n)
                t = os.path.getmtime(p)
                if t >= after and (best is None or t > best[0]):
                    best = (t, p)
    return best and best[1]
