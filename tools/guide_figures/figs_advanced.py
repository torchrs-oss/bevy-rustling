"""Part IV, Advanced ECS: chapters 29 to 36."""
from .lib import Figure, text_w


def system_params():
    f = Figure("29_system_params", "Many tools, one handle",
               "A struct that derives SystemParam is a parameter itself, and it can have methods.",
               "A query and two resources are folded into the struct Toolbelt, which two systems take as their "
               "parameter. Below, three systems are piped together and count as one.", seconds=9)
    params = [f.box(40, 96 + i * 58, 234, 46, name, None, "second", "mono", weight=None) for i, name in
              enumerate(["Query<&mut Wobbly>", "ResMut<Screws>", "ResMut<JobsDone>"])]
    belt = f.box(366, 96, 226, 162, None, None, "part")
    f.add(*params, belt, f.text(479, 130, "Toolbelt<'w, 's>", 17, "ink", "mono", 600, "middle"),
          f.text(479, 160, "#[derive(SystemParam)]", 15, "soft", "mono", None, "middle"), f.line(382, 178, 576, 178, "rule"),
          f.text(479, 208, "belt.fix(chair)", 15, "ink", "mono", None, "middle"), f.text(479, 232, "the rules live here", 15, "soft", anchor="middle"))
    ends = [f.system(686, 110 + i * 78, 234, 58, name, "mut belt: Toolbelt", subfont="mono") for i, name in enumerate(["fix_chairs", "fix_doors"])]
    f.add(*ends)
    for i, p in enumerate(params):
        f.add(f.arrow(p.right + 6, p.my, belt.left - 6, (p.my, belt.my, p.my)[i], "second"))
        f.add(f.light(p, i * 0.8, i * 0.8 + 1.6, "second"))
    for i, e in enumerate(ends):
        f.add(f.arrow(belt.right + 6, e.my, e.left - 6, e.my, "part"), f.light(e, 3.8 + i * 0.6, 5.6 + i * 0.6))
    f.add(f.light(belt, 2.2, 4.4))
    f.add(f.line(40, 280, 920, 280))
    f.add(f.text(40, 316, "piped:", 16, weight=600), f.text(40, 337, "one system", 15, "muted"))
    names = [("read_note", 170), ("saw_planks", 170), ("stack_planks", 170)]
    x, last = 170, None
    for i, (name, w) in enumerate(names):
        b = f.system(x, 304, w, 46, name)
        f.add(b, f.light(b, 5.8 + i * 1, 7 + i * 1 if i < 2 else 8.6))
        if last:
            f.add(f.arrow(last.right + 5, 327, b.left - 5, 327, "second", "In<u32>", font="mono", width=2.2))
        last, x = b, x + w + 120
    f.add(f.text(400, 348, ".map(..)", 15, "muted", "mono", None, "middle"))
    return f


