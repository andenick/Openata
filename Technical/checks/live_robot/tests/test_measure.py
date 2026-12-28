"""The measuring itself, with sounds whose answer is known."""
import array
import math
import os
import random
import struct
import tempfile
import unittest

import helpers  # noqa: F401
import measure
import phrases

R = 48000


def tone(f, seconds=1.0, level=0.5, rate=R):
    a = array.array("f", [level * math.sin(2 * math.pi * f * i / rate) for i in range(int(seconds * rate))])
    return a, a


class Files(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.tmp.name, "a.wav")
        self.addCleanup(self.tmp.cleanup)

    def test_wav_there_and_back(self):
        l, _ = tone(440, 0.1)
        r = array.array("f", [-x for x in l])
        measure.write_wav(self.path, (l, r), R)
        c, rate = measure.read_sound(self.path)
        self.assertEqual((rate, len(c), len(c[0])), (R, 2, len(l)))
        self.assertLess(max(abs(a - b) for a, b in zip(c[0], l)), 1e-6)
        self.assertLess(max(abs(a - b) for a, b in zip(c[1], r)), 1e-6)

    def test_never_writes_over_a_file(self):
        measure.write_wav(self.path, tone(440, 0.01), R)
        with self.assertRaises(FileExistsError):
            measure.write_wav(self.path, tone(440, 0.01), R)

    def _write(self, data):
        with open(self.path, "wb") as f:
            f.write(data)

    def test_other_formats(self):
        want = [0.0, 0.5, -0.5, -1.0]
        wav = lambda code, bits, raw: b"RIFF" + struct.pack("<I", 0) + b"WAVEjunk" + struct.pack("<I", 3) + b"abc\0" + b"fmt " + struct.pack("<IHHIIHH", 16, code, 1, 44100, 0, 0, bits) + b"data" + struct.pack("<I", len(raw)) + raw
        for code, bits, raw in ((1, 16, struct.pack("<4h", 0, 16384, -16384, -32768)), (1, 32, struct.pack("<4i", 0, 1 << 30, -(1 << 30), -(1 << 31))), (3, 32, struct.pack("<4f", *want)), (1, 24, b"".join(struct.pack("<i", int(x * 8388608))[:3] for x in want))):
            self._write(wav(code, bits, raw))
            c, rate = measure.read_sound(self.path)
            self.assertEqual((rate, [round(x, 6) for x in c[0]]), (44100, want), (code, bits))

    def test_aiff(self):
        raw = b"".join(struct.pack(">i", int(x * 8388608))[1:] for x in (0.0, 0.25, -0.5))
        rate80 = struct.pack(">HQ", 16383 + 15, 48000 << 48)
        self._write(b"FORM" + struct.pack(">I", 0) + b"AIFF" + b"COMM" + struct.pack(">IhIh", 18, 1, 3, 24) + rate80 + b"SSND" + struct.pack(">III", 8 + len(raw), 0, 0) + raw + b"\0")
        c, rate = measure.read_sound(self.path)
        self.assertEqual((rate, list(c[0])), (48000, [0.0, 0.25, -0.5]))

    def test_unfinished_and_foreign_files(self):
        self._write(b"RIFF\0\0\0\0WAVE")
        self.assertRaises(ValueError, measure.read_sound, self.path)
        self._write(b"ID3 something else")
        self.assertRaises(ValueError, measure.read_sound, self.path)


