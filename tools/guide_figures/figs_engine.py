"""Part III, The engine: chapters 19 to 28."""
import math

from .lib import Figure


def input_():
    f = Figure("19_input", "One key, three questions",
               "InputPlugin updates ButtonInput before Update runs, so every system sees the same answers.",
               "Five frames of one piano key. It goes down in frame 2 and comes up in frame 5. pressed is true in "
               "frames 2 to 4, just_pressed only in frame 2, just_released only in frame 5.",
               code="Res<ButtonInput<KeyCode>>", seconds=7.5)
    x0, cw = 220, 140
    level = [0, 1, 1, 1, 0]
    f.add(f.text(40, 150, "KeyCode::KeyC", 16, "ink", "mono", 600), f.text(40, 171, "the finger", 15, "muted"))
    for i in range(5):
        f.add(f.text(x0 + i * cw + cw / 2, 104, f"frame {i + 1}", 15, "muted", anchor="middle"))
        if i:
            f.add(f.line(x0 + i * cw, 116, x0 + i * cw, 366, "rule"))
    top, low = 134, 172
    pts = [(x0, top)]
    for i in range(1, 5):
        if level[i] != level[i - 1]:
            pts += [(x0 + i * cw + 8, (top, low)[level[i - 1]]), (x0 + i * cw + 20, (top, low)[level[i]])]
    pts.append((x0 + 5 * cw, top))
    f.add(f.path(pts, "ink", 2.6), f.text(x0 + 2.65 * cw, 160, "down", 15, "muted", anchor="middle"),
          f.text(x0 + cw / 2, 158, "up", 15, "muted", anchor="middle"))
    rows = [("pressed", "is it down?", level), ("just_pressed", "did it go down?", [0, 1, 0, 0, 0]),
            ("just_released", "did it come up?", [0, 0, 0, 0, 1])]
    for r, (name, sub, values) in enumerate(rows):
        y = 200 + r * 57
        f.add(f.text(40, y + 20, name, 16, "ink", "mono", 600), f.text(40, y + 40, sub, 15, "muted"))
        for i, on in enumerate(values):
            x = x0 + i * cw + 10
            cell = f.system(x, y, cw - 20, 44, "true") if on else f.box(x, y, cw - 20, 44, "false", dashed=True, font="mono",
                                                                         tone="muted", weight=None)
            f.add(cell)
            if on:
                f.add(f.light(cell, i * 1.5, min(i * 1.5 + 1.5, 7.2)))
    for i in range(5):
        col = f.rect(x0 + i * cw + 3, 116, cw - 6, 68)
        f.add(f.light(col, i * 1.5, i * 1.5 + 1.5, "second"))
    return f


