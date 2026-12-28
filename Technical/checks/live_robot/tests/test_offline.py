"""Exercise the real CLAP block splitter without an installed plugin."""
import ctypes as C
import os
import unittest
from unittest.mock import Mock

import helpers
import offline
import run


class AudioSettings(unittest.TestCase):
    def plugin(self):
        p = offline.Plugin.__new__(offline.Plugin)
        p.at = 1
        p.table = Mock()
        p.table.activate.return_value = p.table.start.return_value = True
        p._count = lambda inputs: [] if inputs else [2]
        p.latency = lambda: 3
        return p

    def test_buffers_events_and_latency(self):
        p = self.plugin()
        blocks, offsets = [], []

        def process(_, pointer):
            block = offline.Process.from_address(pointer)
            blocks.append(block.frames)
            events = offline.EventsIn.from_address(block.events_in)
            for i in range(events.size(None)):
                head = offline.Header.from_address(events.get(None, i))
                self.assertLess(head.time, block.frames)
                offsets.append((head.type, block.steady, head.time))
            return 1

        p.table.process.side_effect = process
        self.assertEqual(p.latency_at(8000, buffer=17), 3)
        p.table.activate.assert_called_once_with(1, 8000., 1, 17)
        left, right, latency = p.play(.011, [(17 / 8000, 3 / 8000, 60, 100)], rate=8000, silence=5, buffer=17)
        p.table.activate.assert_called_with(1, 8000., 1, 17)
        self.assertEqual((len(left), len(right), latency), (88, 88, 3))
        self.assertEqual(blocks, [5, 17, 17, 17, 17, 17, 6])
        self.assertEqual(offsets, [(0, 22, 0), (1, 22, 3)])
        self.assertEqual(p.table.deactivate.call_count, 2)

    def test_default_and_failed_activation(self):
        p = self.plugin()
        p.play(.01)
        p.table.activate.assert_called_once_with(1, 48000., 1, 256)
        p.table.activate.return_value = False
        with self.assertRaises(RuntimeError):
            p.latency_at(48000, buffer=64)
        self.assertEqual(p.table.deactivate.call_count, 1)
        with self.assertRaises(ValueError):
            p.play(.01, buffer=0)

    def test_prepare_cache_and_follow_up_comparison(self):
        with helpers.StandIn() as w:
            s = w.session()
            run.main(["prepare", "toy_keys", "--work", w.work, "--rate", "16000", "--buffer", "127"], s)
            other = w.session()
            plugin = other.plugins()[0]
            self.assertEqual(other.reference_buffer, 127)
            self.assertEqual(other.prepared_rate, 16000)
            ref = other.reference(plugin, 16000)
            self.assertEqual((ref["rate"], ref["buffer"]), (16000, 127))
            other.extra["buffer"] = 64
            second = other.reference(plugin, 16000)
            self.assertEqual(second["buffer"], 64)
            files = os.listdir(os.path.join(w.work, "reference"))
            self.assertEqual(sum(name.endswith(".wav") for name in files), 2)
