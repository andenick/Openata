import unittest
from io import StringIO
from compare_buffers import compare


def trace(wall, cpu, sample="aa", start=0):
    return StringIO("tool,rate,start,frames,calls,events,switches,wall_ns,cpu_ns,samples\n"
                    f"echo,48000,{start},48,2,1,0,{wall},{cpu},{sample}\n")


class Comparison(unittest.TestCase):
    def test_cpu_and_wall_deadlines_and_recurrence(self):
        before = [trace(2_000_000, 500_000), trace(1_500_000, 1_100_000)]
        after = [trace(1_000_000, 600_000), trace(1_200_000, 300_000)]
        row, = compare(before, after)
        self.assertEqual(row["before_late"], 2)
        self.assertEqual(row["before_also_over_cpu"], 1)
        self.assertEqual(row["before_same_buffer_late_each_run"], 1)
        self.assertEqual(row["after_same_buffer_late_each_run"], 0)
        self.assertEqual(row["after_late"], 1)
        self.assertEqual(row["after_sum_frame_medians_ms"], 0.45)
        self.assertEqual(row["changed_buffers"], 0)

    def test_audio_change_and_misalignment(self):
        row, = compare([trace(1, 1)], [trace(1, 1, "bb")])
        self.assertEqual(row["changed_buffers"], 1)
        with self.assertRaises(ValueError):
            list(compare([trace(1, 1)], [trace(1, 1, start=2)]))
        with self.assertRaises(ValueError):
            list(compare([trace(1, 1)], [StringIO("")]))
        with self.assertRaises(ValueError):
            list(compare([trace(1, 1)], []))