def transforms():
    f = Figure("20_transforms", "Local in, global out",
               "You write Transform. Bevy works out GlobalTransform in PostUpdate, parents first.",
               "A sun, a planet that is its child and a moon that is the planet's child. Each GlobalTransform is the "
               "parent's combined with the entity's own Transform. In Update it still holds last frame's result; after "
               "TransformSystems::Propagate it is current.", seconds=16)
    cx, cy, r1, r2 = 176, 226, 92, 34
    f.add(f'<circle cx="{cx}" cy="{cy}" r="{r1}" {f._cls(None, "rule")} stroke-width="1.5" stroke-dasharray="4 5"/>')
    moon = (f'<circle cx="{cx + r1}" cy="{cy}" r="{r2}" {f._cls(None, "rule")} stroke-width="1.5" stroke-dasharray="4 5"/>'
            + f.line(cx + r1, cy, cx + r1 + r2, cy, "muted") + f.dot(cx + r1 + r2, cy, "ink", 6))
    turn = lambda svg, o, times: f.animate(svg, [(0, "transform:rotate(0deg)"), (100, f"transform:rotate({360 * times}deg)")],
                                          "transform:rotate(0deg)", "linear", o)
    planet = f.line(cx, cy, cx + r1, cy, "muted") + turn(moon, (cx + r1, cy), 2) + f.dot(cx + r1, cy, "second", 12)
    f.add(turn(planet, (cx, cy), 1), f.dot(cx, cy, "part", 22))
    x = 372
    f.add(f.text(x + 124, 104, "Transform", 15, "ink", "mono", 600), f.text(x + 310, 104, "GlobalTransform", 15, "ink", "mono", 600))
    rows = [("sun", "from the world", "sun", "part"), ("planet", "from the sun", "sun * planet", "second"),
            ("moon", "from the planet", "sun * planet * moon", "ink")]
    for i, (name, local, whole, colour) in enumerate(rows):
        y = 118 + i * 50
        f.add(f.dot(x + 10, y + 20, colour, (10, 8, 6)[i]), f.text(x + 30, y + 25.5, name, 16, weight=600))
        a = f.box(x + 124, y, 140, 40, local, size=15, weight=None)
        b = f.system(x + 310, y, 238, 40, whole, size=15)
        f.add(a, b, f.arrow(a.right + 6, y + 20, b.left - 6, y + 20, "part"))
        f.add(f.light(b, 8.6 + i * 1.2, 10.4 + i * 1.2))
    f.add(f.text(x, 292, "one frame", 15, "muted"))
    y = 304
    upd = f.box(x, y, 148, 60, "Update", "last frame's value", font="mono", size=15)
    prop = f.system(x + 172, y, 254, 60, "TransformSystems::Propagate", "in PostUpdate", size=15)
    now = f.box(x + 450, y, 98, 60, "after", "up to date", "second", size=15)
    f.add(upd, prop, now, f.arrow(upd.right + 3, y + 30, prop.left - 3, y + 30), f.arrow(prop.right + 3, y + 30, now.left - 3, y + 30))
    f.add(f.light(upd, 4.4, 8.2, "second"), f.light(prop, 8, 12), f.light(now, 12, 15.4, "second"))
    return f


def maths():
    f = Figure("21_math", "Off the cushion, along a curve",
               "Vectors say where things go. A curve maps a number to a value, here a push that starts gently.",
               "Left, a billiard ball hits a cushion and its velocity is mirrored along the cushion's normal. Right, "
               "the QuadraticIn easing curve from SOFT to HARD, flat at first and steep at the end.", seconds=6)
    f.add(f.rect(40, 92, 520, 236, fill="rule", stroke="ink", r=8), f.rect(62, 114, 476, 192, fill="panel", stroke="ink", r=3, wash=("part", 0.08)))
    for px, py in ((56, 108), (544, 108), (56, 312), (544, 312), (300, 108), (300, 312)):
        f.add(f.dot(px, py, "ink", 9))
    a, hit, b = (112, 276), (290, 127), (468, 276)
    f.add(f.line(*a, *hit, "part", 1.5, True), f.line(*hit, *b, "part", 1.5, True))
    f.add(f.arrow(146, 247.5, 212, 192.3, "part", width=2.6), f.arrow(324, 155.5, 390, 210.7, "part", width=2.6))
    f.add(f.arrow(290, 127, 290, 196, "second", width=2.6), f.text(290, 216, "normal", 15, "second-t", "mono", None, "middle"))
    f.add(f.text(168, 196, "velocity", 15, "part-t", "mono", None, "end"), f.text(376, 178, "mirrored", 15, "part-t", "mono"))
    f.add(f'<circle cx="{b[0]}" cy="{b[1]}" r="13" {f._cls(None, "muted")} stroke-width="1.5" stroke-dasharray="4 4"/>')
    ball = f'<circle cx="{a[0]}" cy="{a[1]}" r="13" {f._cls("paper", "ink")} stroke-width="1.8"/>'
    f.add(f.animate(ball, [(0, "transform:translate(0px,0px)"), (12, "transform:translate(0px,0px)"),
                           (38, f"transform:translate({hit[0] - a[0]}px,{hit[1] - a[1]}px)"),
                           (64, f"transform:translate({b[0] - a[0]}px,{b[1] - a[1]}px)"), (80, f"transform:translate({b[0] - a[0]}px,{b[1] - a[1]}px)"),
                           (97, "transform:translate(0px,0px)"), (100, "transform:translate(0px,0px)")], "transform:translate(0px,0px)", "linear"))
    f.add(f.code(40, 358, "let after = velocity.reflect(*normal);"))
    px, py, pw, ph = 660, 116, 250, 186
    f.add(f.line(px, py, px, py + ph, "ink"), f.line(px, py + ph, px + pw, py + ph, "ink"),
          f.line(px, py + ph, px + pw, py, "rule", 1.5, True))
    curve = lambda t: (px + pw * t, py + ph - ph * t * t)
    f.add(f.path([curve(i / 40) for i in range(41)], "part", 3))
    f.add(f.text(px - 10, py + 6, "HARD", 15, "muted", "mono", anchor="end"), f.text(px - 10, py + ph + 4, "SOFT", 15, "muted", "mono", anchor="end"),
          f.text(px, py + ph + 22, "0", 15, "muted", "mono", anchor="middle"), f.text(px + pw, py + ph + 22, "1", 15, "muted", "mono", anchor="middle"),
          f.text(px + pw / 2, py + ph + 22, "input", 15, "muted", anchor="middle"))
    f.add(f.code(594, 358, "EaseFunction::QuadraticIn"))
    f.add(f.token(f.dot(*curve(0), "second", 7), [(0, 0, 0)] + [(5 * i / 20, curve(i / 20)[0] - px, curve(i / 20)[1] - py - ph)
                                                                 for i in range(1, 21)], ease="linear"))
    return f


