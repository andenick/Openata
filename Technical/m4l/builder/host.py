"""Append timing controls without changing existing automation ids or Push banks."""
from .device import Choice, Float, Group, Page, Toggle


def timing(d):
    d.banks = d.all_banks()[1:]
    d.params.extend([
        Toggle("follow_live", "Follow Live", "Use the Set tempo and meter for synced values. Off uses Local Tempo and four beats per bar. Free rates stay free.", 1, short="Live"),
        Float("manual_bpm", "Local Tempo", "Tempo in BPM for this device when Follow Live is off. Live still starts and stops MIDI playback.", 20, 999, 120, "BPM", short="BPM"),
    ])
    d.groups.append(Group("Timing", ["manual_bpm", "follow_live"]))
    d.banks.append(("Timing", ["follow_live", "manual_bpm"]))
    d.__post_init__()


def meter(d):
    d.banks = d.all_banks()[1:]
    d.params.append(Choice("meter", "Meter", "Live uses the clip signature when supplied, otherwise the Set. Pick a meter to override it in this device.", ("Live", "4/4", "3/4", "5/4", "6/8", "7/8", "9/8", "12/8")))
    if len(d.groups[-1].params) < 5:
        d.groups[-1].params = [*d.groups[-1].params, "meter"]
    else:
        d.groups.append(Page("Meter", ["meter"]))
    d.banks.append(("Timing", ["meter"]))
    d.__post_init__()
