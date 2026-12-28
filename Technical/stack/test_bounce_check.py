"""Run with python3 -B Technical/stack/test_bounce_check.py. No DAW or dependencies."""
from contextlib import redirect_stdout, redirect_stderr
import io
from pathlib import Path
import struct
import tempfile
import unittest
import wave

if __package__:
    from . import bounce_check as bc
else:
    import bounce_check as bc


def chunk(name, body):
    return name + struct.pack('<I', len(body)) + body + b'\0' * (len(body) % 2)


def wav(values, bits=32, floating=True, rate=48000, extended=False, channels=2, extra=b''):
    """Independent fixture writer, including odd-sized metadata and extensible PCM."""
    tag = 3 if floating else 1
    align = channels * bits // 8
    fmt = struct.pack('<HHIIHH', 65534 if extended else tag, channels, rate, rate*align, align, bits)
    if extended:
        fmt += struct.pack('<HHII', 22, bits, 3, tag) + bytes.fromhex('00001000800000aa00389b71')
    if floating:
        data = struct.pack('<' + 'f'*len(values), *values)
    else:
        data = b''.join(round(x*(1 << (bits-1))).to_bytes(bits//8, 'little', signed=True) for x in values)
    body = b'WAVE' + chunk(b'JUNK', b'abc') + chunk(b'fmt ', fmt) + chunk(b'data', data) + extra
    return b'RIFF' + struct.pack('<I', len(body)) + body


class Bounces(unittest.TestCase):
    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = Path(work.name)
        self.a = self.root / 'original.wav'
        self.b = self.root / 'my render.wav'
        self.values = [0.5, -0.25, -1.0, 0.125, 0., 0.]
        self.a.write_bytes(wav(self.values))

    def run_check(self, expected, *args):
        stream = io.StringIO()
        with redirect_stdout(stream), redirect_stderr(stream):
            code = bc.main(list(map(str, args)))
        self.assertEqual(code, expected, stream.getvalue())
        return stream.getvalue()

    def test_pcm_and_float_readers_preserve_channel_sign_and_scale(self):
        for width, kind in [(16, False), (24, False), (32, False), (32, True)]:
            for extended in [True, False]:
                with self.subTest(bits=width, floating=kind, extended=extended):
                    self.b.write_bytes(wav(self.values, width, kind, extended=extended))
                    report = self.run_check(0, 'compare', self.a, self.b)
                    self.assertIn('RMS error -inf dBFS', report)
                    self.assertIn('peak   L 0.00   R -12.04 dBFS', report)
                    self.assertIn('none', report)

    def test_ordinary_python_wave_and_right_channel_error(self):
        with wave.open(str(self.b), 'wb') as f:
            f.setparams((2, 2, 48000, 0, 'NONE', 'not compressed'))
            f.writeframes(struct.pack('<6h', 16384, -8192, -32768, -4096, 0, 0))
        report = self.run_check(1, 'compare', self.a, self.b)
        self.assertIn('1 R (0.125 vs -0.125)', report)
        self.assertIn('RMS error -19.82 dBFS', report)
        self.assertIn('Peak absolute error 0.25', report)
        self.assertIn('PASS', self.run_check(0, 'compare', self.a, self.b, '--atol', '0.25'))
        for bad in ['nan', 'inf', '-0.1', '1']:
            self.run_check(2, 'compare', self.a, self.b, '--atol', bad)

    def test_final_frame_across_two_streaming_blocks_and_exact_low_bit(self):
        values = [0.25, -0.5] * 8193
        self.a.write_bytes(wav(values, 32, False))
        values[-1] += 2**-31
        self.b.write_bytes(wav(values, 32, False))
        self.assertIn('8192 R', self.run_check(1, 'compare', self.a, self.b))

    def test_strict_lengths_rates_format_and_silent_data_loss(self):
        for bad in [
            wav(self.values, rate=44100), wav(self.values[:-2]), wav(self.values+[0, 0]),
            wav(self.values, channels=1), wav([]), wav(self.values[:-1]),
            wav(self.values, 8, False), wav(self.values, 16, True),
            wav(self.values)[:-2], wav(self.values)+b'ab', b'not a WAV',
            wav(self.values, extra=chunk(b'data', b'')),
            wav(self.values, extra=chunk(b'fact', struct.pack('<I', 2))),
            wav([.1, 0.]*3), wav([0.]*6),
        ]:
            self.b.write_bytes(bad)
            self.run_check(2, 'compare', self.a, self.b, '--atol', '0.9')
        self.run_check(2, 'compare', self.a, self.a, '--kit')
        self.run_check(2, 'compare', self.b, self.b)

    def test_non_finite_samples_are_rejected_in_either_file(self):
        for invalid in [float('nan'), float('inf'), float('-inf')]:
            self.b.write_bytes(wav(self.values[:-1]+[invalid]))
            for x, y in [(self.a,self.b), (self.b,self.a)]:
                self.assertIn('frame 2 R', self.run_check(2, 'compare', x, y))

    def test_wrap_preserves_fixture_bytes_and_never_replaces_files(self):
        raw = bytearray(b'\0' * (bc.FRAMES * 8))
        raw[:8] = struct.pack('<ff', 0., .24)
        raw[20000*8:24000*8] = struct.pack('<ff', .27, -.11) * 4000
        for name in ('source.f32', 'tone-1.f32'):
            (self.root / name).write_bytes(raw)
        raw[-8:] = struct.pack('<ff', .02, -.03)
        (self.root / 'tone-2.f32').write_bytes(raw)
        out = self.root / 'out'
        self.run_check(0, 'make', self.root, out)
        for name, fixture in bc.FIXTURES.items():
            with (out / name).open('rb') as f:
                self.assertEqual(bc.header(f), bc.Format(48000, 48000, 32, True))
                self.assertEqual(f.read(), (self.root / fixture).read_bytes())
        self.run_check(0, 'compare', out / 'Sweep.wav', out / 'Blank canvas.wav', '--kit')
        self.run_check(1, 'compare', out / 'Sweep.wav', out / 'Two clocks.wav', '--kit')
        (out / 'Blank canvas.wav').write_bytes(b'keep this file')
        self.run_check(2, 'make', self.root, out)
        self.assertEqual((out / 'Blank canvas.wav').read_bytes(), b'keep this file')
        for damaged in [raw[:-8], raw[:-4]+struct.pack('<f', 0.9), raw[:-4]+struct.pack('<f', float('nan'))]:
            (self.root / 'tone-2.f32').write_bytes(damaged)
            self.run_check(2, 'make', self.root, self.root / 'bad')
            self.assertFalse((self.root / 'bad').exists())


if __name__ == '__main__':
    unittest.main()