def one_shot():
    f = Figure("30_one_shot", "A system you keep, and run when needed",
               "Register once, keep the SystemId, run it on demand. An Err goes where you send it.",
               "A button entity holds a SystemId in its OnPress component. Pressing it runs the system vend with the "
               "button as input. Ok fills the tray. Err becomes a BevyError whose severity decides what the handler does.", seconds=8)
    button = f.box(40, 104, 220, 66, "a button", "OnPress(SystemId)", "second", subfont="mono")
    vend = f.system(385, 104, 240, 66, "vend", "In(button): In<Entity>", subfont="mono")
    ok = f.box(720, 104, 200, 66, "Ok(())", "a can in the tray", "second", "mono")
    err = f.box(385, 220, 240, 60, "Err(BevyError)", '"sold out"', "stop", "mono", subfont="mono")
    handler = f.system(720, 220, 200, 60, "service_handler", "one for the whole app")
    f.add(button, vend, ok, err, handler)
    f.add(f.arrow(button.right + 6, 137, vend.left - 6, 137, "second", "run it, once", width=2.4), f.arrow(vend.right + 6, 137, ok.left - 6, 137, "second"),
          f.arrow(505, 174, 505, 216, "stop"), f.arrow(err.right + 6, 250, handler.left - 6, 250, "stop", "with a ?"))
    f.add(f.text(40, 208, "world.run_system_with(", 15, "ink", "mono"), f.text(40, 230, "    callback, button)??;", 15, "ink", "mono"),
          f.text(40, 258, "until then, vend never runs", 15, "muted"))
    names = ["Ignore", "Trace", "Debug", "Info", "Warning", "Error", "Panic"]
    x, chips = 176, []
    f.add(f.text(40, 356, "Severity", 16, "ink", "mono", 600))
    for i, name in enumerate(names):
        c = f.chip(x, 338, name, "rule" if i < 4 else "part" if i < 6 else "stop", size=16)
        chips.append(c)
        x = c.right + 22
        f.add(c)
    f.add(f.brace_label(chips[0].left, chips[3].right, 326, "nothing"), f.brace_label(chips[4].left, chips[5].right, 326, "a line in the log"),
          f.brace_label(chips[6].left - 8, chips[6].right + 8, 326, "stop"))
    f.add(f.light(button, 0, 1.6, "second"), f.light(vend, 1.8, 3.6), f.light(ok, 3.2, 4.8, "second"), f.light(err, 4.6, 6.2, "stop"),
          f.light(handler, 5.8, 7.4), f.light(chips[4], 6.2, 7.6))
    f.add(f.token(f.dot(button.right + 6, 137, "second", 7), [(1, 0, 0), (1.9, 104, 0)], 0.2))
    return f


def world_access():
    f = Figure("31_world_access", "Everyone off the stage",
               "A system that takes &mut World can reach everything. While it runs, nothing else can.",
               "Three worker threads over time. Ordinary systems run side by side. Then change_scene, which takes the "
               "whole World, runs alone across all three lanes. After it the others run in parallel again.", seconds=9)
    x0 = 150
    for i in range(3):
        y = 104 + i * 66
        f.add(f.text(40, y + 30, f"thread {i + 1}", 16, "ink", weight=600), f.line(x0, y + 25, 920, y + 25, "rule", 1.5, True))
    first = [(160, "dim_lights"), (116, "tune_up"), (188, "sell_tickets")]
    before = [f.system(x0 + 4, 104 + i * 66, w, 50, name, weight=None) for i, (w, name) in enumerate(first)]
    big = f.box(374, 96, 260, 198, None, None, "stop")
    after = [f.system(664, 104, 170, 50, "raise_lights", weight=None), f.system(664, 170, 246, 50, "sing", weight=None),
             f.system(664, 236, 130, 50, "applaud", weight=None)]
    f.add(*before, big, *after)
    f.add(f.text(504, 172, "change_scene", 18, "ink", "mono", 600, "middle"), f.text(504, 200, "world: &mut World", 16, "ink", "mono", None, "middle"),
          f.text(504, 226, "an exclusive system", 15, "soft", anchor="middle"))
    f.add(f.arrow(x0, 312, 920, 312, "muted"), f.text(40, 317, "time", 15, "muted"))
    x = x0
    for label in ("world.spawn(..)", "world.query::<..>()", "world.resource_mut::<..>()"):
        c = f.chip(x, 334, label, "stop", size=15)
        f.add(c)
        x = c.right + 18
    f.add(f.text(40, 352, "inside:", 15, "muted"))
    for b in before:
        f.add(f.light(b, 0, 2.6))
    f.add(f.light(big, 2.8, 5.6, "stop"))
    for b in after:
        f.add(f.light(b, 5.8, 8.6))
    return f


