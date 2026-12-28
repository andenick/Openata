#!/usr/bin/env python3
"""Wrap Openata FX Stack test signals as WAV files or compare stereo bounces.

Python 3.10+ with the standard library. See BOUNCE.md for the Live export steps.
"""
import argparse
from dataclasses import dataclass
import math
from pathlib import Path
import struct
import sys


RATE = 48_000
FRAMES = 48_000
FIXTURES = {
    'Sweep.wav': 'source.f32',
    'Blank canvas.wav': 'tone-1.f32',
    'Two clocks.wav': 'tone-2.f32',
}


def dbfs(amp):
    return '-inf' if amp == 0 else f'{20 * math.log10(amp):.2f}'


def float_wave(raw):
    """RIFF WAVE_FORMAT_IEEE_FLOAT. Keep the little-endian test bytes intact."""
    fmt = struct.pack('<HHIIHHH', 3, 2, RATE, RATE * 8, 8, 32, 0)
    body = (b'WAVEfmt ' + struct.pack('<I', len(fmt)) + fmt
            + b'fact' + struct.pack('<II', 4, FRAMES)
            + b'data' + struct.pack('<I', len(raw)) + raw)
    return b'RIFF' + struct.pack('<I', len(body)) + body


def make(folder, dest):
    """Use the preset indices from examples/stack_reference.rs and the native catalogue."""
    validated = {}
    for output, source in FIXTURES.items():
        data = (folder / source).read_bytes()
        if len(data) != FRAMES * 8:
            raise ValueError(f'{source} must contain {FRAMES} stereo float32 frames')
        levels = [0., 0.]
        for i, (value,) in enumerate(struct.iter_unpack('<f', data)):
            if not math.isfinite(value) or abs(value) > 0.4:
                raise ValueError(f'{source} has an invalid or hot sample at frame {i // 2}')
            levels[i % 2] = max(levels[i % 2], abs(value))
        if not all(levels):
            raise ValueError(f'{source} has a silent channel')
        validated[output] = (data, levels)
    sweep = validated['Sweep.wav'][0]
    if (sweep[:8] != struct.pack('<ff', 0., .24)
            or sweep[20_000*8:24_000*8] != struct.pack('<ff', .27, -.11) * 4000
            or any(sweep[30_000*8:]) or sweep != validated['Blank canvas.wav'][0]
            or not any(validated['Two clocks.wav'][0][30_000*8:])):
        raise ValueError('Unexpected fixture contents or preset order. Regenerate the native references.')
    dest.mkdir(parents=True, exist_ok=True)
    for name in validated:
        if (dest / name).exists():
            raise FileExistsError(f'Refusing to replace {dest / name}. Choose another folder.')
    print('Test sweeps include a DC step. Mute monitors and headphones.')
    for name, (raw, peaks) in validated.items():
        with (dest / name).open('xb') as out:
            out.write(float_wave(raw))
        print(f'{name}   {RATE} Hz   {FRAMES} stereo frames   peak {dbfs(max(peaks))} dBFS')


@dataclass(frozen=True)
class Format:
    rate: int
    frames: int
    bits: int
    floating: bool

    @property
    def block(self):
        return self.bits // 4   # bytes per stereo frame

    @property
    def description(self):
        return f'{self.rate} Hz, {self.frames} frames, ' + ('float32' if self.floating else f'PCM{self.bits}')


def read_exact(f, n):
    chunk = f.read(n)
    if len(chunk) != n:
        raise ValueError('Truncated WAV file')
    return chunk


def header(f):
    """Parse RIFF without interpreting metadata bytes as samples. Leave f at data."""
    size = f.seek(0, 2)
    f.seek(0)
    kind, declared, wave = struct.unpack('<4sI4s', read_exact(f, 12))
    if kind != b'RIFF' or wave != b'WAVE':
        raise ValueError('Expected little-endian RIFF/WAVE')
    if declared + 8 != size:
        raise ValueError('WAV length disagrees with its RIFF header')
    chunks = {}
    while f.tell() < size:
        tag, n = struct.unpack('<4sI', read_exact(f, 8))
        start = f.tell()
        end = start + n + (n & 1)
        if end > size:
            raise ValueError(f'Truncated WAV chunk {tag!r}')
        if tag in (b'fmt ', b'data', b'fact'):
            if tag in chunks:
                raise ValueError(f'Ambiguous duplicate WAV chunk {tag!r}')
            chunks[tag] = (start, n)
        f.seek(end)
    if not {b'fmt ', b'data'} <= chunks.keys():
        raise ValueError('Missing fmt or data chunk')
    start, n = chunks[b'fmt ']
    if n < 16:
        raise ValueError('Incomplete WAV format')
    f.seek(start)
    tag, channels, rate, byte_rate, block, bits = struct.unpack('<HHIIHH', read_exact(f, 16))
    if channels != 2 or rate == 0:
        raise ValueError('Expected stereo and a positive sample rate')
    if tag == 0xFFFE:
        if n < 40:
            raise ValueError('Truncated WAVE_FORMAT_EXTENSIBLE')
        extra, valid, mask, subtype = struct.unpack('<HHI16s', read_exact(f, 24))
        if (extra < 22 or 18 + extra > n or valid != bits or mask not in (0, 3)
                or subtype[4:] != bytes.fromhex('00001000800000aa00389b71')):
            raise ValueError('Unsupported extended WAV format, channel mask or sample width')
        tag = int.from_bytes(subtype[:4], 'little')
    if not (tag == 1 and bits in (16, 24, 32) or tag == 3 and bits == 32):
        raise ValueError('Use PCM16, PCM24, PCM32 or float32 WAV')
    offset, length = chunks[b'data']
    if block != bits // 4 or byte_rate != rate * block or length == 0 or length % block:
        raise ValueError('Invalid byte rate, empty audio or incomplete stereo frame')
    frames = length // block
    if b'fact' in chunks:
        pos, n = chunks[b'fact']
        f.seek(pos)
        if n < 4 or int.from_bytes(read_exact(f, 4), 'little') != frames:
            raise ValueError('WAV fact chunk does not match frame count')
    f.seek(offset)
    return Format(rate, frames, bits, tag == 3)


