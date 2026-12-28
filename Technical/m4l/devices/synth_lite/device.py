"""Synth Lite: the light brother of the plugin Synth, mode Analogue, with the same first eight knobs. voice.genexpr is one note, shared.genexpr the LFO that
all notes share, bus.genexpr what follows them. Notes, fingers and chords come from Play (builder/voices.js).
"""
from pathlib import Path

from builder import Choice, Device, Float, Group, Int, Play, preset_menu

GROUPS = [("pads", "Pads", "long chords"), ("keys", "Keys", "chords and parts that are played like a piano or an organ"), ("brass", "Brass & Strings", "brass and string sections"),
          ("leads", "Leads", "melodies, most with one voice that slides between keys"), ("basses", "Basses", "bass lines with one voice"), ("plucks", "Plucks", "short notes, riffs and arpeggios")]
WAVES = ("Saw", "Pulse", "Both", "Triangle")
PLAY = Play(
    goals={"bright": "Bright", "swell": "Level", "shake": "Shake", "peak": "Reson", "apart": "Detune", "thin": "Pulse", "bite": "Drive", "deep": "Wobble", "ring": "Ring"}, shared=("deep",),
    press=("bright", 45), slide=("peak", 80), side=("pitch", 100), strip=("pitch", 100), wheel=("shake", 80),
    chord=True, mode=("poly", "mono", "legato"), landing=True,
)

FINGERS = PLAY.params()
for p in FINGERS:
    if p.id.endswith("_to"):
        p.hint += " Bright opens the filter by up to four octaves, Reson adds Resonance, or takes it away and closes the filter a little, Ring makes a note fade up to six times as slowly or as fast, Level fades or doubles it. Each note follows its own finger. Wobble moves all notes."
        p.hint += " Slide counts from where the finger landed." if p.id == "slide_to" else ""

