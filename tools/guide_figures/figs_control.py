"""Part II, Control flow and communication: chapters 10 to 18."""
from .lib import Figure


def run_conditions():
    f = Figure("10_run_conditions", "A gate in front of a system",
               "A run condition is a system that returns a bool. It is asked each time the schedule runs.",
               "Six frames. When the sky is dark the condition is_dark returns true, the gate opens and turn_lens "
               "runs. In the other frames the gate stays shut and the system is skipped.",
               code="turn_lens.run_if(is_dark)", seconds=9)
    f.add(f.text(40, 154, "Sky.dark", 16, "ink", "mono", 600), f.text(40, 175, "a resource", 15, "muted"),
          f.text(40, 236, "is_dark", 16, "ink", "mono", 600), f.text(40, 257, "the gate", 15, "muted"),
          f.text(40, 326, "turn_lens", 16, "ink", "mono", 600), f.text(40, 347, "the system", 15, "muted"))
    dark = [False, False, True, True, True, False]
    for i, on in enumerate(dark):
        x, w = 176 + i * 126, 114
        cx = x + w / 2
        f.add(f.text(cx, 104, f"frame {i + 1}", 15, "muted", anchor="middle"), f.rect(x, 116, w, 250, fill=None, stroke="rule"))
        if on:
            f.add(f'<path d="M{cx + 4},142 a18,18 0 1 0 12,28 a14,14 0 0 1 -12,-28 z" {f._cls("part")}/>')
        else:
            f.add(f'<circle cx="{cx}" cy="158" r="12" {f._cls(None, "muted")} stroke-width="1.8"/>')
            for k, (dx, dy) in enumerate([(0, -1), (0.7, -0.7), (1, 0), (0.7, 0.7), (0, 1), (-0.7, 0.7), (-1, 0), (-0.7, -0.7)]):
                f.add(f.line(cx + dx * 17, 158 + dy * 17, cx + dx * 22, 158 + dy * 22, "muted", 1.8))
        # Two posts and a bar: across the way, or lifted.
        f.add(f.line(cx - 26, 222, cx - 26, 264, "ink", 2.4), f.line(cx + 26, 222, cx + 26, 264, "ink", 2.4))
        if on:
            f.add(f.line(cx - 26, 240, cx - 44, 204, "part", 3.4), f.arrow(cx, 194, cx, 296, "part"))
            box = f.system(x + 8, 300, w - 16, 50, "runs", weight=600)
        else:
            f.add(f.line(cx - 26, 240, cx + 26, 240, "stop", 3.4), f.line(cx, 194, cx, 226, "muted", 1.8, True))
            box = f.box(x + 8, 300, w - 16, 50, "skipped", None, None, "mono", dashed=True, tone="muted", weight=None)
        f.add(box)
        col = f.rect(x, 116, w, 250)
        f.add(f.light(col, i * 1.5, i * 1.5 + 1.5, "part" if on else "stop"))
    return f


