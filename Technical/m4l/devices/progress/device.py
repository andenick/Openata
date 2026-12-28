from builder.host import meter
from builder import Choice, Device, Float, Int, Page, Toggle

KEYS = ("Live", "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B")

DEVICE = Device(
    name="Progress", type="midi_generator", family="Midi",
    summary="Writes a chord phrase that goes somewhere, from tonic through predominant and dominant to the cadence you choose, and names each chord in roman numerals. Stacks lays out chords you pick; this one picks them and leads the voices.",
    params=[
        Int("chords", "Chords", "Number of chords in one phrase. From 6 up the phrase asks with a half cadence, then answers.", 2, 8, 4),
        Choice("cadence", "Cadence", "How the phrase ends. Open V and Open IV stop away from home, so a loop pulls back to its start. Full V-I and Plagal IV-I come to rest. False V-vi turns aside at the last moment.", ("Open V", "Open IV", "Full V-I", "Plagal IV-I", "False V-vi"), 0),
        Float("tension", "Tension", "0 uses only the three main chords, 50 every chord of the key, and above 50 more and more chords become dominants of the next one, such as V/V.", 0, 100, 40, "%"),
        Int("seed", "Seed", "Picks another phrase under the same rules. The same Seed always gives the same chords. 0 follows the seed Live supplies, from Live 12.1.5.", 0, 127, 1),
        Choice("size", "Chord Size", "How many notes each chord stacks. Larger chords sound softer and more jazz-like.", ("Triads", "Sevenths", "Ninths"), 0, short="Size"),
        Choice("voicing", "Voicing", "Close and Open move every voice as little as possible to the next chord, Open with wider gaps. Parallel keeps one hand shape and slides it.", ("Close", "Open", "Parallel"), 0),
        Int("centre", "Centre Note", "The upper voices stay around this note.", 48, 84, 62, "note", short="Centre"),
        Toggle("bass", "Bass", "Adds the root of each chord as a held bass note, one or two octaves lower.", 1),
        Choice("pace", "Chord Length", "Length of one chord. Fit spreads one phrase over the selected time. The others repeat the phrase, and the last one always reaches its cadence.", ("Fit", "1/2", "1 bar", "2 bars"), 0, short="Pace"),
        Choice("rhythm", "Rhythm", "How each chord is played. Dotted plays on 1 and the and of 2. Push arrives an eighth note early. Broken plays one note at a time.", ("Held", "Pulse", "Offbeat", "Dotted", "Push", "Broken"), 0),
        Float("gate", "Gate", "Note length compared with the space until the next note.", 10, 100, 95, "%"),
        Int("level", "Velocity", "Velocity of the top voice. Inner voices are a little softer.", 1, 127, 92),
        Choice("key", "Key", "The home note. Live follows the root of the clip's scale.", KEYS, 0),
        Choice("mode", "Mode", "Live follows the clip's scale, including modes such as Dorian. Major and Minor ignore it.", ("Live", "Major", "Minor"), 0),
        Float("borrow", "Borrowing", "Share of chords taken from the other mode on the same root, such as iv or bVI in a major key. 0 borrows nothing.", 0, 100, 0, "%", short="Borrow"),
        Toggle("leading", "Leading Note", "On gives minor keys and modes a major V, which pulls home but leaves the scale by one note. Off keeps v and VII, which sound softer.", 1, short="Leading"),
    ],
    groups=[Page("Path", ["tension", "cadence", "chords", "seed"]), Page("Sound", ["size", "voicing", "centre", "bass"]),
            Page("Time", ["rhythm", "pace", "gate", "level"]), Page("Key", ["borrow", "key", "mode", "leading"])],
    macros=["tension", "borrow", "cadence", "chords", "size", "voicing", "rhythm", "seed"],
    script="logic.js", hero="hero.js",
)

meter(DEVICE)
