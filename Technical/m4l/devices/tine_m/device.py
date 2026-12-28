"""Electric Piano Lite. The first instrument on Play (builder/voices.js): voice.genexpr hears pressure, slide and bend of its own finger as push, reach and
lift, and bus.genexpr is the amplifier that all keys share.
"""
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Play, preset_menu

GROUPS = [("electronic", "Electronic", "house, techno, broken beats"), ("hiphop", "Hip-Hop", "chords and basses for beats"), ("ambient", "Ambient", "ambient and film"), ("songs", "Songs", "singer and band ballads, soul, pop"), ("bands", "Bands", "funk, rock, reggae, jazz")]
PLAY = Play(raw={"push": "press", "reach": "slide"}, pitch="lift", chord=True)

DEVICE = Device(
    name="Electric Piano Lite", type="instrument", family="Synth",
    summary="An electric piano from hammer to speaker, struck tine or struck reed, with a pickup you can move. Press a held pad to push that note into a growl.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), *g) for g in GROUPS),
        Choice("type", "Type", "Tine is a struck steel rod before a magnet: a bell on top, and it barks when hit hard. Reed is a steel tongue beside a charged plate: rounder, shorter, and it growls sooner. Counts from the next note.", ("Tine", "Reed")),
        Float("distance", "Pickup Distance", "Gap between pickup and tine. Close growls early, far is pure and mellow. The level stays about the same.", 0.3, 6, 1.4, "mm", curve=2, short="Distance"),
        Float("offset", "Pickup Offset", "Height of the pickup over the resting tine. At 0 the note sounds an octave up and hollow. Away from 0 it gets rounder.", -3, 3, 0.5, "mm", short="Offset"),
        Float("hardness", "Hardness", "Hammer tip, from soft felt to worn hard rubber. Harder brings out the bell and a clearer attack. Playing harder adds to it.", 0, 100, 45, "%"),
        Float("bell", "Bell", "Level of the chime at the start of each note. At 0 the attack is soft and plain. Reeds have little of it.", 0, 200, 80, "%"),
        Float("decay", "Decay", "How long a held C2 (key 48) rings, to 60 dB down. Higher keys ring shorter, lower ones longer, reeds about half as long.", 300, 40000, 18000, "ms", curve=3),
        Float("fall", "Release", "How long the felt damper takes to stop a note after the key is let go, to 60 dB down.", 30, 8000, 190, "ms", curve=3),
        Float("action", "Key Noise", "Thump of the hammer, and a softer one of the damper when you let go.", 0, 100, 25, "%"),
        Float("touch", "Velocity", "How much playing harder changes level and tone. At 0 every note is alike and hard.", 0, 100, 85, "%"),
        Float("wear", "Wear", "How unevenly the keys are set up. Each key keeps its own small faults in pickup, bell, ring time and level. The pitch stays exact. Counts from the next note.", 0, 100, 35, "%"),
        Int("tune", "Tune", "Transposes the keyboard. -12 is an octave lower. Counts at once, also for notes that ring.", -24, 24, 0, "st"),
        Float("drive", "Drive", "Pushes the preamp. Low settings round off hard chords, high ones growl. One note stays about as loud.", 0, 30, 6, "dB"),
        Float("tone", "Tone", "Tilts the balance around 900 Hz. Below 0 is warm, above 0 is bright.", -100, 100, 0, "%"),
        Float("speaker", "Speaker", "From the direct output at 0 to a small guitar cabinet at 100: no deep bass, more middle, less sizzle.", 0, 100, 40, "%"),
        Float("chorus", "Chorus", "Two slowly moving copies, left and right. Wide and soft. At 0 it is off.", 0, 100, 0, "%"),
        Float("room", "Room", "Amount of a small room around the speaker.", 0, 100, 12, "%"),
        Float("tremolo", "Tremolo", "Depth of the slow pulse. Stereo decides whether it moves from side to side or in level. The mod wheel adds to it.", 0, 100, 25, "%"),
        Float("speed", "Tremolo Rate", "Speed of the pulse. Needs Tremolo above 0.", 0.3, 12, 4.6, "Hz", curve=2, short="Rate"),
        Float("stereo", "Stereo", "Tremolo from side to side at 100, both sides together at 0.", 0, 100, 100, "%"),
        Choice("press_to", "Press To", "What pressing a held pad does to that note. Growl moves the pickup closer and keeps it ringing. Hold never lets it die. Mute chokes it. Swell takes the hammer away and lets pressure bring the note in. Tremolo deepens the pulse of all notes.", ("Growl", "Hold", "Tremolo", "Mute", "Swell")),
        Float("press_amt", "Press Depth", "How strongly pressure acts. Below 0, Growl moves the pickup away and softens the note.", -100, 100, 60, "%", short="Press"),
        Choice("slide_to", "Slide To", "What moving a finger up the pad does, with MPE pads. Offset moves the pickup of that note, Bell brings its chime in, Tremolo deepens the pulse of all notes.", ("Offset", "Bell", "Tremolo")),
        Float("slide_amt", "Slide Depth", "How strongly the position of the finger acts. Below 0 it acts the other way.", -100, 100, 40, "%", short="Slide"),
        Float("level", "Output", "Output level, after everything else. A ceiling behind it keeps every sound below full scale.", -24, 12, 0, "dB"),
        *PLAY.params(),
    ],
    groups=[Group("Presets", ["songs", "bands", "electronic", "hiphop", "ambient"]), Group("Pickup", ["distance", "offset", "type"]), Group("Hammer", ["hardness", "bell", "action", "wear", "touch"]), Group("Ring", ["decay", "fall", "tune"]), Group("Amp", ["drive", "speaker", "tone", "chorus", "room", "level"]),
            Group("Tremolo", ["tremolo", "speed", "stereo"]), Group("Finger", ["press_amt", "slide_amt", "press_to", "slide_to"]), *PLAY.groups()],
    macros=["type", "hardness", "distance", "bell", "decay", "drive", "tremolo", "room"],
    banks=[("Presets", [g for g, *_ in GROUPS]), ("Touch", ["press_to", "press_amt", "slide_to", "slide_amt", "touch", "fall", "action", "wear"]), ("Sound", ["offset", "tone", "speaker", "chorus", "speed", "stereo", "tune", "level"]), ("Keys", ["chord", "spread", "strum"])],
    dsp="voice.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=16,
    hero="hero.js", hero_size=236, meters=dict(swing=3, size=4),
)