def states():
    f = Figure("11_states", "One screen at a time, and the moment between",
               "You ask for the next state. The switch itself happens in StateTransition, once.",
               "Three states of an arcade cabinet, Attract, Playing and GameOver, joined by arrows. Below, one frame: "
               "PreUpdate, then StateTransition running OnExit, OnTransition and OnEnter in that order, then Update.",
               seconds=9)
    xs = (40, 370, 700)
    names = ("Screen::Attract", "Screen::Playing", "Screen::GameOver")
    boxes = [f.system(x, 108, 220, 56, name) for x, name in zip(xs, names)]
    f.add(*boxes)
    f.add(f.arrow(boxes[0].right + 6, 126, boxes[1].left - 6, 126, "second", "a coin"),
          f.arrow(boxes[1].right + 6, 126, boxes[2].left - 6, 126, "second", "last life"),
          f.arrow(boxes[2].left - 6, 148, boxes[1].right + 6, 148, "second", "rematch", label_dy=20))
    f.add(f.code(40, 208, "next.set(Screen::Playing);"), f.text(310, 208, "files the request in NextState<Screen>", 15, "muted"))
    pre = f.box(40, 262, 118, 76, "PreUpdate", font="mono", weight=None)
    upd = f.box(820, 262, 100, 76, "Update", "in_state(..)", font="mono", weight=None)
    frame = f.frame(186, 240, 606, 118, "StateTransition", "mono", color="part-t")
    f.add(pre, frame, upd)
    inner = [f.system(206 + i * 200, 262, 166, 76, name, sub, subfont="mono") for i, (name, sub) in
             enumerate([("OnExit", "Attract"), ("OnTransition", "both"), ("OnEnter", "Playing")])]
    for a, b in zip([pre, *inner], [*inner, upd]):
        f.add(f.arrow(a.right + 5, 300, b.left - 5, 300, "ink"))
    f.add(*inner)
    f.add(f.light(boxes[0], 0, 3.6), f.light(boxes[1], 5.4, 8.6), f.light(pre, 1.6, 2.8))
    for i, b in enumerate(inner):
        f.add(f.light(b, 2.6 + i * 1.2, 4 + i * 1.2))
    f.add(f.light(upd, 6.2, 8.4))
    f.add(f.token(f.dot(boxes[0].right + 6, 126, "second", 7), [(3.8, 0, 0), (5.2, 98, 0)]))
    return f


def time():
    f = Figure("12_time", "Frames wander, fixed steps do not",
               "FixedUpdate runs as often as whole steps have piled up: in one frame never, in another twice.",
               "One second of game time with seven frames of different length. Whenever a frame runs, FixedUpdate "
               "catches up in steps of 125 milliseconds, so it runs 0, 1 or 2 times. A repeating timer of 250 "
               "milliseconds fills and starts over, and just_finished is true in the first frame after each wrap.",
               code="Time::<Fixed>::from_hz(8.0)", seconds=9)
    x0, k = 190, 0.73
    at = lambda ms: x0 + ms * k
    ends = [100, 160, 400, 480, 700, 750, 1000]
    f.add(f.text(40, 138, "Update", 16, "ink", "mono", 600), f.text(40, 159, "once a frame", 15, "muted"),
          f.text(40, 226, "FixedUpdate", 16, "ink", "mono", 600), f.text(40, 247, "every 125 ms", 15, "muted"),
          f.text(40, 316, "Timer", 16, "ink", "mono", 600), f.text(40, 337, "250 ms, repeats", 15, "muted"))
    for i in range(9):
        f.add(f.line(at(i * 125), 190, at(i * 125), 256, "rule", 1.5, True))
    f.add(f.line(x0, 142, at(1000), 142, "muted"), f.line(x0, 226, at(1000), 226, "rule"))
    start, done, fired = 0, 0, 0
    for i, end in enumerate(ends):
        delta, steps, wraps = end - start, end // 125 - done, end // 250 - fired
        x = at(end)
        f.add(f.rect(x - 7, 128, 14, 28, fill="part", stroke=None, r=2))
        f.add(f.text((at(start) + x) / 2 - (0 if start else 3), 122, f"{delta}" + (" ms" if delta > 90 else ""), 15, "muted", anchor="middle"))
        for s in range(steps):
            f.add(f.dot(x, 226 + (s - (steps - 1) / 2) * 18, "second", 7))
        if not steps:
            f.add(f.rect(x - 4, 222, 8, 8, fill="paper", stroke="muted", r=4))
        f.add(f.text(x, 273, f"x{steps}", 15, "ink" if steps else "muted", "mono", anchor="middle"))
        if wraps:
            f.add(f.tick(x, 362, "part"))
        start, done, fired = end, end // 125, end // 250
    saw = []
    for i in range(4):
        saw += [(at(i * 250), 340), (at(i * 250 + 250), 290)]
    f.add(f.path(saw + [(at(1000), 340)], None, 0, True, "part", 0.18), f.path(saw + [(at(1000), 340)], "part", 2))
    f.add(f.text(40, 367, "just_finished()", 15, "muted", "mono"))
    f.add(f.playhead([x0, at(1000)], 106, 352, [0, 8.2], "stop", "linear"))
    return f