def assets():
    f = Figure("22_assets", "A handle first, the asset later",
               "load returns at once. Look again each frame, and hold a handle for as long as you need the asset.",
               "Eight frames in the life of a painting. The handle exists from frame 1, the asset arrives in frame 4. "
               "Two entities hold strong handles; when the second is dropped in frame 7 the asset is removed a frame later.",
               seconds=10)
    x0, cw = 232, 86
    labels = [("AssetServer", "reads the file"), ("strong handles", "one per picture frame"), ("paintings.get(id)", "what a system finds")]
    ys = (150, 218, 286)
    for y, (a, b) in zip(ys, labels):
        f.add(f.text(40, y + 22, a, 16, "ink", "mono" if a != "strong handles" else "sans", 600), f.text(40, y + 43, b, 15, "muted"))
    top = {1: "load(..)", 4: "it arrives", 6: "1 left", 7: "0 left"}
    for i in range(8):
        x = x0 + i * cw
        f.add(f.text(x + cw / 2, 104, f"{i + 1}" if i else "frame 1", 15, "muted", anchor="middle"))
        if i:
            f.add(f.line(x, 114, x, 344, "rule"))
        if i + 1 in top:
            f.add(f.text(x + cw / 2, 132, top[i + 1], 15, "second-t", weight=600, anchor="middle"))
    f.add(f.box(x0 + 8, ys[0] + 6, 3 * cw - 16, 40, "in the background", None, "second", size=15, weight=None))
    f.add(f.light(f.rect(x0 + 8, ys[0] + 6, 3 * cw - 16, 40), 0, 3.6, "second"))
    counts = [2, 2, 2, 2, 2, 1, 0, 0]
    for i, count in enumerate(counts):
        cx, y = x0 + i * cw + cw / 2, ys[1] + 26
        for k in range(2):
            on = k < count
            tx = cx - 17 + k * 34
            f.add(f.rect(tx - 13, y - 15, 26, 30, fill="paper", stroke="part" if on else "muted", dashed=not on, wash=("part", 0.3) if on else None))
            if on:
                f.add(f.line(tx - 6, y - 5, tx + 6, y - 5, "part", 2), f.line(tx - 6, y + 3, tx + 3, y + 3, "part", 2))
        some = 3 <= i <= 6
        cell = f.system(x0 + i * cw + 7, ys[2] + 6, cw - 14, 40, "Some") if some else \
            f.box(x0 + i * cw + 7, ys[2] + 6, cw - 14, 40, "None", dashed=True, font="mono", tone="muted", weight=None)
        f.add(cell, f.light(cell, i * 1.2, i * 1.2 + 1.2, "part" if some else "stop"))
    f.add(f.text(x0 + 7.5 * cw, 362, "removed", 15, "stop-t", weight=600, anchor="middle"),
          f.text(x0 + 3 * cw + 7, 362, "one asset, shared by both frames", 15, "muted"))
    return f


