"""The mark: a leaf whose veins are the rows and columns of a table.

The leaf is a square with two opposite corners rounded. It is cut into four rows
and four columns, and along the diagonal from the stem to the tip. Everything is
a plain polygon, so the mark needs no mask and has a transparent background.
"""
import math

SIZE = 256
LEFT, TOP, RIGHT, BOTTOM = 44, 12, 244, 212
RADIUS = 158        # of the two rounded corners
CELLS = 4
GAP = 9             # between rows and between columns
VEIN = 11           # along the diagonal
STEM = (14, 242)    # where the stem ends


def _outline():
    points = [(LEFT, BOTTOM)]
    for i in range(41):  # top left corner
        a = math.pi + i / 40 * math.pi / 2
        points.append((LEFT + RADIUS + RADIUS * math.cos(a), TOP + RADIUS + RADIUS * math.sin(a)))
    points.append((RIGHT, TOP))
    for i in range(41):  # bottom right corner
        a = i / 40 * math.pi / 2
        points.append((RIGHT - RADIUS + RADIUS * math.cos(a), BOTTOM - RADIUS + RADIUS * math.sin(a)))
    return points


def _clip(points, a, b, c):
    """The part of a convex polygon where a*x + b*y <= c."""
    out = []
    for i, p in enumerate(points):
        q = points[(i + 1) % len(points)]
        dp, dq = a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c
        if dp <= 0:
            out.append(p)
        if (dp < 0 < dq) or (dq < 0 < dp):
            t = dp / (dp - dq)
            out.append((p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])))
    return out


def _area(points):
    return abs(sum(p[0] * q[1] - q[0] * p[1] for p, q in zip(points, points[1:] + points[:1]))) / 2


def _path(points):
    return "M" + "L".join(f"{x:.1f} {y:.1f}".replace(".0", "") for x, y in points) + "Z"


def columns():
    """One path for each column of the leaf, from left to right."""
    step = (RIGHT - LEFT + GAP) / CELLS
    side = LEFT + BOTTOM  # x + y on the diagonal's normal: the vein runs from (LEFT, BOTTOM) to (RIGHT, TOP)
    half = VEIN / math.sqrt(2)
    out = []
    for column in range(CELLS):
        path = ""
        for row in range(CELLS):
            x, y = LEFT + column * step, TOP + row * step
            cell = _outline()
            for a, b, c in ((-1, 0, -x), (1, 0, x + step - GAP), (0, -1, -y), (0, 1, y + step - GAP)):
                cell = _clip(cell, a, b, c)
            if column == 0 and row == CELLS - 1:  # the stem joins this cell, so the vein starts after it
                path += _path(cell)
                continue
            for a, b, c in ((1, 1, side - half), (-1, -1, -side - half)):
                piece = _clip(cell, a, b, c)
                if len(piece) > 2 and _area(piece) > 12:
                    path += _path(piece)
        out.append(path)
    return out


def stem():
    """The stem, a stroke from its end into the first cell."""
    (x, y), w, v = STEM, 5.5, 4
    end = (LEFT + 8, BOTTOM - 8)
    return _path([(x - w, y - w), (end[0] - v, end[1] - v), (end[0] + v, end[1] + v), (x + w, y + w)])


HIGHLIGHT = 2  # the column that is drawn in the second colour
