"""Automatic presentation layout. Everything lands on one grid, so devices look like one family.

Effects, instruments, MIDI effects: 169 px high. The hero field on the left, then one card per group.
A card has a title, two rows of dials, and a bottom row of menus, switches and number boxes.
MIDI tools: a small canvas (152 x 147). The hero on top, optional page tabs, then rows of label and value.
"""
from math import ceil

HEIGHT, M = 169, 6
COL, DIAL = 50, (46, 48)
ROW_Y = (24, 77)               # tops of the two dial rows
SMALL_Y, SMALL_H = 142, 16     # the bottom row; its labels sit 14 px above
TOOL_ROWS, TOOL_ROW_H = 5, 16


def plan(d):
    """Return size, hero rect, cards, labels [(text, rect, font size, page, owner id)], controls {id: (rect, page)}, tab rect."""
    return tool(d) if d.tool else strip(d)


def strip(d):
    x, cards, labels, controls = M, [], [], {}
    hero = None
    if d.hero:
        hero = (M, M, d.hero_size, HEIGHT - 2 * M)
        x += d.hero_size + M
    for g in d.groups:
        ps = [d.by_id[i] for i in g.params]
        dials, small = [p for p in ps if p.kind in ("float", "int") and not p.small], [p for p in ps if p.items or p.small]
        span = lambda p: 2 if p.items and max(len(i) for i in (p.items if p.kind == "choice" else (p.short,))) > 7 else 1
        cols = max(1, ceil(len(dials) / 2), ceil(len(g.title) * 6.5 / COL))
        # Small controls fill the bottom row; what does not fit goes into free dial cells, then into new columns.
        while True:
            cells = [(c, r) for r in (0, 1) for c in range(cols)]
            free, used, rest = cells[len(dials):], 0, []
            spots = {}
            for p in small:
                if used + span(p) <= cols:
                    spots[p.id] = (used, 2)
                    used += span(p)
                else:
                    rest.append(p)
            for p in rest:
                spot = next(((c, r) for c, r in free if span(p) == 1 or (c + 1, r) in free), None)
                if spot is None:
                    break
                spots[p.id] = spot
                free = [f for f in free if f not in ([spot] if span(p) == 1 else [spot, (spot[0] + 1, spot[1])])]
            else:
                break
            cols += 1
        width = cols * COL + 4
        cards.append((x, M, width, HEIGHT - 2 * M))
        labels.append((g.title, (x + 5, M + 2, width - 8, 16), 11, 0, None))
        at = lambda c: x + 4 + c * COL
        for p, (c, r) in zip(dials, cells):
            controls[p.id] = ((at(c), ROW_Y[r], *DIAL), 0)
        for p in small:
            c, r = spots[p.id]
            y, w = SMALL_Y if r == 2 else ROW_Y[r] + 22, span(p) * COL - 4
            controls[p.id] = ((at(c), y, w, SMALL_H), 0)
            if p.kind != "toggle":
                labels.append((p.short, (at(c) - 1, y - 15, w + 2, 14), 10, 0, p.id))
        x += width + M
    return dict(size=(x, HEIGHT), hero=hero, cards=cards, labels=labels, controls=controls, tab=None)


def tool(d):
    from .device import Page
    w, h = d.canvas
    m, paged = 4, any(isinstance(g, Page) for g in d.groups)
    pages = [g.params for g in d.groups] if paged else [[i for g in d.groups for i in g.params]]
    rows = max(len(p) for p in pages)
    top = h - m - rows * TOOL_ROW_H + 1 if d.hero else m + (19 if paged else 0)
    tab = (m, top - 19, w - 2 * m, 16) if paged else None
    room = (tab[1] if tab else top) - m - 3
    if top + rows * TOOL_ROW_H > h + 1 or (d.hero and room < 24):
        raise ValueError(f"{d.name}: {rows} rows do not fit in {w} x {h}; use Page groups of at most {TOOL_ROWS}")
    labels, controls = [], {}
    split = m + round((w - 2 * m) * 0.46)
    for page, ids in enumerate(pages):
        for r, i in enumerate(ids):
            y = top + r * TOOL_ROW_H
            labels.append((d.by_id[i].short, (m, y, split - m, 15), 10, page, i))
            controls[i] = ((split, y, w - m - split, 15), page)
    return dict(size=(w, h), hero=(m, m, w - 2 * m, room) if d.hero else None, cards=[], labels=labels, controls=controls, tab=tab)