DEVICE = Device(
    name="Synth Lite", type="instrument", family="Synth",
    summary="An analogue-style synth for chords, leads and basses that needs no computer beside a Push. Every finger bends, opens or shakes its own note of a chord.",
    params=[
        *(preset_menu(Path(__file__).with_name("presets.json"), g, n, w, short=n) for g, n, w in GROUPS),
        Float("cutoff", "Cutoff", "Where the filter starts to dull the sound. Low is dark and round, high is open and bright.", 30, 18000, 700, "Hz", curve=3),
        Float("resonance", "Resonance", "Emphasis at the cutoff. A little adds a vowel and bite. Above 92 the filter sings a note of its own.", 0, 100, 16, "%", short="Reson"),
        Float("filter_env", "Filter Env", "How far each note opens the filter, up to seven octaves, before it settles: the bark of brass, the snap of a bass. Below 0 it closes it.", -100, 100, 40, "%", short="Filt Env"),
        Float("attack", "Attack", "How long a note takes to reach full level. Below 5 it punches, above 300 it swells.", 0.3, 8000, 12, "ms", curve=4),
        Float("release", "Release", "How long a note rings after the key is let go, for level and filter together, to 60 dB down.", 5, 12000, 600, "ms", curve=4),
        Float("detune", "Detune", "Distance between the two oscillators. A few cents shimmer, 10 to 20 are wide, 50 is sour. Needs Osc Balance away from its ends.", 0, 100, 10, "ct", curve=2),
        Float("drive", "Drive", "How hard the oscillators hit the filter. Thickens, then growls, and tames the resonance. The level stays about the same.", 0, 24, 6, "dB"),
        Float("width", "Width", "Spreads the notes of a chord between the speakers. Low notes stay in the middle, and so does a single voice in Mono and Legato.", 0, 100, 70, "%"),
        Choice("wave_1", "Wave 1", "Waveform of the first oscillator. Saw is full, Pulse is hollow, Both together are the thickest, Triangle is soft.", WAVES, 0),
        Choice("wave_2", "Wave 2", "Waveform of the second oscillator. You hear it when Osc Balance is above 0.", WAVES, 2),
        Float("balance", "Osc Balance", "Balance between the oscillators: at 0 only the first sounds, at 100 only the second.", 0, 100, 50, "%", short="Balance"),
        Int("pitch_2", "Pitch 2", "Interval of the second oscillator above the first. 7 is a fifth, 12 an octave.", -24, 36, 0, "st"),
        Float("pulse_width", "Pulse Width", "Share of each cycle that the pulse is high. 50 is hollow like a clarinet, the ends are thin and nasal. Only for waves with a pulse.", 5, 95, 50, "%", short="Pulse W"),
        Float("pulse_motion", "Pulse Motion", "Lets the pulse width sway slowly, in every note at its own pace, so that one note moves like an ensemble. Only for waves with a pulse.", 0, 100, 35, "%", short="Pulse Mot"),
        Float("sub_osc", "Sub", "Square wave an octave below the first oscillator. Weight for basses and single lines.", 0, 100, 0, "%"),
        Float("hiss", "Noise", "Hiss before the filter: breath for pads, wind and surf with high resonance.", 0, 100, 0, "%"),
        Choice("slope", "Filter", "24 dB is dark, thick and round. 12 dB is brassy and open and lets more top through.", ("24 dB", "12 dB"), 0),
        Float("key_follow", "Key Follow", "How much the filter opens for higher notes. At 100 a singing filter plays in tune.", 0, 100, 45, "%", short="Key Foll", small=True),
        Float("filter_attack", "Filter Attack", "Time the filter takes to open. 30 to 80 gives brass its bloom.", 0.3, 6000, 8, "ms", curve=4, short="Filt Att"),
        Float("filter_decay", "Filter Decay", "Time the filter takes to fall to Filter Sustain, to 60 dB down. Short is a pluck, long is a sigh.", 10, 12000, 1500, "ms", curve=4, short="Filt Dec"),
        Float("filter_sustain", "Filter Sustain", "How open the filter stays while the key is held.", 0, 100, 30, "%", short="Filt Sus"),
        Float("decay", "Decay", "Time the level takes to fall to Sustain after the attack, to 60 dB down.", 10, 12000, 2500, "ms", curve=4),
        Float("sustain", "Sustain", "Level while the key is held. At 0 every note is a pluck.", 0, 100, 75, "%"),
        Float("touch", "Velocity", "How much softer playing lowers the level and the opening of the filter. At 0 every note is alike and full.", 0, 100, 55, "%"),
        Float("vibrato", "Vibrato", "Depth of each note's own vibrato, which fades in within half a second. A finger set to Shake adds up to 60 cents, and the filter trembles along.", 0, 100, 0, "ct", curve=2),
        Float("vibrato_rate", "Vibrato Rate", "Speed of each note's own LFO, for Vibrato, Filter LFO and Shake.", 0.05, 12, 5.2, "Hz", curve=2, short="Vib Rate"),
        Float("lfo_filter", "Filter LFO", "The LFO of each note also moves its filter, by up to an octave and a half up and down.", 0, 100, 0, "%", short="Filt LFO"),
        Float("wobble", "Wobble", "Depth of the LFO that all notes share. It moves what Wobble To says. Below 0 it starts the other way.", -100, 100, 0, "%"),
        Choice("wobble_to", "Wobble To", "What Wobble moves: the filter by up to three octaves, the level down to silence, or the pitch by up to an octave.", ("Filter", "Level", "Pitch"), 0, short="Wob To"),
        Choice("wobble_shape", "Wobble Shape", "Wave of the shared LFO: Sine, falling Saw, Square, or a new Random level at every turn.", ("Sine", "Saw", "Square", "Random"), 0, short="Shape"),
        Choice("wobble_sync", "Wobble Sync", "Speed of Wobble as a note value at the tempo of the Set. Free uses Wobble Rate. It begins again with the first key after a rest.", ("Free", "1/1", "1/2", "1/4", "1/8", "1/8 T", "1/16"), 0, short="Sync"),
        Float("wobble_rate", "Wobble Rate", "Speed of the shared LFO when Wobble Sync is Free.", 0.05, 20, 4, "Hz", curve=3, short="Wob Rate"),
        Float("glide", "Glide", "Time to slide to a new note. In Legato only keys that overlap slide. In Poly every note slides from the one its voice played last.", 0, 3000, 0, "ms", curve=3),
        Int("tune", "Tune", "Transposes the keyboard, also notes that sound. -12 is an octave lower.", -24, 24, 0, "st"),
        Float("drift", "Drift", "How much notes differ in tuning, brightness and timing. 0 is a computer, 25 a well-kept instrument, 100 one that needs service.", 0, 100, 25, "%"),
        Float("chorus", "Chorus", "Two slowly moving copies, left and right. Makes strings and pads wide.", 0, 100, 20, "%"),
        Float("echo", "Echo", "Level of the echoes, and how long they go on. They change sides.", 0, 100, 0, "%"),
        Choice("echo_time", "Echo Time", "Note lengths use the Set tempo. Choose milliseconds for a fixed time. What would be longer than 1.9 seconds is halved.", ("1/16", "1/8 triplet", "1/8", "1/8 dotted", "1/4", "1/4 dotted", "125 ms", "250 ms", "375 ms", "500 ms", "750 ms", "1000 ms"), 3),
        Float("room", "Room", "Amount of a small room around the sound.", 0, 100, 15, "%"),
        Float("level", "Output", "Output level, after everything else. A limiter behind it keeps every sound below full scale.", -24, 12, -2, "dB"),
        Float("rest", "Rest Level", "Level of a key that is held but not pressed. Turn it down and lead Press to Level, and pressure brings each note in like a bow.", 0, 100, 100, "%", short="Rest"),
        *FINGERS,
    ],
    groups=[
        Group("Presets", ["basses", "plucks", "pads", "keys", "brass", "leads"]),
        Group("Filter", ["cutoff", "resonance", "filter_env", "drive", "slope", "key_follow"]),
        Group("Envelopes", ["attack", "release", "decay", "sustain", "filter_attack", "filter_decay", "filter_sustain", "touch"]),
        Group("Waves", ["detune", "balance", "pitch_2", "sub_osc", "pulse_width", "pulse_motion", "hiss", "drift", "wave_1", "wave_2"]),
        Group("LFOs", ["vibrato", "vibrato_rate", "lfo_filter", "wobble", "wobble_rate", "wobble_to", "wobble_shape", "wobble_sync"]),
        Group("Space", ["width", "chorus", "room", "echo", "level", "echo_time"]),
        Group("Fingers", ["press_amt", "slide_amt", "side_amt", "strip_amt", "wheel_amt", "press_curve", "slide_curve", "rest", "press_to", "slide_to", "side_to", "strip_to", "wheel_to"]),
        Group("Keys", ["strum", "glide", "tune", "chord", "spread", "mode", "priority"]),
    ],
    macros=["wave_1", "cutoff", "resonance", "filter_env", "attack", "release", "detune", "width"],
    banks=[
        ("Presets", [*(g for g, *_ in GROUPS), "level", "drift"]),
        ("Fingers", ["press_to", "press_amt", "press_curve", "slide_to", "slide_amt", "slide_curve", "side_to", "side_amt"]),
        ("Chords", ["chord", "spread", "strum", "mode", "priority", "glide", "tune", "touch"]),
        ("Waves", ["wave_2", "balance", "pitch_2", "pulse_width", "pulse_motion", "sub_osc", "hiss", "drive"]),
        ("Envelopes", ["decay", "sustain", "filter_attack", "filter_decay", "filter_sustain", "key_follow", "slope", "rest"]),
        ("LFOs", ["vibrato", "vibrato_rate", "lfo_filter", "wobble", "wobble_rate", "wobble_sync", "wobble_to", "wobble_shape"]),
        ("FX, Wheels", ["chorus", "echo", "echo_time", "room", "wheel_to", "wheel_amt", "strip_to", "strip_amt"]),
    ],
    dsp="voice.genexpr", shared="shared.genexpr", bus="bus.genexpr", script="logic.js", presets="presets.json", play=PLAY, voices=24, tempo=True,
    hero="hero.js", hero_size=250, meters=dict(level=3, limit=4),
)
