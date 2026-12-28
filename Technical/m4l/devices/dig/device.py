from builder.host import timing
from builder import Choice, Device, Float, Group, Int, Toggle

DEVICE = Device(
    name="Dig", type="midi_effect", family="Midi", raw=True, writes=["soft", "firm"], clock="128n",
    summary="Turns pad pressure into playing: press a held pad for repeats in time, swells, held notes, or movement of any controller. Fitted to your hand, for pads that send pressure per pad, per channel or as MPE.",
    params=[
        Choice("mode", "Mode", "What a press does. Roll: repeats in time. Swell: notes start soft and grow. Shape: only fits the pressure to your hand. Spread: moves the controller of Send. Latch: a hard press holds the note until you strike that pad again.", ("Roll", "Swell", "Shape", "Spread", "Latch"), 0),
        Choice("rate", "Rate", "Roll: time between repeats. T is triplet. They fall on Live's beat, or start with your strike while Live is stopped.", ("1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32", "1/32T"), 3),
        Float("hard", "Hard Press", "How far to press, on the way from Softest to Hardest, for Roll to double its speed and for Latch to hold the note.", 20, 100, 80, "%", short="Hard"),
        Int("floor", "Soft Velocity", "Roll: velocity of the lightest repeat. Swell: no note starts louder than this.", 1, 127, 25, short="Soft Vel"),
        Float("gate", "Gate", "Roll: length of a repeat compared with the time to the next one.", 5, 100, 55, "%"),
        Int("soft", "Softest", "Pressure from your pad that still counts as none. Raise it if a resting finger already sets things off. Learn finds it for you.", 0, 120, 16),
        Int("firm", "Hardest", "Pressure from your pad that counts as full. Lower it if you have to press too hard. Learn finds it for you.", 8, 127, 110),
        Choice("send", "Send", "Swell and Spread: what the pressure becomes. Poly Touch and MPE belong to one note, the others to the whole track.", ("Poly Touch", "Ch Touch", "MPE", "Mod Wheel", "CC Number"), 3),
        Float("curve", "Curve", "Above 0 a light press already does a lot. Below 0 most of it comes at the end of the press.", -100, 100, 0, "%"),
        Float("smooth", "Smooth", "How long the result takes to follow your finger. More is calmer and slower.", 0, 1000, 15, "ms", curve=3),
        Float("swing", "Swing", "Roll: where every second repeat falls. 50 is straight, 67 is triplet swing.", 50, 75, 50, "%"),
        Int("cc", "CC Number", "The controller used when Send is CC Number. At 7 and 11, which are loudness, Soft Velocity is the quietest value.", 0, 119, 11, short="CC"),
        Choice("follow", "Follow", "Swell and Spread: whose pressure is sent. Each Note keeps notes apart, on MPE channels if needed. Hardest takes the strongest press, Top Note the highest key.", ("Each Note", "Hardest", "Top Note"), 1),
        Toggle("learn", "Learn", "On: press one pad gently, then one as hard as you like. Softest and Hardest follow with every press until you turn Learn off.", 0),
        Toggle("double", "Double", "Roll: a press past Hard Press doubles the speed of the repeats.", 1),
        Toggle("let_go", "Let Go", "Every change of this switch ends all notes that Latch holds.", 0),
        Toggle("keep", "Keep Press", "Roll, Swell and Spread: also pass the pressure on in the form in which your pads send it.", 0, short="Keep"),
    ],
    groups=[Group("Play", ["hard", "floor", "mode", "let_go"]), Group("Roll", ["gate", "swing", "rate", "double"]), Group("Hand", ["soft", "firm", "curve", "smooth", "learn"]), Group("Send", ["cc", "send", "follow", "keep"])],
    macros=["mode", "rate", "hard", "floor", "gate", "soft", "firm", "send"],
    banks=[("Hand", ["learn", "soft", "firm", "curve", "smooth", "hard", "floor"]), ("Roll", ["rate", "gate", "swing", "double", "hard", "floor"]), ("Send", ["send", "cc", "follow", "keep", "let_go", "curve", "smooth"])],
    script="logic.js", hero="hero.js", hero_size=176,
)

timing(DEVICE)
