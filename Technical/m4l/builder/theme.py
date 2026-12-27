"""The visual identity, with the same hex values as Technical/crates/ct-ui/src/theme.rs (a test compares them)."""
INK, PAPER = "#121C1A", "#F4F7F5"
GROUND, RAISED, LINE, MUTED = "#DFE4E2", "#F4F7F5", "#B2BCB8", "#4A5753"      # the light theme
FAMILIES = dict(Dynamics="#FF7A5C", Tone="#F7BC3D", Colour="#F093B8", Space="#7DB4F0", Motion="#5CCBAA", Pitch="#BFA8F2",
                Utility="#B4C2BC", Synth="#D3DE4A", Drum="#FF9E45", Midi="#86D6E6")


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def rgba(h, a=1.0):
    return [round(c / 255, 6) for c in rgb(h)] + [a]


def mix(a, b, t):
    return "#%02X%02X%02X" % tuple(int(x + (y - x) * t + 0.5) for x, y in zip(rgb(a), rgb(b)))


def field(family):
    f = FAMILIES[family]
    return dict(field=f, hi=mix(f, "#FFFFFF", 0.32), lo=mix(f, INK, 0.16))


def contrast(a, b):
    def lum(h):
        return sum(w * (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for w, v in zip((0.2126, 0.7152, 0.0722), (c / 255 for c in rgb(h))))
    x, y = lum(a), lum(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)