def dynamic():
    f = Figure("32_dynamic", "A query for a wish you hear at noon",
               "At run time a component is a number. Queries can be built from numbers, too.",
               "A QueryBuilder is given component ids: scales required, fur excluded, wings or fins required. In a table "
               "of four specimens, newt and dragon match, bat and otter do not. Below, a component with no Rust type is registered.",
               seconds=8)
    code = f.code_panel(40, 92, 320, ["builder.with_id(scales);", "builder.without_id(fur);", "builder.or(|any| {", "    any.with_id(wings);",
                                      "    any.with_id(fins);", "});", "let wish = builder.build();"])
    f.add(code)
    rows = [["newt", True, None, None, True], ["bat", None, True, True, None], ["dragon", True, None, True, None], ["otter", None, True, None, True]]
    f.add(f.text(449, 104, "ComponentId", 15, "muted", "mono", None, "middle"))
    table = f.table(396, 110, ["Specimen", "Scales", "Fur", "Wings", "Fins"], rows, [106, 88, 88, 88, 88], rh=37)
    for c, number in enumerate((41, 42, 43, 44), 1):
        f.add(f.text(table.cell(0, c).mx, 104, str(number), 16, "part-t", "mono", 600, "middle"))
    f.add(table)
    for r, good in enumerate((True, False, True, False)):
        row = table.row(r)
        f.add(f.tick(890, row.my) if good else f.cross(890, row.my), f.light(row, r * 1.3, r * 1.3 + 1.3, "part" if good else "stop"))
    f.add(f.line(40, 310, 920, 310))
    a = f.box(40, 324, 200, 44, '"Moonglow"', None, "second", "mono", weight=None)
    b = f.box(720, 324, 200, 44, "ComponentId 45", None, "part", "mono", size=15)
    f.add(a, b, f.text(480, 340, "world.register_component_with_descriptor(..)", 15, "ink", "mono", None, "middle"),
          f.arrow(a.right + 8, 354, b.left - 8, 354, "second", width=2.2))
    f.add(f.light(a, 5, 6.4, "second"), f.light(b, 6.2, 7.7))
    return f


def performance():
    f = Figure("33_performance", "Where an ant's data lives",
               "Keep in tables what you read all the time, in sparse sets what comes and goes.",
               "Left, Carrying as a table column: picking up a crumb copies the ant's whole row into another table. Middle, "
               "Carrying in a sparse set: the row stays and only an entry is added. Below, par_iter_mut splits a query into "
               "batches for several threads.", seconds=8)

    def mini(x, y, heads, rows, widths, special=None):
        out, at = "", x
        for c, (head, w) in enumerate(zip(heads, widths)):
            out += f.text(at + w / 2, y - 7, head, 15, "muted", "mono", None, "middle")
            for r, name in enumerate(rows):
                top = y + r * 26
                out += f.rect(at, top, w, 26, stroke="rule", r=0, wash=("part", 0.3) if name == special else None)
                out += f.text(at + w / 2, top + 18.5, name, 15, "ink", "mono", None, "middle") if c == 0 else \
                    f.tick(at + w / 2, top + 13) if head == "Carrying" else \
                    f.line(at + w / 2 - 14, top + 13, at + w / 2 + 14, top + 13, "muted", 2)
            at += w
        return out + f.rect(x, y, at - x, 26 * len(rows), fill=None)
    f.add(f.text(40, 100, "a table column: the default", 16, weight=600), f.text(530, 100, 'storage = "SparseSet"', 16, "ink", "mono", 600))
    f.add(mini(40, 142, ["Entity", "Position"], ["ant 1", "ant 2", "ant 4"], [70, 84]),
          mini(262, 142, ["Entity", "Position", "Carrying"], ["ant 5", "ant 3"], [70, 84, 84], "ant 3"))
    f.add(f.rect(40, 220, 70, 26, fill=None, stroke="muted", dashed=True, r=0), f.rect(110, 220, 84, 26, fill=None, stroke="muted", dashed=True, r=0),
          f.text(75, 238.5, "ant 3", 15, "muted", "mono", None, "middle"))
    f.add(f.arrow(200, 233, 297, 200, "stop", elbow="hv", width=2.2), f.text(316, 238, "the whole row moves", 15, "stop-t"))
    f.add(mini(530, 142, ["Entity", "Position"], ["ant 1", "ant 2", "ant 3", "ant 4"], [70, 84], "ant 3"))
    f.add(f.text(810, 135, "Carrying", 15, "muted", "mono", None, "middle"))
    entry = f.box(760, 194, 100, 26, "ant 3", None, "second", "mono", size=15, weight=None)
    f.add(entry, f.arrow(690, 207, 754, 207, "second", width=2.2), f.text(740, 242, "one entry, no copies", 15, "second-t"))
    f.add(f.light(f.rect(40, 220, 154, 26), 0, 1.4, "stop"), f.light(f.rect(262, 168, 238, 26), 1.2, 2.8),
          f.light(f.rect(530, 194, 154, 26), 2.8, 4.2), f.light(entry, 3.2, 4.8, "second"))
    f.add(f.line(40, 268, 920, 268))
    f.add(f.text(40, 304, "par_iter_mut()", 16, "ink", "mono", 600), f.text(40, 325, "a query in batches", 15, "muted"))
    for b in range(4):
        x = 218 + b * 178
        for k in range(6):
            f.add(f.rect(x + k * 28, 288, 28, 24, stroke="part", r=0, wash=("part", 0.2)))
        t = f.box(x, 334, 168, 32, f"thread {b + 1}", None, None, size=15, weight=None)
        f.add(f.arrow(x + 84, 314, x + 84, 332, "part"), t)
        f.add(f.light(f.rect(x, 288, 168, 24), 5, 6.6), f.light(t, 5.6, 7.6))
    return f


