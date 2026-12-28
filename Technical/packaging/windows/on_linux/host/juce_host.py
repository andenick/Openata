"""Loads every plugin in a host that Microsoft's compiler built (pedalboard, which is JUCE), plays it and saves its state.
usage: juce_host.py CommonTone.vst3 [name ...]"""
import sys, time
import numpy as np, pedalboard
from pedalboard import load_plugin, VST3Plugin
path, only = sys.argv[1], sys.argv[2:]
SR = 48000
import os
if os.path.isdir(path): path = os.path.join(path, "Contents", "x86_64-win", "CommonTone.vst3")  # JUCE on Windows wants the file inside
names = VST3Plugin.get_plugin_names_for_file(path)
print(len(names), "plugins in the file", flush=True)
t = np.arange(SR * 2) / SR
tone = (0.3 * np.exp(-6 * (t % 0.5)) * ((110 * t) % 1 * 2 - 1)).astype(np.float32)
tone = np.stack([tone, tone])
bad = 0
for n in names:
    if only and n not in only: continue
    try:
        t0 = time.time()
        p = load_plugin(path, plugin_name=n)
        if p.is_instrument:
            notes = [([0x90 | c, k, 90], 0.1 + 0.1 * c) for c, k in ((1, 48), (2, 60), (3, 64))]
            notes += [([0xE0 | 1, 0, 0x50], 0.6), ([0xD0 | 2, 90], 0.7)] + [([0x80 | c, k, 0], 1.4) for c, k in ((1, 48), (2, 60), (3, 64))]
            y = p(notes, duration=2, sample_rate=SR, num_channels=2)
        else:
            y = p(tone, SR)
        s = p.raw_state
        q = load_plugin(path, plugin_name=n)
        q.raw_state = s
        # a knob is kept with seven digits, so its last digit may change
        same = len(q.parameters) == len(p.parameters) and all(abs(a.raw_value - b.raw_value) < 1e-6 for a, b in zip(p.parameters.values(), q.parameters.values()))
        ok = np.isfinite(y).all() and same and len(s) > 0
        bad += not ok
        print(f"{'ok  ' if ok else 'FAIL'} {n:12} {'instrument' if p.is_instrument else 'effect    '} {20*np.log10(max(1e-9, float(np.sqrt((y**2).mean())))):7.1f} dBFS, {len(p.parameters)} parameters, state {len(s)} bytes {'restored' if same else 'NOT RESTORED'}, {time.time()-t0:.1f} s", flush=True)
        del p, q
    except Exception as e:
        bad += 1
        print("FAIL", n, repr(e)[:300], flush=True)
print("bad:", bad)
sys.exit(bool(bad))