def scene_parts():
    f = Figure("23_scene_parts", "What is in view, and what is hidden",
               "A camera is an entity, and so is all it looks at. Hiding a parent hides what is below it.",
               "Left, a camera's view between its near and far planes: two things inside it are seen, one above and one "
               "beyond it are not. Right, a tree of entities with the Visibility you set and the InheritedVisibility Bevy computes.",
               seconds=8)
    cam, near, far = (74, 230), 116, 372
    spread = lambda x: (x - cam[0]) * 0.36
    shape = [(near, 230 - spread(near)), (far, 230 - spread(far)), (far, 230 + spread(far)), (near, 230 + spread(near))]
    f.add(f.path(shape, None, 0, True, "part", 0.14), f.path(shape, "part", 1.8, True))
    f.add(f.line(cam[0], cam[1], near, shape[0][1], "part", 1.5, True), f.line(cam[0], cam[1], near, shape[3][1], "part", 1.5, True))
    f.add(f.rect(44, 216, 26, 28, fill="ink", stroke=None), f.path([(70, 226), (80, 219), (80, 241), (70, 234)], None, 0, True, "ink"))
    f.add(f.text(40, 276, "Camera3d", 15, "ink", "mono", 600))
    f.add(f.text(near, 188, "near", 15, "muted", anchor="middle"), f.text(far, 112, "far", 15, "muted", anchor="middle"))
    for i, (x, y, name, seen) in enumerate([(200, 230, "king", True), (310, 200, "castle", True), (206, 126, "lamp", False), (426, 238, "moon", False)]):
        shape = f.rect(x - 13, y - 13, 26, 26, fill="paper", stroke="second" if seen else "muted", dashed=not seen, width=1.8,
                       wash=("second", 0.35) if seen else None)
        f.add(shape, f.text(x, y + 32, name, 15, "ink" if seen else "muted", anchor="middle"))
        f.add(f.light(shape, i * 1.2, i * 1.2 + 1.6, "second" if seen else "stop", grow=5))
    f.add(f.text(40, 354, "Projection sets the shape of this view", 15, "muted"))
    f.add(f.line(486, 92, 486, 362, "rule"))
    f.add(f.text(620, 104, "Visibility", 15, "ink", "mono", 600), f.text(740, 104, "InheritedVisibility", 15, "ink", "mono", 600))
    rows = [(0, "act", "Hidden", False), (1, "castle", "Inherited", False), (1, "trapdoor", "Hidden", False),
            (1, "cast", "Inherited", False), (2, "king", "Inherited", False), (2, "ghost", "Visible", True)]
    for i, (depth, name, setting, shown) in enumerate(rows):
        y, x = 116 + i * 42, 514 + depth * 22
        if depth:
            up = {1: 0, 2: 0, 3: 0, 4: 3, 5: 3}[i]
            f.add(f.path([(x - 14, 116 + up * 42 + 32), (x - 14, y + 17), (x - 4, y + 17)], "rule", 1.5))
        f.add(f.text(x, y + 22.5, name, 16, weight=600))
        s = f.chip(620, y + 4, setting, "part" if setting != "Inherited" else "rule")
        c = f.chip(740, y + 4, "true" if shown else "false", "second" if shown else "rule")
        f.add(s, c, f.text(c.right + 12, y + 22.5, {0: "", 5: "shines through"}.get(i, "own setting" if i == 2 else "from above"), 15, "muted"))
        f.add(f.light(c, 0.6 + i * 1, 2.4 + i * 1, "second" if shown else "stop"))
    f.add(f.light(f.chip(620, 120, "Hidden"), 0, 1.6))
    return f