def messages():
    f = Figure("13_messages", "One queue, and a bookmark for each reader",
               "Reading moves your own bookmark, not the queue. Bevy drops what is two frames old.",
               "A queue of five letters in frame 3. Letter A was written in frame 1 and has been dropped. count_mail "
               "has read to the end. file_mail did not run for a while: it missed A and will read B, C, D and E next.",
               seconds=9)
    x0, cw, y = 150, 118, 136
    letters = "ABCDE"
    f.add(f.brace_label(x0, x0 + cw, y - 12, "frame 1"), f.brace_label(x0 + cw + 4, x0 + 3 * cw - 4, y - 12, "frame 2"),
          f.brace_label(x0 + 3 * cw + 4, x0 + 5 * cw, y - 12, "frame 3: now"))
    cells = []
    for i, letter in enumerate(letters):
        c = f.box(x0 + i * cw, y, cw, 58, letter, None, None if i == 0 else "part", "mono", 20, dashed=i == 0,
                  tone="muted" if i == 0 else "ink")
        cells.append(c)
    f.add(*cells)
    f.add(f.text(40, y + 26, "dropped", 15, "stop-t", "sans", 600), f.text(40, y + 45, "in First", 15, "muted"))
    writer = f.system(796, y - 1, 124, 60, "post_letters", size=15)
    f.add(writer, f.arrow(writer.left - 4, y + 29, x0 + 5 * cw + 8, y + 29, "second"))
    for boundary, name, says, tone in ((1, "file_mail", "B, C, D, E are new to it, A is lost", "stop-t"),
                                       (5, "count_mail", "nothing new until the next letter", "muted")):
        x = x0 + boundary * cw
        x = x - (0 if boundary == 1 else 2)
        f.add(f'<path d="M{x},{y + 64} l9,15 h-18 z" {f._cls("second")}/>')
        box = f.system(x - 130, 272, 260, 60, name, "MessageReader<Letter>", subfont="mono")
        f.add(f.line(x, y + 78, x, 268, "second", 2), box)
        f.add(f.text(x, 358, says, 15, tone, anchor="middle"))
        if boundary == 1:
            f.add(f.light(box, 0.2, 5.2))
        else:
            f.add(f.light(box, 5.6, 8.4))
    f.add(f.text(x0 + cw + 14, 240, "bookmark", 15, "second-t"), f.text(x0 + 5 * cw - 16, 240, "bookmark", 15, "second-t", anchor="end"))
    for i in range(1, 5):
        f.add(f.light(cells[i], i * 1.1 - 0.4, i * 1.1 + 0.9, "second"))
    return f


def observers():
    f = Figure("14_observers", "An answer on the spot, then on to the parent",
               "Observers run the moment the event is triggered. A propagating event then visits each parent.",
               "A Strike with damage 30 is triggered on a cloak. The cloak's observer absorbs 3, the plate's absorbs "
               "20, and the knight at the root of the ChildOf chain feels the remaining 7.", seconds=8)
    f.add(f.code(40, 108, "commands.trigger(Strike { entity: cloak, damage: 30 });"))
    stops = [("cloak", "Armour(3)", "absorb", "30 - 3 = 27", 30), ("plate", "Armour(20)", "absorb", "27 - 20 = 7", 27),
             ("knight", "health: 100", "feel_pain", "100 - 7 = 93", 7)]
    f.add(f.arrow(150, 118, 150, 162, "stop"))
    for i, (name, data, observer, sum_, damage) in enumerate(stops):
        x = 40 + i * 330
        entity = f.box(x, 166, 220, 60, name, data, "second", subfont="mono")
        obs = f.system(x, 290, 220, 68, observer, sum_, subfont="mono")
        f.add(entity, obs, f.arrow(x + 110, 230, x + 110, 286, "part"),
              f.text(x + 98, 264, "runs now", 15, "part-t", anchor="end"))
        if i < 2:
            f.add(f.arrow(x + 226, 196, x + 324, 196, "stop", "ChildOf", font="mono"))
            f.add(f.text(x + 275, 222, f"damage {(27, 7)[i]}", 15, "muted", anchor="middle"))
        t = i * 2.6
        f.add(f.light(entity, t, t + 1.1, "stop"), f.light(obs, t + 0.8, t + 2.4))
        if i < 2:
            f.add(f.token(f.dot(x + 226, 196, "stop", 7), [(t + 1.8, 0, 0), (t + 2.6, 94, 0)], 0.2))
    return f


