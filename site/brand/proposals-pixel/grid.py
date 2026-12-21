# Pixel-grid drawings for proposal 3 (and the pixel favicons): letters and symbol as cell maps, traced to one SVG path each.
#   python3 site/brand/proposals-pixel/grid.py
# Writes 3/src/word.svg (the wordmark, 1 unit = 1 cell) and N/logo/favicon-{16,32}.svg (the symbol on a 16 and 32 cell grid).
from pathlib import Path
import re
here = Path(__file__).parent

# Cap 12 cells, x-height 9, descender 3, stems and bars 2 cells: the symbol's own step (2 units). Counters are 2 cells,
# so letters are narrow like its towers; corners lose one cell like its roofs, and the l carries the spire.
# Rows run top to bottom; every glyph sits on the baseline (row 12), only p goes below it (3 rows).
G = {
"C": """
.#####
######
##....
##....
##....
##....
##....
##....
##....
##....
######
.#####""",
"u": """
##..##
##..##
##..##
##..##
##..##
##..##
##..##
######
.#####""",
"r": """
##.##
#####
###..
##...
##...
##...
##...
##...
##...""",
"s": """
.#####
######
##....
#####.
.#####
....##
....##
######
#####.""",
"e": """
.####.
######
##..##
######
######
##....
##....
######
.#####""",
"d": """
....##
....##
....##
.#####
######
##..##
##..##
##..##
##..##
##..##
######
.#####""",
"A": """
.####.
######
##..##
##..##
##..##
##..##
######
######
##..##
##..##
##..##
##..##""",
"p": """
#####.
######
##..##
##..##
##..##
##..##
##..##
######
#####.
##....
##....
##....""",
"l": """
#..
#..
##.
##.
##.
##.
##.
##.
##.
##.
##.
##.
###
.##""",
}
DESC = {"p": 3}

def cells(rows, ox=0, oy=0):
    return {(ox + x, oy + y) for y, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}

def trace(on):
    """Outline a set of filled cells as closed loops (clockwise, holes counter-clockwise), merged edges, one path d."""
    edges = {}
    for (x, y) in on:
        for a, b, n in (((x, y), (x + 1, y), (x, y - 1)), ((x + 1, y), (x + 1, y + 1), (x + 1, y)),
                        ((x + 1, y + 1), (x, y + 1), (x, y + 1)), ((x, y + 1), (x, y), (x - 1, y))):
            if n not in on: edges.setdefault(a, []).append(b)
    d = []
    while edges:
        start = next(iter(edges)); pts = [start]; cur = start
        while True:
            nxt = edges[cur].pop()
            if not edges[cur]: del edges[cur]
            if nxt == start: break
            pts.append(nxt); cur = nxt
        # drop collinear points
        k = [p for i, p in enumerate(pts) if not ((pts[i - 1][0] == p[0] == pts[(i + 1) % len(pts)][0]) or (pts[i - 1][1] == p[1] == pts[(i + 1) % len(pts)][1]))]
        d.append("M" + "L".join(f"{x} {y}" for x, y in k) + "Z")
    return "".join(d)

def word(text, track=1, space=4):
    on, x = set(), 0
    for ch in text:
        if ch == " ": x += space; continue
        rows = G[ch].strip("\n").split("\n")
        on |= cells(rows, x, 14 - len(rows) + DESC.get(ch, 0)); x += max(len(r) for r in rows) + track
    w = x - track
    return on, w

assert trace({(0, 0)}) == "M0 0L1 0L1 1L0 1Z"
on, w = word("Cursed Apple")
h = max(y for _, y in on) + 1  # rows 0-1 spire, 2-13 cap, 14-16 descender; baseline at y = 14
(here / "3/src/word.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" fill="currentColor" role="img" aria-label="Cursed Apple"><path d="{trace(on)}"/></svg>\n')

# The symbol redrawn by hand on a 32 and a 16 cell grid (windowless: windows vanish under 48 px, as in logo/favicon.svg).
SYM = {32: (4, 2, """
........................
..............#####.....
.............#####......
............####........
............#...........
............#...........
............#...........
............#...........
...........###..........
......##..#####.........
......###.#####..##.....
.....####.#####..###....
.....####.#####.####....
.##..####.#####.####....
####.####.#####.####.##.
####.####.#####.####.###
####.####.#####.####.###
####.####.#####.####.###
########################
########################
########################
########################
########################
.######################.
.######################.
..####################..
...##################...
.....####......####....."""),
16: (2, 1, """
............
.......###..
......###...
......#.....
......#.....
.....###....
..##.###.##.
..##.###.##.
############
############
############
.##########.
..########..
...##...##..""")}
for n, (ox, oy, m) in SYM.items():
    on = cells(m.strip("\n").split("\n"), ox, oy)
    for name, bg, fg in (("dark", "#100e0e", "#c9a45c"), ("light", "#f3e7cf", "#86662a")):
        (here / f"3/logo/pixel-{n}-{name}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {n} {n}" shape-rendering="crispEdges" role="img" aria-label="Cursed Apple\'s Mods"><rect width="{n}" height="{n}" fill="{bg}"/><path fill="{fg}" d="{trace(on)}"/></svg>\n')
print("grid drawings written")