def ui():
    f = Figure("24_ui", "Boxes that arrange themselves",
               "The parent lays out its children. A click hits the top node, then bubbles up until someone stops it.",
               "Left, an elevator panel laid out as a flexbox column with a display, four floor buttons and a row of door "
               "buttons. Right, a click on a label bubbles to its button, which handles it and stops it before the panel.",
               seconds=8)
    f.add(f.rect(40, 92, 220, 276, r=6, stroke="ink"))
    display = f.box(54, 106, 192, 34, "Display", None, "second", size=15, weight=None)
    f.add(display)
    f.add(f.rect(54, 150, 192, 158, fill=None, stroke="muted", dashed=True))
    floors = []
    for i, n_ in enumerate((4, 3, 2, 1)):
        b = f.system(100, 157 + i * 37, 100, 32, str(n_), weight=None)
        floors.append(b)
        f.add(b)
    d1, d2 = f.box(54, 318, 60, 36, None, None, "second"), f.box(186, 318, 60, 36, None, None, "second")
    tri = lambda x, s: f.path([(x - 6 * s, 336), (x + 4 * s, 329), (x + 4 * s, 343)], None, 0, True, "ink")
    f.add(d1, d2, tri(74, 1), tri(94, -1), tri(206, -1), tri(226, 1))
    notes = [(123, "FlexDirection::Column", "display, floors, doors"), (222, "flex_grow: 1.0", "takes the space left over"),
             (336, "JustifyContent::SpaceBetween", "first and last touch the ends")]
    for y, a, b in notes:
        f.add(f.line(266, y, 288, y, "muted"), f.text(296, y - 1, a, 15, "ink", "mono", 600), f.text(296, y + 19, b, 15, "muted"))
    f.add(f.line(588, 92, 588, 368, "rule"))
    panel = f.box(620, 100, 300, 64, "the panel", "count_miss: never hears of it", None, dashed=True, tone="muted")
    button = f.system(620, 200, 300, 64, "FloorButton(2)", "call_floor runs, then stops it")
    label = f.box(620, 300, 300, 64, 'Text("Floor 2")', "hit first, has no observer", "second", "mono")
    f.add(panel, button, label, f.arrow(660, 296, 660, 268, "second", width=2.6), f.line(660, 198, 660, 166, "stop", 1.8),
          f.text(676, 287, "bubbles to the parent", 15, "second-t"), f.cross(660, 183, "stop", 6),
          f.text(676, 188, "click.propagate(false)", 15, "stop-t", "mono"))
    f.add(f.light(display, 0, 1.2, "second"), f.light(f.rect(54, 150, 192, 158), 1, 2.4), f.light(d1, 2.2, 3.4, "second"), f.light(d2, 2.2, 3.4, "second"))
    f.add(f.light(label, 3.6, 5.2, "second"), f.light(button, 5, 7.4), f.light(floors[2], 3.6, 7.4))
    f.add(f.token(f.dot(660, 296, "second", 6), [(4.8, 0, 0), (5.2, 0, -26)], 0.15))
    return f