def change_detection():
    f = Figure("15_change_detection", "Only what was written since I last looked",
               "A write sets the flag, even with an equal value. Each system compares with its own last run.",
               "Three paintings over four frames. In frame 1 all are new, so all count as changed. In frame 2 one is "
               "written and inspect sees one. In frame 3 nothing matches. In frame 4 a write with the same value matches.",
               code="Query<&Name, Changed<Tilt>>", seconds=8)
    names = ["The Storm", "The Calm", "The Ferry"]
    values = [[0, 3, 3, 3], [0, 0, 0, 0], [0, 0, 0, 0]]
    lit = {(0, 0), (1, 0), (2, 0), (0, 1), (1, 3)}
    x0, cw, gap = 190, 172, 14
    f.add(f.text(40, 96, "Tilt of", 15, "muted"))
    for r, name in enumerate(names):
        f.add(f.text(40, 136 + r * 46, name, 16, "ink", weight=600))
    f.add(f.text(40, 306, "inspect", 16, "ink", "mono", 600), f.text(40, 327, "what it finds", 15, "muted"))
    found = ["all three", "The Storm", "nothing", "The Calm"]
    notes = ["added counts as changed", "one write, one match", "seen once, not again", "same value, still a write"]
    for c in range(4):
        x = x0 + c * (cw + gap)
        f.add(f.text(x + cw / 2, 96, f"frame {c + 1}", 15, "muted", anchor="middle"))
        for r in range(3):
            on = (r, c) in lit
            cell = f.box(x, 110 + r * 46, cw, 40, f"Tilt({values[r][c]})", None, "second" if on else None, "mono",
                         weight=600 if on else None)
            f.add(cell)
            if on:
                f.add(f.light(cell, c * 2, c * 2 + 1.4, "second"))
        got = found[c]
        box = f.system(x, 280, cw, 56, got) if got != "nothing" else f.box(x, 280, cw, 56, got, dashed=True, tone="muted", font="mono", weight=None)
        f.add(f.arrow(x + cw / 2, 248, x + cw / 2, 277, "part" if got != "nothing" else "muted", dashed=got == "nothing"), box,
              f.text(x + cw / 2, 360, notes[c], 15, "muted", anchor="middle"))
        f.add(f.light(box, c * 2 + 0.7, min(c * 2 + 2, 7.7)))
    return f