def schedules():
    f = Figure("34_schedules", "Turns do not care about frames",
               "A schedule is a list of systems with a name. Put yours on the frame's list, or run it yourself.",
               "The schedules of one frame in order, with a custom one, Referee, inserted after Update. Inside Update an "
               "exclusive system runs the schedule Turn four times, each time all three systems in order.", seconds=8)
    names = ["First", "PreUpdate", "RunFixedMainLoop", "Update", "Referee", "SpawnScene", "PostUpdate", "Last"]
    widths = [text_w(n_, 15, "mono", 600) + 17 for n_ in names]
    gap = (880 - sum(widths)) / 7
    x, boxes = 40, []
    for name, w in zip(names, widths):
        b = f.box(x, 92, w, 42, name, None, "part" if name == "Update" else "second" if name == "Referee" else None, "mono", size=15,
                  weight=600 if name in ("Update", "Referee") else None)
        if boxes:
            f.add(f.line(boxes[-1].right, 113, x, 113, "ink", 1.8))
        boxes.append(b)
        f.add(b)
        x += w + gap
    upd, ref = boxes[3], boxes[4]
    f.add(f.text(ref.left, 156, "yours: order.insert_after(Update, Referee)", 15, "second-t"))
    f.add(f.path([(upd.left, 134), (40, 192), (40, 368), (920, 368), (920, 192), (upd.right, 134)], None, 0, True, "part", 0.07))
    f.add(f.text(58, 210, "run_table(world: &mut World)", 15, "ink", "mono", 600), f.text(902, 210, "world.run_schedule(Turn)", 15, "muted", "mono", None, "end"))
    who = ["your roll", "clockwork", "clockwork", "clockwork"]
    for t in range(4):
        x = 58 + t * 214
        f.add(f.rect(x, 222, 202, 136, fill="paper", stroke="rule"), f.text(x + 12, 243, "Turn", 15, "part-t", "mono", 600),
              f.text(x + 190, 243, who[t], 15, "muted", anchor="end"))
        for i, name in enumerate(("move_goose", "check_winner", "pass_the_die")):
            b = f.system(x + 12, 252 + i * 34, 178, 28, name, size=15, weight=None)
            f.add(b, f.light(b, 0.6 + t * 1.6 + i * 0.45, 0.6 + t * 1.6 + i * 0.45 + 0.7))
    return f