def animation():
    f = Figure("25_animation", "Curves that drive a puppet",
               "A clip says how a property changes over time. Two clips at once are mixed by their weights.",
               "Top, a curve through three keyframes gives the height of a puppet at every moment, with a playhead and "
               "the puppet moving together. Below, a crossfade: the weight of rest falls to 0 as soar rises to 1.", seconds=8)
    px, pw, top, h = 140, 520, 104, 104
    at = lambda s: px + pw * s / 3
    height = lambda s: 2 * s if s <= 1 else 3 - s
    y = lambda v: top + h - h * v / 2
    f.add(f.text(40, top + 5, "height 2", 15, "muted"), f.text(40, top + h + 5, "height 0", 15, "muted"))
    f.add(f.line(px, top + h, px + pw, top + h, "muted"), f.line(px, top, px + pw, top, "rule", 1.5, True))
    f.add(f.path([(at(0), y(0)), (at(1), y(2)), (at(3), y(0))], "part", 3))
    for s, v in ((0, 0), (1, 2), (3, 0)):
        cx, cy = at(s), y(v)
        f.add(f.path([(cx, cy - 8), (cx + 8, cy), (cx, cy + 8), (cx - 8, cy)], "part", 2, True, "paper"))
        f.add(f.text(cx, top + h + 26, f"{s} s", 15, "muted", anchor="middle"))
    f.add(f.text(at(2) + 6, y(1) - 10, "Transform::translation", 15, "part-t", "mono"))
    # The puppet hangs at the height the curve gives.
    f.add(f.line(730, 88, 910, 88, "ink", 3), f.line(730, top + h + 22, 910, top + h + 22, "muted"))
    g = y(0)
    string = f.line(820, 88 - h - 20, 820, g - 14, "muted")
    body = (f'<circle cx="820" cy="{g - 8}" r="8" {f._cls("part")}/>' + f.path([(820, g), (836, g + 21), (804, g + 21)], None, 0, True, "part"))
    clip = f'<clipPath id="{f.prefix}-stage"><rect x="700" y="88" width="240" height="160"/></clipPath>'
    f.add(clip, f'<g clip-path="url(#{f.prefix}-stage)">')
    move = [(0, 0), (30, -h), (90, 0), (100, 0)]
    f.add(f.animate(string + body, [(p, f"transform:translate(0px,{n_}px)") for p, n_ in move], "transform:translate(0px,0px)", "linear"), "</g>")
    head = f.line(px, top - 10, px, top + h + 8, "second", 2)
    f.add(f.animate(head, [(0, "transform:translate(0px,0px);opacity:1"), (90, f"transform:translate({pw}px,0px);opacity:1"),
                           (93, f"transform:translate({pw}px,0px);opacity:0"), (97, "transform:translate(0px,0px);opacity:0"),
                           (100, "transform:translate(0px,0px);opacity:1")], "transform:translate(0px,0px);opacity:1", "linear"))
    f.add(f.line(40, 250, 920, 250, "rule"))
    t2, h2 = 286, 60
    f.add(f.text(40, t2 + 5, "weight 1", 15, "muted"), f.text(40, t2 + h2 + 5, "weight 0", 15, "muted"))
    f.add(f.line(px, t2 + h2, px + pw, t2 + h2, "muted"))
    a, b = at(1), at(2)
    f.add(f.rect(a, t2 - 8, b - a, h2 + 8, fill="panel", stroke=None))
    f.add(f.path([(px, t2), (a, t2), (b, t2 + h2), (px + pw, t2 + h2)], "second", 3), f.path([(px, t2 + h2), (a, t2 + h2), (b, t2), (px + pw, t2)], "part", 3))
    f.add(f.text(px + 60, t2 - 9, "rest", 15, "second-t", "mono", 600), f.text(px + pw - 60, t2 - 9, "soar", 15, "part-t", "mono", 600, "end"),
          f.text((a + b) / 2, 368, "both play for one second", 15, "muted", anchor="middle"))
    f.add(f.lines(700, t2 + 2, ["transitions.play(", "  &mut player, soar,", "  Duration::from_secs(1)", ");"], 15, 22, font="mono"))
    head = f.line(px, t2 - 4, px, t2 + h2 + 8, "second", 2)
    f.add(f.animate(head, [(0, "transform:translate(0px,0px);opacity:1"), (90, f"transform:translate({pw}px,0px);opacity:1"),
                           (93, f"transform:translate({pw}px,0px);opacity:0"), (97, "transform:translate(0px,0px);opacity:0"),
                           (100, "transform:translate(0px,0px);opacity:1")], "transform:translate(0px,0px);opacity:1", "linear"))
    return f