def samples(f, fmt, n):
    data = read_exact(f, n * fmt.block)
    if fmt.floating:
        return (v for v, in struct.iter_unpack('<f', data))
    scale = 1 << (fmt.bits - 1)
    if fmt.bits == 24:
        return (int.from_bytes(data[i:i+3], 'little', signed=True) / scale for i in range(0, len(data), 3))
    return (v / scale for v, in struct.iter_unpack('<h' if fmt.bits == 16 else '<i', data))


def compare(reference, bounce, atol=0., kit=False):
    if not math.isfinite(atol) or not 0 <= atol < 1:
        raise ValueError('Absolute tolerance must be finite and in [0, 1)')
    with reference.open('rb') as fa, bounce.open('rb') as fb:
        a, b = header(fa), header(fb)
        print(f'Reference   {reference}   {a.description}')
        print(f'Bounce      {bounce}   {b.description}')
        if a.rate != b.rate or a.frames != b.frames:
            raise ValueError('Sample rate or frame count mismatch. No trimming or resampling was performed.')
        if kit and (a.rate, a.frames) != (RATE, FRAMES):
            raise ValueError('Kit signals require exactly 48,000 frames at 48,000 Hz')
        peaks = [[0., 0.] for _ in range(3)]
        first = over = None
        energy = 0.
        for start in range(0, a.frames, 4096):
            n = min(4096, a.frames - start)
            block_energy = 0.
            for i, (x, y) in enumerate(zip(samples(fa, a, n), samples(fb, b, n), strict=True)):
                c = i % 2
                if not math.isfinite(x) or not math.isfinite(y):
                    which = 'reference' if not math.isfinite(x) else 'bounce'
                    raise ValueError(f'Non-finite sample in {which} at frame {start + i // 2} {"LR"[c]}')
                err = abs(x - y)
                peaks[0][c] = max(peaks[0][c], abs(x))
                peaks[1][c] = max(peaks[1][c], abs(y))
                peaks[2][c] = max(peaks[2][c], err)
                block_energy += err * err
                if err and first is None:
                    first = f'{start + i // 2} {"LR"[c]} ({x:.10g} vs {y:.10g})'
                if err > atol and over is None:
                    over = f'{start + i // 2} {"LR"[c]}'
            energy += block_energy
    rms = math.sqrt(energy / (2 * a.frames))
    for title, (l, r) in zip(['Reference', 'Bounce', 'Error'], peaks):
        print(f'{title:9s} peak   L {dbfs(l)}   R {dbfs(r)} dBFS')
    print(f'Peak absolute error {max(peaks[2]):.9g}   RMS error {dbfs(rms)} dBFS')
    print(f'First mismatch (zero-based frame)   {first or "none"}')
    if atol:
        print(f'First error above {atol:g}   {over or "none"}')
    if not any(peaks[0]):
        raise ValueError('Silent reference cannot verify playback')
    if any(x > 0 and y == 0 for x, y in zip(*peaks[:2])):
        raise ValueError('A channel has lost all audio')
    return over is None


def main(argv=None):
    cli = argparse.ArgumentParser(description=__doc__)
    actions = cli.add_subparsers(required=True, dest='action')
    build = actions.add_parser('make', help='wrap native test sweeps in 32-bit float WAV')
    build.add_argument('fixtures', type=Path)
    build.add_argument('destination', type=Path)
    match = actions.add_parser('compare', help='compare both channels sample for sample')
    match.add_argument('reference', type=Path)
    match.add_argument('bounce', type=Path)
    match.add_argument('--kit', action='store_true', help='require the test kit rate and duration')
    match.add_argument('--atol', default=0., type=float, help='maximum absolute sample error (default: exact)')
    args = cli.parse_args(argv)
    try:
        if args.action == 'make':
            make(args.fixtures, args.destination)
        elif not compare(args.reference, args.bounce, args.atol, args.kit):
            print('FAIL')
            return 1
        else:
            print('PASS')
    except (OSError, ValueError) as e:
        print('FAIL:', e, file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    sys.exit(main())