def relationships():
    f = Figure("16_relationships", "You write one side, Bevy keeps the other",
               "ChildOf sits on the child and is the truth. Children on the parent is derived from it.",
               "A castle with two children. Each child holds ChildOf(castle), and the castle's Children list is "
               "filled in to match. Despawning a target takes its sources along only with linked_spawn.", seconds=8)
    castle = f.box(130, 96, 290, 66, "castle", "Children: [keep, stable]", "second", subfont="mono")
    keep = f.system(40, 290, 210, 66, "keep", "ChildOf(castle)", subfont="mono")
    stable = f.system(300, 290, 210, 66, "stable", "ChildOf(castle)", subfont="mono")
    f.add(castle, keep, stable)
    f.add(f.arrow(162, 284, 162, 168, "part", width=2.4), f.arrow(388, 284, 388, 168, "part", width=2.4),
          f.arrow(206, 168, 206, 284, "second", flow=True), f.arrow(344, 168, 344, 284, "second", flow=True))
    f.add(f.text(150, 232, "you insert this", 15, "part-t", anchor="end"), f.text(275, 222, "Bevy fills", 15, "second-t", anchor="middle"),
          f.text(275, 242, "in the list", 15, "second-t", anchor="middle"))
    f.add(f.line(556, 96, 556, 356, "rule"))
    f.add(f.text(590, 108, "when the target is despawned", 15, "muted"))
    for i, (title, code, left, right, sub) in enumerate([
            ("sources go too", "linked_spawn", "castle", "keep", "despawned"),
            ("sources stay", "the default", "king", "knight", "SwornTo removed")]):
        y = 124 + i * 124
        f.add(f.text(590, y + 22, title, 16, "ink", weight=600), f.text(920, y + 22, code, 15, "muted", "mono" if i == 0 else "sans", anchor="end"))
        a = f.box(590, y + 36, 100, 60, left, None, dashed=True, tone="muted")
        b = f.box(750, y + 36, 170, 60, right, sub, None if i == 0 else "part", dashed=i == 0, tone="muted" if i == 0 else "ink")
        f.add(a, b, f.arrow(b.left - 6, a.my, a.right + 6, a.my, "stop" if i == 0 else "muted", dashed=True))
        f.add(f.light(a, 4 + i * 1.8, 5.8 + i * 1.8, "stop"), f.light(b, 4.5 + i * 1.8, 6 + i * 1.8, "stop" if i == 0 else "part"))
    f.add(f.light(keep, 0, 1.8), f.light(stable, 0.4, 2.2), f.light(castle, 1.8, 3.8, "second"))
    return f


def lifecycle():
    f = Figure("17_lifecycle", "Hooks keep the catalogue honest",
               "An immutable component changes only by being replaced, so its hooks never miss a change.",
               "Replacing ShelfMark X with Y on a book runs on_discard, which pulls card X from the catalogue while the "
               "old value is still readable, then on_insert, which files card Y. Below, which hooks run for an insert, "
               "a replacement and a removal.", seconds=9)
    f.add(f.code(40, 104, 'commands.entity(book).insert(ShelfMark("Y"));'))
    a = f.system(40, 124, 230, 66, "on_discard", "old value still there")
    v = f.box(365, 124, 230, 66, 'ShelfMark("Y")', 'was "X"', "second", "mono")
    b = f.system(690, 124, 230, 66, "on_insert", "new value in place")
    f.add(a, v, b, f.arrow(a.right + 6, 157, v.left - 6, 157), f.arrow(v.right + 6, 157, b.left - 6, 157))
    c1 = f.box(40, 238, 230, 38, 'card "X"', None, None, "mono", dashed=True, tone="muted", weight=None)
    c2 = f.box(690, 238, 230, 38, 'card "Y" -> book', None, "part", "mono", weight=None)
    f.add(c1, c2, f.arrow(155, 194, 155, 234, "stop", "pulled", label_dx=36, label_dy=5),
          f.arrow(805, 194, 805, 234, "part", "filed", label_dx=30, label_dy=5))
    f.add(f.text(480, 254, "Catalogue: HashMap<String, Entity>", 15, "ink", "mono", None, "middle"),
          f.text(480, 274, "in step at every moment", 15, "muted", anchor="middle"))
    rows = [("first insert", "on_add", "on_insert"), ("insert over a value", "on_discard", "on_insert"),
            ("remove, despawn", "on_discard", "on_remove")]
    f.add(f.line(40, 296, 920, 296))
    for i, (when, h1, h2) in enumerate(rows):
        x = 40 + i * 303
        f.add(f.text(x, 326, when, 15, "muted"))
        c = f.chip(x, 338, h1, "part")
        d = f.chip(c.right + 32, 338, h2, "part")
        f.add(c, d, f.arrow(c.right + 4, c.my, d.left - 4, c.my, "ink"))
    f.add(f.light(a, 0, 2.4), f.light(c1, 1, 3, "stop"), f.light(v, 2.8, 5, "second"), f.light(b, 4.8, 7.6), f.light(c2, 5.8, 8.2))
    return f