def reflection():
    f = Figure("26_reflection", "A value that can describe itself",
               "Derive Reflect, and code that has never seen the type can list, read and change its fields.",
               "A Suspect seen only as dyn Reflect is opened into a table of field names, types and values. Below, the "
               "path rooms[1].items[0].1 is followed step by step from a case file to a number.", seconds=10)
    box = f.box(40, 116, 236, 96, "&dyn Reflect", "some value, type unknown", "second", "mono", 18)
    f.add(box)
    f.add(f'<circle cx="352" cy="156" r="26" {f._cls(None, "ink")} stroke-width="2.6"/>', f.line(370, 175, 392, 198, "ink", 5))
    f.add(f.arrow(box.right + 6, 156, 322, 156, "part"), f.arrow(382, 156, 434, 156, "part"))
    table = f.table(444, 92, ["name", "type", "value"], [["height_cm", "u32", "185"], ["wears_hat", "bool", "true"], ["scar", "String", '"left cheek"']],
                    [176, 150, 150], rh=36)
    f.add(table)
    f.add(f.line(40, 244, 920, 244))
    f.add(f.code(40, 274, 'case_file.path::<u32>("rooms[1].items[0].1")'))
    steps = [("rooms", "Vec<Room>"), ("[1]", "Room"), (".items", "Vec<Item>"), ("[0]", "Item"), (".1", "u32")]
    w, gap = 152, 30
    for i, (part, kind) in enumerate(steps):
        x = 40 + i * (w + gap)
        b = f.system(x, 298, w, 62, part, kind, subfont="mono") if i < 4 else f.box(x, 298, w, 62, part, kind, "second", "mono", subfont="mono")
        f.add(b)
        if i < 4:
            f.add(f.arrow(b.right + 4, 329, b.right + gap - 4, 329, "part"))
        f.add(f.light(b, 4.6 + i * 1, 5.9 + i * 1 if i < 4 else 9.6, "part" if i < 4 else "second"))
    f.add(f.light(box, 0, 1.4, "second"))
    for r in range(3):
        f.add(f.light(table.row(r), 1.2 + r * 1.1, 2.5 + r * 1.1))
    return f


def scenes():
    f = Figure("27_scenes", "From a blueprint to a world, and back",
               "bsn! describes entities to build. A DynamicWorld records entities that exist, as text.",
               "A bsn! blueprint of a cottage becomes three entities. A DynamicWorld writes them to a RON file, and "
               "write_to_world builds them again.", seconds=9)
    f.add(f.text(40, 104, "the blueprint", 15, "muted"), f.text(436, 104, "the entities", 15, "muted"), f.text(740, 104, "the archive", 15, "muted"))
    code = f.code_panel(40, 116, 330, ["bsn! {", "  #Cottage", "  House { floors: 2 }", "  Children [", "    #Kitchen Room { area: 12 }",
                                       "    --", "    #Bedroom Room { area: 9 }", "  ]", "}"], 16)
    f.add(code)
    house = f.system(436, 116, 220, 62, "Cottage", "House { floors: 2 }", subfont="mono")
    rooms = [f.system(470, 206 + i * 82, 186, 62, name, f"Room {{ area: {a} }}", subfont="mono") for i, (name, a) in enumerate([("Kitchen", 12), ("Bedroom", 9)])]
    f.add(house, *rooms)
    for r in rooms:
        f.add(f.path([(452, 178), (452, r.my), (468, r.my)], "ink", 1.5))
    f.add(f.arrow(376, 147, 430, 147, "part", width=2.4))
    # A sheet with a folded corner.
    f.add(f.path([(740, 116), (896, 116), (920, 140), (920, 332), (740, 332)], "second", 1.5, True, "panel"),
          f.path([(896, 116), (896, 140), (920, 140)], "second", 1.5))
    f.add(f.text(756, 146, "house.scn.ron", 15, "ink", "mono", 600))
    for i, line in enumerate(["(resources: {..},", " entities: {", " 12: (House, ..),", " 13: (Room, ..),", " 14: (Room, ..),", " })"]):
        f.add(f.text(756, 178 + i * 25, line, 15, "soft", "mono"))
    f.add(f.arrow(662, 147, 734, 147, "second", flow=True, width=2.2), f.arrow(734, 319, 662, 319, "second", flow=True, width=2.2))
    f.add(f.text(698, 136, "save", 15, "second-t", anchor="middle"), f.text(698, 308, "load", 15, "second-t", anchor="middle"))
    f.add(f.text(740, 358, "write_to_world(..)", 15, "muted", "mono"))
    f.add(f.light(code, 0, 1.8), f.light(house, 1.4, 3.6), f.light(rooms[0], 2, 4.2), f.light(rooms[1], 2.6, 4.8))
    f.add(f.light(f.rect(740, 116, 180, 216), 5, 7.4, "second"))
    return f


