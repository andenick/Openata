from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Roots", type="midi_effect", family="Midi",
    summary="Finds the root of whatever chord you play and adds it as a bass, holds chords after you let go, and lays a drone in the key below. Live's Chord adds fixed intervals and cannot hold a chord or tell its root.",
    params=[
        Choice("latch", "Latch", "Off: notes last as long as the keys. Hold: a chord stays until you play the next one. Add: each key switches its note on or off. Turn to Off to stop everything held.", ("Off", "Hold", "Add"), 0),
        Choice("bass", "Bass", "The added bass. Root follows the root of the chord, in any inversion. Low Note doubles the lowest note. Root + 5th adds the chord's fifth too.", ("Off", "Root", "Low Note", "Root + 5th"), 1),
        Int("bass_low", "Bass Low", "The lowest note the bass may play. It stays within the octave above.", 12, 60, 28, "note"),
        Float("bass_level", "Bass Level", "Loudness of the bass compared with the chord you play.", 10, 150, 100, "%", short="Bass Vol"),
        Toggle("again", "Restrike", "On: every new chord strikes the bass. Off: the bass rings on as long as its note stays the same.", 1),
        Choice("drone", "Drone", "A note of the key that stays while the chords change: the key note, its fifth, or both.", ("Off", "Key", "Fifth", "Both"), 0),
        Choice("drone_key", "Drone Key", "The key of the drone. Live follows the scale of the Set, which Push also shows.", ("Live", "C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"), 0, short="Key"),
        Int("drone_low", "Drone Low", "The lowest note the drone may play. It stays within the octave above.", 12, 84, 36, "note", short="DroneLow"),
        Float("drone_level", "Drone Level", "Loudness of the drone. It does not depend on how hard you play.", 1, 100, 55, "%", short="DroneVol"),
        Float("linger", "Linger", "How long the drone goes on after the last chord ends, so that short gaps do not interrupt it.", 0, 8000, 1000, "ms", curve=2),
        Choice("part", "Play", "All plays everything. Chord, Bass or Drone plays only that part: put copies with the same settings in the chains of a Rack to give each its own instrument.", ("All", "Chord", "Bass", "Drone"), 0),
        Toggle("stop", "Stop With Live", "On: chords held by Latch end when Live stops. Off: they go on until you change the chord or turn Latch off.", 1, short="Live Stop"),
        Float("wait", "Wait", "Time to collect the notes of a chord before its root is decided. The bass comes this much later; the chord itself is never delayed.", 0, 60, 20, "ms", small=True),
    ],
    groups=[Group("Hold", ["latch", "stop", "part"]), Group("Bass", ["bass_low", "bass_level", "bass", "again", "wait"]), Group("Drone", ["drone_low", "drone_level", "linger", "drone", "drone_key"])],
    macros=["latch", "bass", "bass_low", "bass_level", "drone", "drone_key", "drone_level", "part"],
    script="logic.js", hero="hero.js", clock="16n",
)