def sokoban():
    f = Figure("18_puzzle_sokoban", "Look two squares ahead",
               "First ask about both squares, then move. A refused push moves nothing at all.",
               "Three small warehouses. In the first the square beyond the crate is free, so keeper and crate move. In "
               "the second another crate is behind it and nothing moves. In the third every goal has a crate and "
               "Solved is triggered.", code="Move::Right", seconds=6)
    boards = [("the way is clear", ["######", "#    #", "#@$ .#", "#    #", "######"]),
              ("a second crate is in the way", ["######", "#    #", "#@$$.#", "#    #", "######"]),
              ("a crate on every goal", ["######", "#    #", "#  @*#", "#    #", "######"])]
    c = 40
    for b, (title, level) in enumerate(boards):
        ox, oy = 40 + b * 320, 110
        f.add(f.text(ox + 120, 98, title, 15, "muted", anchor="middle"), f.rect(ox, oy, 240, 200, r=0))
        moving = []
        for r, row in enumerate(level):
            for q, ch in enumerate(row):
                x, y = ox + q * c, oy + r * c
                if ch == "#":
                    f.add(f.rect(x, y, c, c, fill="rule", stroke="paper", width=1, r=0))
                else:
                    f.add(f.rect(x, y, c, c, fill=None, stroke="rule", width=1, r=0))
                if ch in ".*":
                    f.add(f.dot(x + 20, y + 20, "second", 6))
                if ch in "$*":
                    crate = f.rect(x + 6, y + 6, 28, 28, fill="paper", stroke="part", width=2, r=2, wash=("part", 0.5)) + \
                        f.path([(x + 6, y + 6), (x + 34, y + 34)], "part", 1.6) + f.path([(x + 34, y + 6), (x + 6, y + 34)], "part", 1.6)
                    moving.append((q, crate))
                    if ch == "*":
                        crate += f.dot(x + 20, y + 20, "second", 6)
                        moving[-1] = (q, crate)
                if ch == "@":
                    keeper = f'<circle cx="{x + 20}" cy="{y + 14}" r="6.5" {f._cls("ink")}/><path d="M{x + 9},{y + 34} a11,12 0 0 1 22,0 z" {f._cls("ink")}/>'
                    moving.append((q, keeper))
        if b == 0:
            for q, svg in moving:
                f.add(f.animate(svg, [(p, f"transform:translate({d}px,0px)") for p, d in
                                      ((0, 0), (30, 0), (45, 40), (85, 40), (97, 0), (100, 0))], "transform:translate(0px,0px)"))
        else:
            f.add(*[svg for _, svg in moving])
        if b < 2:
            for q, name in ((2, "target"), (3, "beyond")):
                f.add(f.rect(ox + q * c + 1, oy + 2 * c + 1, c - 2, c - 2, fill=None, stroke="stop" if b and q == 3 else "second", width=2.6, r=2))
                cx = ox + q * c + 20
                f.add(f.arrow(cx + (-26 if q == 2 else 26), oy + 212, cx + (0 if q == 2 else 0), oy + 3 * c + 4, "second"))
                f.add(f.text(cx + (-26 if q == 2 else 26), oy + 228, name, 15, "second-t", "mono", None, "middle"))
        verdict = ["both move one square", "nobody moves", "trigger(Solved { .. })"][b]
        f.add(f.text(ox + 120, 362, verdict, 15 if b == 2 else 16, "ink", "mono" if b == 2 else "sans", 600, "middle"))
    return f


FIGURES = {
    "10_run_conditions": run_conditions, "11_states": states, "12_time": time, "13_messages": messages,
    "14_observers": observers, "15_change_detection": change_detection, "16_relationships": relationships,
    "17_lifecycle": lifecycle, "18_puzzle_sokoban": sokoban,
}