def tasks():
    f = Figure("28_tasks", "Slow work beside the frame loop",
               "Start the work, keep the Task, and ask each frame whether it is done. No frame ever waits.",
               "Six frames on the main thread. In frame 1 start_baking spawns a task on another thread. In frames 2 to 4 "
               "check_ready returns None. The task ends during frame 4, and in frame 5 check_ready returns the loaf.", code="check_ready(&mut baking.0)", seconds=9)
    x0, cw, gap = 170, 116, 11
    f.add(f.text(40, 154, "main thread", 16, weight=600), f.text(40, 175, "one box a frame", 15, "muted"),
          f.text(40, 254, "task pool", 16, weight=600), f.text(40, 275, "another thread", 15, "muted"),
          f.text(40, 334, "the ticket", 16, weight=600), f.text(40, 355, "its component", 15, "muted"))
    at = lambda i: x0 + i * (cw + gap)
    says = ["spawn", "None", "None", "None", "Some(loaf)", "nothing left"]
    boxes = []
    for i, word in enumerate(says):
        f.add(f.text(at(i) + cw / 2, 110, f"frame {i + 1}", 15, "muted", anchor="middle"))
        if i == 5:
            b = f.box(at(i), 126, cw, 52, word, dashed=True, tone="muted", size=15, weight=None)
        elif i in (0, 4):
            b = f.box(at(i), 126, cw, 52, word, None, "second", "mono", size=15)
        else:
            b = f.system(at(i), 126, cw, 52, word, size=15)
        boxes.append(b)
        f.add(b)
    y, h, x1, x2 = 236, 44, at(0) + cw / 2, at(3) + 88
    bar = f.rect(x1, y, x2 - x1, h, stroke="second", wash=("second", 0.16))
    f.add(bar)
    fill = f.rect(x1, y, x2 - x1, h, fill="second", stroke=None)
    grow = lambda s: f"transform:scaleX({s});opacity:.3"
    f.add(f.animate(fill, [(0, grow(0)), (5, grow(0)), (57, grow(1)), (88, grow(1)), (92, "transform:scaleX(1);opacity:0"), (100, "transform:scaleX(0);opacity:0")],
                    "transform:scaleX(0);opacity:0", "linear", (x1, y)))
    f.add(f.text((x1 + x2) / 2, y + 28, "bake(ticket.bread, ..)", 15, "ink", "mono", None, "middle"))
    f.add(f.arrow(x1, 182, x1, y - 4, "second", width=2.2), f.arrow(x2, y + 22, at(4) + cw / 2, 184, "second", elbow="hv", width=2.2))
    for i in (1, 2, 3):
        f.add(f.arrow(at(i) + cw / 2 - 10, 184, at(i) + cw / 2 - 10, y - 4, "part", dashed=True), f.text(at(i) + cw / 2 + 2, 214, "ready?", 15, "part-t"))
    a = f.box(at(0), 316, at(4) - at(0) - gap, 44, "Baking(Task<..>)", None, "part", "mono", weight=None)
    b = f.box(at(4), 316, at(5) + cw - at(4), 44, "Loaf(..)", None, "second", "mono", weight=None)
    f.add(a, b)
    for i, bx in enumerate(boxes[:5]):
        f.add(f.light(bx, i * 1.3, i * 1.3 + 1.3, "second" if i in (0, 4) else "part"))
    f.add(f.light(b, 5.8, 8.4, "second"))
    return f


FIGURES = {
    "19_input": input_, "20_transforms": transforms, "21_math": maths, "22_assets": assets, "23_scene_parts": scene_parts,
    "24_ui": ui, "25_animation": animation, "26_reflection": reflection, "27_scenes": scenes, "28_tasks": tasks,
}