def render_world():
    f = Figure("35_render_world", "A second world, filled each frame",
               "Extraction copies what the picture needs. The renderer then works without touching the game.",
               "The main world on the left and a sub-app's world on the right. Two puppets have partner entities over there, "
               "linked by SubEntity and MainEntity, and their Pose is copied in ExtractSchedule. A third entity stays behind.", seconds=8)
    f.add(f.frame(40, 100, 352, 178, "main world"), f.frame(568, 100, 352, 178, "world of ScreenApp"))
    left = f.table(58, 112, ["Entity", "Pose", "SubEntity"], [["12v0", "Bowing", "70v0"], ["13v0", "Dancing", "71v0"], ["14v0", None, None]],
                   [86, 114, 118], rh=40)
    right = f.table(584, 112, ["Entity", "Pose", "MainEntity"], [["70v0", "Bowing", "12v0"], ["71v0", "Dancing", "13v0"], ["72v0", None, None]],
                    [86, 114, 120], rh=40)
    f.add(left, right)
    for r in range(2):
        y = left.row(r).my
        f.add(f.arrow(398, y, 562, y, "part", flow=True, width=2.4))
        t = 2.2 + r * 0.7
        f.add(f.light(left.cell(r, 1), t - 0.8, t + 1), f.light(right.cell(r, 1), t + 0.6, t + 2.4))
    f.add(f.text(480, 122, "ExtractSchedule", 15, "part-t", "mono", 600, "middle"))
    f.add(f.text(480, 246, "no partner,", 15, "muted", anchor="middle"), f.text(480, 266, "nothing copied", 15, "muted", anchor="middle"))
    f.add(f.text(40, 318, "each frame", 15, "muted"))
    steps = [("Update", "the game moves on", None), ("ExtractSchedule", "copy across", "part"), ("Cast", "the screen is painted", "second")]
    x = 146
    for i, (name, sub, colour) in enumerate(steps):
        b = f.box(x, 306, 230, 60, name, sub, colour, "mono")
        f.add(b, f.light(b, i * 2.4, i * 2.4 + 2.6 if i < 2 else 7.6, colour or "second"))
        if i < 2:
            f.add(f.arrow(b.right + 5, 336, b.right + 37, 336))
        x += 272
    return f


