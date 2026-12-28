from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Gridwork", type="midi_effect", family="Midi", raw=True, clock="64n", stores="Pattern", writes=["lane", "step", "vel", "chance", "ratchet", "length", "note"],
    summary="A step sequencer you play in: 64 steps on eight drum lanes or one melody in key, and every step remembers how you pressed the pad. Write by playing, by turning Step, or on Push's own pads.",
    params=[
        Toggle("write", "Write", "On: notes you play land on the nearest step, with their loudness, length and pressure. While Live is stopped they fill Step and move it on. The first note replaces the starter pattern.", 0),
        Toggle("grid", "Grid Pads", "On: Push's 64 pads show and switch the steps while this track is selected, and hold a pad to turn its settings. The pads then play no notes and send no pressure. Off gives them back.", 0, short="Grid"),
        Choice("kind", "Kind", "Drum Lanes: eight lanes with one note each. Melody: one lane with a note for every step. Both patterns are kept.", ("Drum Lanes", "Melody"), 0),
        Int("lane", "Lane", "Drums: the lane that you edit, 1 is the lowest. Melody has a single lane.", 1, 8, 1),
        Int("step", "Step", "The step that Velocity, Chance, Ratchet, Note Length and Note show and change. 0 means all steps of the lane.", 0, 64, 1),
        Int("vel", "Velocity", "Loudness of the chosen step. 0 empties it, and turning up from 0 fills it.", 0, 127, 112),
        Int("chance", "Chance", "How often the chosen step plays. Seed decides in which rounds.", 0, 100, 100, "%"),
        Int("ratchet", "Ratchet", "Strikes in the time of the chosen step.", 1, 8, 1),
        Float("length", "Note Length Steps", "How long the chosen step sounds, counted in steps. With Ratchet no strike runs into the next.", 0.25, 16, 1, curve=2, short="Length"),
        Int("note", "Note", "Drums: the note of the chosen lane. Melody: the note of the chosen step.", 0, 127, 36, "note"),
        Int("steps", "Loop Length", "Steps before the pattern starts again. Steps beyond it are kept.", 1, 64, 16, "steps", short="Loop"),
        Choice("rate", "Rate", "Length of one step. T is triplet.", ("1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"), 3),
        Float("swing", "Swing", "Where every second step falls. 50 is straight, 67 is triplet swing.", 50, 75, 50, "%"),
        Float("press", "Pressure", "How strongly the recorded pressure is played back. 0 sends none, 100 sends it as you played it.", 0, 200, 100, "%"),
        Choice("send", "Send As", "What the recorded pressure becomes. As Played uses the form your pads sent last.", ("As Played", "Poly Touch", "Ch Touch", "MPE", "Mod Wheel"), 0),
        Toggle("inkey", "In Key", "Melody: moves every note to the nearest one of the scale chosen in Live. The notes you wrote are kept.", 1),
        Int("seed", "Seed", "Another number, other rounds in which Chance lets steps play. The same number always gives the same.", 0, 127, 1),
        Choice("view", "Pad View", "Grid Pads: One Lane shows its 64 steps from the top left. All Lanes shows eight steps of every lane, or in Melody eight notes of the scale.", ("One Lane", "All Lanes"), 0, short="View"),
        Int("page", "Pad Page", "Grid Pads with All Lanes: which eight steps the pads show.", 1, 8, 1, short="Page"),
        Toggle("clear", "Clear Lane", "On empties the chosen lane. Off brings it back, as long as nothing new was written there.", 0, short="Clear"),
    ],
    groups=[Group("Write", ["lane", "step", "write", "kind"]), Group("Step", ["vel", "chance", "ratchet", "length", "note", "clear"]), Group("Loop", ["steps", "swing", "seed", "rate", "inkey"]), Group("Press", ["press", "send"]), Group("Pads", ["page", "grid", "view"])],
    macros=["write", "lane", "step", "vel", "chance", "ratchet", "length", "kind"],
    banks=[("Loop", ["steps", "rate", "swing", "press", "note", "inkey", "send", "seed"]), ("Pads", ["grid", "view", "page", "clear", "lane", "step", "vel", "kind"])],
    script="logic.js", hero="hero.js", hero_size=280,
)

timing(DEVICE)
