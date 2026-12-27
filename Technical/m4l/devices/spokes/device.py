from builder import Choice, Device, Float, Int, Page

LANES = [("a", "A", 16, 4, 0, 36, 110), ("b", "B", 16, 2, 4, 38, 105), ("c", "C", 16, 7, 0, 42, 80), ("d", "D", 12, 5, 2, 46, 70)]


def lane(k, name, steps, hits, turn, pitch, vel):
    return [
        Int(f"steps_{k}", f"{name} Steps", f"Length of lane {name}'s wheel. Lanes of different length drift against each other.", 1, 32, steps, "steps", short="Steps"),
        Int(f"hits_{k}", f"{name} Hits", f"Notes on lane {name}'s wheel, spread as evenly as the steps allow. 0 turns the lane off.", 0, 32, hits, "notes", short="Hits"),
        Int(f"turn_{k}", f"{name} Turn", f"Moves lane {name}'s pattern later by this many steps.", 0, 31, turn, "steps", short="Turn"),
        Int(f"pitch_{k}", f"{name} Pitch", f"The note lane {name} plays. C1 is the first pad of a Drum Rack.", 0, 127, pitch, "note", short="Pitch"),
        Int(f"vel_{k}", f"{name} Velocity", f"Velocity of lane {name} before Accent and Vary.", 1, 127, vel, short="Velocity"),
    ]


SHARED = [
    Choice("step", "Step Length", "Length of one step. Grid follows the clip's grid. T is triplet.", ("Grid", "1/32", "1/16T", "1/16", "1/8T", "1/8", "1/4"), 3, short="Step"),
    Float("gate", "Gate", "Note length compared with one step.", 5, 200, 50, "%"),
    Float("accent", "Accent", "Makes the first hit of every turn of a wheel stand out from the others.", 0, 100, 30, "%"),
    Float("vary", "Vary", "Random differences in velocity. The same Seed always gives the same differences.", 0, 100, 15, "%"),
    Int("seed", "Seed", "Picks another set of random differences. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1, short="Seed"),
]

DEVICE = Device(
    name="Spokes", type="midi_generator", family="Midi",
    summary="Writes up to four wheels of evenly spread hits, each with its own length, into the selected time.",
    params=[p for x in LANES for p in lane(*x)] + SHARED,
    groups=[Page(name, [f"{p}_{k}" for p in ("steps", "hits", "turn", "pitch", "vel")]) for k, name, *_ in LANES] + [Page("All", [p.id for p in SHARED])],
    macros=["hits_a", "hits_b", "hits_c", "hits_d", "turn_a", "turn_b", "turn_c", "turn_d"],
    script="logic.js", hero="hero.js",
)