def dungeon():
    f = Figure("36_puzzle_dungeon", "One order, one turn",
               "Nothing moves until the hero does. Then everyone acts, always in the same order.",
               "A small dungeon with a hero, a goblin, a bat and an amulet. An order from the queue runs the schedule Turn: "
               "Phase::Hero, Phase::Monsters, Phase::End. Below, an attack hits the armour first, then its wearer.", seconds=9)
    level = ["########", "#@.....#", "#..##..#", "#.....g#", "#b....*#", "########"]
    c, ox, oy = 40, 40, 96
    f.add(f.rect(ox, oy, 320, 240, r=0))
    actors = []
    for r, row in enumerate(level):
        for q, ch in enumerate(row):
            x, y = ox + q * c, oy + r * c
            f.add(f.rect(x, y, c, c, fill="rule" if ch == "#" else None, stroke="paper" if ch == "#" else "rule", width=1, r=0))
            if ch == "@":
                actors.append(("hero", f'<circle cx="{x + 20}" cy="{y + 13}" r="6.5" {f._cls("ink")}/><path d="M{x + 9},{y + 33} a11,12 0 0 1 22,0 z" {f._cls("ink")}/>'))
            if ch == "g":
                actors.append(("goblin", f.path([(x + 8, y + 10), (x + 14, y + 14), (x + 26, y + 14), (x + 32, y + 10), (x + 28, y + 24), (x + 20, y + 32), (x + 12, y + 24)], None, 0, True, "part")
                               + f.dot(x + 16, y + 20, "paper", 2) + f.dot(x + 24, y + 20, "paper", 2)))
            if ch == "b":
                actors.append(("bat", f.path([(x + dx, y + dy) for dx, dy in ((3, 12), (13, 16), (16, 10), (18, 14), (22, 14), (24, 10), (27, 16),
                                                                      (37, 12), (34, 25), (27, 22), (20, 30), (13, 22), (6, 25))], None, 0, True, "part")))
            if ch == "*":
                f.add(f.path([(x + 20, y + 9), (x + 29, y + 20), (x + 20, y + 31), (x + 11, y + 20)], "second", 2, True, "second", 0.4))
    moves = {"hero": [(1, 0), (2, 0), (3, 0)], "goblin": [(0, -1), (0, -2), (-1, -2)], "bat": [(1, 0), (1, -1), (2, -1)]}
    for who, svg in actors:
        frames, at = [(0, "transform:translate(0px,0px);opacity:1")], (0, 0)
        for t, to in enumerate(moves[who]):
            s = t * 2.8 + (0.5 if who == "hero" else 1.4)
            for sec, (dx, dy) in ((s, at), (s + 0.4, to)):
                frames.append((sec / 9 * 100, f"transform:translate({dx * c}px,{dy * c}px);opacity:1"))
            at = to
        end = f"translate({at[0] * c}px,{at[1] * c}px)"
        frames += [(93, f"transform:{end};opacity:1"), (95.5, f"transform:{end};opacity:0"), (96, "transform:translate(0px,0px);opacity:0"),
                   (100, "transform:translate(0px,0px);opacity:1")]
        f.add(f.animate(svg, frames, "transform:translate(0px,0px);opacity:1"))
    f.add(f.text(40, 362, "hero, bat, goblin, and an amulet to carry out", 15, "muted"))
    f.add(f.text(400, 112, "Orders", 15, "ink", "mono", 600))
    x = 474
    for i, order in enumerate(("Right", "Right", "Right")):
        chip = f.chip(x, 94, order, "second")
        f.add(chip, f.light(chip, i * 2.8, i * 2.8 + 0.9, "second"))
        x = chip.right + 10
    f.add(f.text(x + 6, 112, "one per turn", 15, "muted"))
    f.add(f.frame(400, 142, 520, 118, "Turn", "mono", color="part-t"))
    phases = [("Phase::Hero", ["hero_acts", "pick_up"]), ("Phase::Monsters", ["monsters_act"]), ("Phase::End", ["count_turn", "judge"])]
    for i, (name, systems) in enumerate(phases):
        x = 414 + i * 170
        b = f.box(x, 160, 152, 86, None, None, "part")
        f.add(b, f.text(b.mx, 184, name, 15, "ink", "mono", 600, "middle"))
        for k, s in enumerate(systems):
            f.add(f.text(b.mx, 210 + k * 21, s, 15, "soft", "mono", None, "middle"))
        if i < 2:
            f.add(f.arrow(b.right + 2, 203, b.right + 17, 203))
        for t in range(3):
            f.add(f.light(b, t * 2.8 + i * 0.9, t * 2.8 + i * 0.9 + 0.95))
    chain = [("Attack", "by, on"), ("Hit", "the armour"), ("Hit", "the wearer"), ("Died", "loot")]
    f.add(f.text(400, 290, "a blow, as events", 15, "muted"))
    for i, (name, sub) in enumerate(chain):
        x = 400 + i * 136
        f.add(f.box(x, 304, 112, 58, name, sub, "stop" if i == 3 else "second", "mono"))
        if i < 3:
            f.add(f.arrow(x + 114, 333, x + 134, 333))
    return f


FIGURES = {
    "29_system_params": system_params, "30_one_shot": one_shot, "31_world_access": world_access, "32_dynamic": dynamic,
    "33_performance": performance, "34_schedules": schedules, "35_render_world": render_world, "36_puzzle_dungeon": dungeon,
}
