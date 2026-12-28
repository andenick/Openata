"""The visual identity. Colours are read from Technical/crates/ct-ui/src/theme.rs, so plugins and devices cannot drift apart.

A device is saved in light colours. theme.js, a part of every display, then follows the theme that is chosen in Live. One of Ableton's
own devices sends colours to its controls in the same way (messages such as "textcolor 0.1 0.1 0.1 1."); DEVICE_GUIDE.md has the sources."""
import re
from pathlib import Path

_RS = (Path(__file__).resolve().parents[2] / "crates/ct-ui/src/theme.rs").read_text(encoding="utf-8")
_HEX = r"\(0x(\w\w), 0x(\w\w), 0x(\w\w)\)"


def _find(pattern, n=1):
    found = re.findall(pattern, _RS, re.S)
    if len(found) < n:
        raise ValueError(f"theme.rs changed shape: {pattern} not found")
    return found


INK, PAPER = ("#" + "".join(_find(rf"pub const {n}: Color32 = Color32::from_rgb{_HEX}")[0]) for n in ("INK", "PAPER"))
FAMILIES = {name: "#" + "".join(h) for name, *h in _find(rf"Family::(\w+) => {_HEX}", 10)}
_light = _find(r"\} else \{\s*(\(c\(.*?)\};")[0]                     # ground, PAPER, white, line, INK, muted
GROUND, LINE, MUTED = ("#" + "".join(h) for h in re.findall("c" + _HEX, _light))
RAISED = PAPER
_HI, _LO = float(_find(r"field_hi: mix\(field, Color32::WHITE, ([\d.]+)\)")[0]), float(_find(r"field_lo: mix\(field, INK, ([\d.]+)\)")[0])


def rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def rgba(h, a=1.0):
    return [round(c / 255, 6) for c in rgb(h)] + [a]


def mix(a, b, t):
    return "#%02X%02X%02X" % tuple(int(x + (y - x) * t + 0.5) for x, y in zip(rgb(a), rgb(b)))


def field(family):
    f = FAMILIES[family]
    return dict(field=f, hi=mix(f, "#FFFFFF", _HI), lo=mix(f, INK, _LO))


# What follows Live's theme: {object: {attribute: colour of theme.js}}. For a panel and a label it depends on what they were given, see follows().
# The display is not in the list: ink on the family colour reads the same in every theme.
_FRAME = {"textcolor": "text", "bordercolor": "line", "focusbordercolor": "text"}
FOLLOW = {
    "panel": {"bgfillcolor": "card"}, "live.comment": {"textcolor": "text"},
    "live.dial": {**_FRAME, "activedialcolor": "text", "activefgdialcolor": "line", "activeneedlecolor": "text"},
    "live.numbox": {**_FRAME, "activebgcolor": "card", "activeslidercolor": "glow"}, "live.menu": {**_FRAME, "activebgcolor": "card", "hltcolor": "glow", "tricolor": "text"},
    "live.text": {**_FRAME, "activebgcolor": "card", "activetextcolor": "text", "activebgoncolor": "glow", "activetextoncolor": "text"},
    "live.tab": {**_FRAME, "activebgcolor": "card", "activebgoncolor": "glow", "textoncolor": "text"},
}
ROLES = ("ground", "card", "line", "text", "muted", "glow")


def follows(box):
    """{attribute: role} for one box of the presentation."""
    roles = dict(FOLLOW.get(box["maxclass"], {}))
    if box["maxclass"] == "panel" and box["bgcolor"] == rgba(GROUND):
        roles["bgfillcolor"] = "ground"
    if box["maxclass"] == "live.comment" and box["textcolor"] == rgba(MUTED):
        roles["textcolor"] = "muted"
    return roles


def contrast(a, b):
    def lum(h):
        return sum(w * (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) for w, v in zip((0.2126, 0.7152, 0.0722), (c / 255 for c in rgb(h))))
    x, y = lum(a), lum(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)
