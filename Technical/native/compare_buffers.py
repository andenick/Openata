"""Compare the same event schedule on two builds, including every late buffer."""
import argparse
import csv
from contextlib import ExitStack
from itertools import groupby, zip_longest
from statistics import median
import sys


def quantile(values, q):
    return sorted(values)[int(q * len(values))]


def aligned(files):
    previous = None
    end = 0
    seen = set()
    for rows in zip_longest(*(csv.DictReader(f) for f in files)):
        if any(row is None for row in rows):
            raise ValueError("Unequal trace lengths")
        fields = ("tool", "rate", "start", "frames", "calls", "events", "switches")
        if len({tuple(row[k] for k in fields) for row in rows}) != 1:
            raise ValueError("Schedules differ at " + rows[0]["tool"] + " frame " + rows[0]["start"])
        key = rows[0]["tool"], int(rows[0]["rate"])
        if previous != key:
            if key in seen:
                raise ValueError("Repeated tool and sample rate")
            seen.add(key)
            end, previous = 0, key
        if end != int(rows[0]["start"]) or int(rows[0]["frames"]) <= 0:
            raise ValueError("Missing or invalid buffer")
        end += int(rows[0]["frames"])
        yield key, rows
    if not seen:
        raise ValueError("Empty trace")


def stats(series, rate):
    # Keep the individual run totals. A spike on the same buffer in every
    # repetition is more actionable than a single slow pass on a shared VM.
    cpu, wall, late, both = [], [], [], []
    for run in zip(*series):
        cpu.append([int(r["cpu_ns"]) for r in run])
        wall.append([int(r["wall_ns"]) for r in run])
        budgets = [int(r["frames"]) * 1_000_000_000 for r in run]
        missed = [t * rate > b for t, b in zip(wall[-1], budgets)]
        late.append(missed)
        both.append(sum(l and t * rate > b for l, t, b in zip(missed, cpu[-1], budgets)))
    return {
        "late": sum(map(sum, late)),
        "also_over_cpu": sum(both),
        "same_buffer_late_each_run": sum(map(all, zip(*late))),
        "p99_wall_us": round(quantile(sum(wall, []), 0.99) / 1000, 2),
        "p99_cpu_us": round(quantile(sum(cpu, []), 0.99) / 1000, 2),
        "median_cpu_us": round(median(sum(cpu, [])) / 1000, 2),
        "sum_frame_medians_ms": round(sum(map(median, zip(*cpu))) / 1e6, 3),
    }


def compare(before, after):
    if not before or len(before) != len(after):
        raise ValueError("Use the same number of runs per build")
    count = len(before)
    for (name, rate), group in groupby(aligned(before + after), lambda sample: sample[0]):
        data = [rows for _, rows in group]
        changed = sum(len({r["samples"] for r in rows}) > 1 for rows in data)
        row = dict(tool=name, rate=rate, runs=count, buffers_per_run=len(data), changed_buffers=changed)
        for label, start in (("before", 0), ("after", count)):
            measures = stats([r[start:start+count] for r in data], rate)
            row.update({label + "_" + k: v for k, v in measures.items()})
        yield row


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--before", nargs="+", required=True)
    ap.add_argument("--after", nargs="+", required=True)
    args = ap.parse_args()
    with ExitStack() as handles:
        def load(paths):
            return [handles.enter_context(open(p, newline="", encoding="utf-8")) for p in paths]
        try:
            rows = list(compare(load(args.before), load(args.after)))
        except (OSError, KeyError, ValueError) as exc:
            ap.error(str(exc))
    writer = csv.DictWriter(sys.stdout, rows[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    if any(r["changed_buffers"] for r in rows):
        sys.exit("Output fingerprints differ. Check changed_buffers before comparing performance.")


if __name__ == "__main__":
    main()