class Numbers(unittest.TestCase):
    def test_level_and_band(self):
        s = tone(1000)
        self.assertAlmostEqual(measure.level(s), -9.03, 1)
        b = measure.bands(measure.spectrum(s, 0, R), R)
        self.assertAlmostEqual(max(x for x in b if x is not None), -9.03, 0)
        self.assertAlmostEqual(measure.BANDS[b.index(max(x for x in b if x is not None))], 1000, delta=20)

    def test_distance_sees_level_pitch_and_colour(self):
        p = lambda s: measure.piece(s, R, 0, R)
        a = p(tone(440))
        self.assertAlmostEqual(measure.distance(p(tone(440, level=0.25)), a)["level"], -6.02, 1)
        self.assertAlmostEqual(measure.distance(p(tone(440 * 2 ** (10 / 1200.0))), a)["cents"], 10, delta=1)
        self.assertAlmostEqual(measure.distance(p(tone(440 * 2 ** (100 / 1200.0))), a)["cents"], 100, delta=1)
        bright = tuple(array.array("f", [x + y for x, y in zip(tone(440)[0], tone(2500, level=0.3)[0])]) for _ in range(2))
        self.assertGreater(measure.distance(p(bright), a)["colour"], 1.5)
        rnd = random.Random(1)
        noise = [measure.piece((array.array("f", [rnd.uniform(-0.2, 0.2) for _ in range(R)]),) * 2, R, 0, R) for _ in range(2)]
        self.assertIsNone(measure.distance(*noise)["cents"])
        same = measure.distance(a, a)
        self.assertEqual((same["level"], same["colour"], same["cents"]), (0, 0, 0))

    def test_pitch(self):
        for f in (65.4, 220.0, 440.0, 987.8):
            for parts in ((1.0,), (0.2, 1.0, 0.7), (1.0, 0.0, 0.6, 0.0, 0.3)):
                a = array.array("f", [sum(g * math.sin(2 * math.pi * f * (n + 1) * i / R) for n, g in enumerate(parts)) * 0.2 for i in range(6000)])
                self.assertLess(abs(1200 * math.log2(measure.pitch((a, a), R, 500) / f)), 4, (f, parts))
        rnd = random.Random(2)
        noise = array.array("f", [rnd.uniform(-0.2, 0.2) for _ in range(6000)])
        self.assertIsNone(measure.pitch((noise, noise), R, 500))

    def test_delay_both_ways(self):
        x = phrases.effect_sound(16000)
        for d in (0, 1, 113, 5000, -700):
            z = array.array("f", [0.0] * abs(d))
            y = (z + x[0], z + x[1]) if d >= 0 else (x[0][-d:], x[1][-d:])
            lag, sure = measure.delay(y, x, 16000)
            self.assertEqual(lag, d)
            self.assertGreater(sure, 0.99)

    def test_delay_of_silence_is_unsure(self):
        z = array.array("f", bytes(4 * 16000))
        self.assertEqual(measure.delay((z, z), phrases.effect_sound(16000), 4000), (0, 0.0))

    def test_clicks(self):
        a = tone(200)
        b = array.array("f", a[0])
        for i in range(24000, 24040):
            b[i] = 0.0
        self.assertGreater(measure.clicks((b, b), R) - measure.clicks(a, R, 4800), 6)

    def test_broken(self):
        self.assertTrue(measure.broken((array.array("f", [0, float("nan")]),)))
        self.assertFalse(measure.broken(tone(100, 0.01)))


class Phrases(unittest.TestCase):
    def test_chords_have_the_asked_size(self):
        for features in (["synthesizer"], ["drum"]):
            n = phrases.notes({"features": features})
            for count, at, length in phrases.CHORDS:
                keys = [k for k, a, m, _ in n if a == at]
                self.assertEqual((len(keys), len(set(keys))), (count, count))
                self.assertTrue(all(0 <= k <= 127 for k in keys))
            self.assertLessEqual(max(sum(a <= t < a + m for _, a, m, _ in n) for t in range(phrases.BEATS)), 32)

    def test_effect_sound_is_the_same_at_every_rate(self):
        a, b = phrases.effect_sound(16000)[0], phrases.effect_sound(48000)[0]
        self.assertLess(max(abs(x - y) for x, y in zip(a, b[::3])), 1e-6)
        self.assertLess(measure.peak(phrases.effect_sound(16000)), -6)


if __name__ == "__main__":
    unittest.main()
