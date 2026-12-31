"""Part I, Foundations: chapters 00 to 09."""
from .lib import Figure


def intro():
    f = Figure("00_intro", "An app runs systems over a world",
               "The App owns the World and decides which systems run, and when.",
               "An App holds two schedules and a World. Startup runs spawn_hero once, which adds an entity with "
               "Hero and Health(100). Update runs report every frame, and report reads the entity's Health.")
    f.add(f.frame(40, 92, 880, 272, "App"))
    f.add(f.text(68, 134, "Startup", 16, "ink", "mono", 600), f.text(370, 134, "once", 15, "muted", anchor="end"),
          f.text(68, 254, "Update", 16, "ink", "mono", 600), f.text(370, 254, "every frame", 15, "muted", anchor="end"))
    spawn = f.system(68, 146, 302, 56, "spawn_hero", "commands.spawn((Hero, Health(100)))".replace("commands.", ""),
                     subfont="mono")
    report = f.system(68, 266, 302, 56, "report", "Query<&Health, With<Hero>>", subfont="mono")
    world = f.frame(520, 124, 372, 212, "World")
    table = f.table(548, 146, ["Entity", "Hero", "Health"], [["12v0", True, "100"]], [106, 90, 120], rh=48)
    f.add(spawn, report, world, table)
    f.add(f.lines(548, 262, ["entity: an ID", "component: a value on it", "system: a function that uses them"], 16, 24,
                  color="muted"))
    f.add(f.arrow(spawn.right + 8, spawn.my, world.left - 6, spawn.my, "second", "spawns"),
          f.arrow(world.left - 6, report.my, report.right + 8, report.my, "part", "reads"))
    f.add(f.arrow(130, report.bottom + 2, 300, report.bottom + 2, "muted", elbow=("y", 344), head=False))
    f.add(f.path([(124, 332), (130, 324), (136, 332)], "muted", 1.8))
    f.add(f.light(spawn, 0, 2), f.light(table.row(0), 1.6, 3.4, "second"),
          f.light(report, 3.4, 5), f.light(report, 5.4, 7))
    return f


def components():
    f = Figure("01_components", "An ID, and the data you attach to it",
               "What an entity is depends on which columns have a value in its row.",
               "A table with one row per bee and one column per component type. Spawning a tuple of components fills "
               "a row. Below, an entity ID stops matching after its bee is despawned and the slot is reused.",
               seconds=9)
    code = f.code_panel(40, 96, 300, ["let bea = world.spawn((", '    Name::new("Bea"),', "    Worker,",
                                      "    Nectar(5),", ")).id();"])
    table = f.table(392, 88, ["Entity", "Name", "Queen", "Worker", "Nectar"],
                    [["12v0", "Bea", None, True, "5"], ["13v0", "Una", True, None, None], ["14v0", "Bo", None, True, "3"]],
                    [98, 110, 100, 110, 110], rh=39)
    f.add(code, table)
    f.add(f.arrow(code.right + 6, table.cell(0, 0).my, table.left - 6, table.cell(0, 0).my, "second"))
    y = 290
    f.add(f.line(40, 266, 920, 266))
    steps = [("12v0", "a bee, alive", "part", 40), ("slot 12", "despawned: free", None, 338), ("12v1", "a new bee, same slot", "part", 640)]
    boxes = [f.box(x, y, 210 if i < 2 else 280, 60, a, b, c, "mono", dashed=c is None) for i, (a, b, c, x) in enumerate(steps)]
    f.add(*boxes)
    f.add(f.arrow(boxes[0].right + 6, y + 30, boxes[1].left - 6, y + 30, "stop", "despawn"),
          f.arrow(boxes[1].right + 6, y + 30, boxes[2].left - 6, y + 30, "second", "spawn"))
    f.add(f.text(920, 372, "world.get_entity(old_id) is now an Err: 0 is not 1", 15, "muted", anchor="end"))
    for r in range(3):
        f.add(f.light(table.row(r), r * 1.5, r * 1.5 + 1.6))
    for i, b in enumerate(boxes):
        f.add(f.light(b, 4.6 + i * 1.4, 6.1 + i * 1.4, "part" if i != 1 else "stop"))
    return f


def systems():
    f = Figure("02_systems", "Once at the start, then every frame",
               "Each call of app.update() plays one frame. The first one runs Startup before Update.",
               "Four frames side by side. Startup runs build_tock in the first frame only. Update runs walk in all "
               "four, and the component Steps counts 1, 2, 3, 4.", seconds=8)
    x0, cw, gap = 176, 172, 18
    f.add(f.text(40, 164, "Startup", 16, "ink", "mono", 600), f.text(40, 185, "once", 15, "muted"),
          f.text(40, 254, "Update", 16, "ink", "mono", 600), f.text(40, 275, "every frame", 15, "muted"),
          f.text(40, 344, "Steps", 16, "ink", "mono", 600))
    for i in range(4):
        x = x0 + i * (cw + gap)
        f.add(f.text(x + cw / 2, 108, "app.update()", 15, "muted", "mono", None, "middle"),
              f.rect(x, 120, cw, 248, fill=None, stroke="rule"))
        if i == 0:
            top = f.system(x + 14, 140, cw - 28, 50, "build_tock")
            f.add(f.arrow(x + cw / 2, 190, x + cw / 2, 228, "ink"))
        else:
            top = f.line(x + cw / 2 - 8, 165, x + cw / 2 + 8, 165, "rule", 2)
        walk = f.system(x + 14, 230, cw - 28, 50, "walk")
        value = f.box(x + 50, 318, cw - 100, 38, str(i + 1), font="mono")
        f.add(top, walk, value, f.arrow(x + cw / 2, 280, x + cw / 2, 316, "part"))
        if i < 3:
            f.add(f.arrow(value.right + 4, 337, x + cw + gap + 46, 337, "muted", dashed=True))
        t = 0 if i == 0 else i * 2
        if i == 0:
            f.add(f.light(top, 0, 1), f.light(walk, 0.8, 2))
        else:
            f.add(f.light(walk, t, t + 1.4))
        f.add(f.light(value, t + 0.8, t + 2 if i < 3 else 7.6, "second"))
    return f


def queries():
    f = Figure("03_queries", "A query picks rows and columns", "The first type says what you get. The second says which entities qualify.",
               "Query<&mut Position, (With<Sheep>, Without<Lost>)> goes over a table of five animals. The rows that "
               "have Sheep and lack Lost match, and only their Position is handed to the system.", seconds=8)
    f.add(f.code(40, 104, "Query<&mut Position, (With<Sheep>, Without<Lost>)>", 18))
    rows = [["12v0", "5", True, None, None], ["13v0", "2", None, None, True], ["14v0", "7", True, None, None],
            ["15v0", "9", True, True, None], ["16v0", "4", True, None, None]]
    match = [True, False, True, False, True]
    why = ["", "lacks Sheep", "", "has Lost", ""]
    table = f.table(40, 122, ["Entity", "Position", "Sheep", "Lost", "Dog"], rows, [96, 112, 92, 92, 92], rh=42,
                    tint={(r, 1): "part" for r in range(5) if match[r]})
    f.add(table)
    f.add(f.text(780, 142, "what the loop sees", 15, "muted", anchor="middle"))
    for r in range(5):
        c = table.row(r)
        if match[r]:
            got = f.box(690, c.y + 4, 180, c.h - 8, "Position(" + rows[r][1] + ")", color="part", font="mono", weight=None)
            f.add(f.arrow(table.right + 8, c.my, 682, c.my, "part"), got, f.light(got, r * 1.5 + 0.6, r * 1.5 + 1.9))
        else:
            f.add(f.cross(table.right + 22, c.my), f.text(table.right + 40, c.my + 5.5, why[r], 15, "muted"))
    for r in range(5):
        f.add(f.light(table.row(r), r * 1.5, r * 1.5 + 1.5, "part" if match[r] else "stop"))
    return f


def resources():
    f = Figure("04_resources", "One value that every system can reach",
               "There is one Vault per World, so the type is enough to ask for it. No query, no ID.",
               "A World holds entities with components and one Vault resource. deposit writes the Vault through ResMut "
               "and two other systems read it through Res. Each registered system also has a private Local.", seconds=7)
    f.add(f.frame(40, 96, 420, 270, "World"))
    table = f.table(66, 112, ["Entity", "Teller", "Guard"], [["12v0", True, None], ["13v0", None, True]], [120, 124, 124], rh=34)
    vault = f.box(66, 264, 368, 78, "Vault { gold: 150 }", "a resource: one of its kind", "second", "mono", 18)
    f.add(table, f.text(66, 244, "many entities, told apart by ID", 15, "muted"), vault)
    f.add(f.text(796, 112, "own memory", 15, "muted", anchor="start"))
    items = [("deposit", "ResMut<Vault>", "adds 50"), ("audit", "Res<Vault>", "reads"), ("report", "Res<Vault>", "reads")]
    boxes = []
    for i, (name, param, _) in enumerate(items):
        b = f.system(556, 122 + i * 84, 212, 66, name, param, subfont="mono")
        local = f.chip(796, b.my - 13, "Local<u32>", "part")
        f.add(b, local)
        boxes.append(b)
    for i, b in enumerate(boxes):
        y = (vault.top + 16, vault.top + 38, b.my)[i]
        if i == 0:
            f.add(f.arrow(b.left - 4, b.my, vault.right + 4, y, "second", elbow=486))
        else:
            f.add(f.arrow(vault.right + 4, y, b.left - 4, b.my, "part", elbow=510))
    f.add(f.light(boxes[0], 0, 1.6), f.light(vault, 1.2, 3, "second"), f.light(boxes[1], 2.8, 4.6), f.light(boxes[2], 4.4, 6.2))
    return f


def commands():
    f = Figure("05_commands", "Orders now, changes later",
               "A system writes orders. They are carried out, in order, at the next sync point.",
               "A system queues three commands: spawn a Spirit, insert Bound on the imp, despawn the owl. The world "
               "does not change while the system runs. At the sync point the three are applied one after another.", seconds=9)
    f.add(f.text(40, 104, "while the system runs", 15, "muted"), f.text(392, 104, "the queue", 15, "muted"),
          f.text(690, 104, "the world afterwards", 15, "muted"))
    lines = ["commands.spawn(Spirit);", "commands.entity(imp)", "    .insert(Bound);", "commands.entity(owl)", "    .despawn();"]
    panel = f.rect(40, 118, 280, 236, stroke="part", wash=("part", 0.1))
    f.add(panel, f.text(58, 146, "fn ritual(..)", 16, "ink", "mono", 600))
    ys = [186, 232, 298]
    f.add(f.code(58, ys[0], lines[0]), f.code(58, ys[1], lines[1:3]), f.code(58, ys[2], lines[3:]))
    queue = [f.box(392, 124 + i * 80, 170, 62, f"{i + 1}. {name}", sub, "second", "mono", subfont="mono", weight=None)
             for i, (name, sub) in enumerate([("spawn", "Spirit"), ("insert", "imp, Bound"), ("despawn", "owl")])]
    for q, y in zip(queue, (180, 238, 304)):
        f.add(f.arrow(326, y, q.left - 6, q.my, "second"))
    f.add(*queue)
    f.add(f.line(626, 118, 626, 324, "stop", 2, dashed=True),
          f.text(626, 346, "sync point", 15, "stop-t", "sans", 600, "middle"))
    after = [f.box(690, 124, 230, 62, "a new Spirit", None, "part"),
             f.box(690, 204, 230, 62, "imp", "Spirit, Bound", "part", subfont="mono"),
             f.box(690, 284, 230, 62, "owl", "gone", None, dashed=True, tone="muted")]
    for q, a in zip(queue, after):
        f.add(f.arrow(q.right + 6, q.my, a.left - 8, a.my, "second", dashed=True), a)
    for i, q in enumerate(queue):
        f.add(f.light(q, i * 0.9, 4.2 + i * 1.3, "second"))
        f.add(f.token(f.dot(q.right, q.my, "second", 7), [(3.9 + i * 1.3, 8, 0), (4.8 + i * 1.3, 120, 0)]))
        f.add(f.light(after[i], 4.8 + i * 1.3, min(6.6 + i * 1.3, 8.8), "part" if i < 2 else "stop"))
    return f


def scheduling():
    f = Figure("06_scheduling", "No order, until you ask for one",
               "Order the sets, and every system in them follows. Inside a set, any order will do.",
               "Above, six kitchen systems in one schedule with no declared order. Below, the same systems grouped "
               "into the sets Prep, Cook and Serve, which are chained and so run left to right.", seconds=8)
    f.add(f.text(40, 106, "declared together: Bevy picks the order, or runs them in parallel", 15, "muted"))
    names = ["ring_bell", "chop", "boil", "plate", "peel", "fry"]
    for i, name in enumerate(names):
        f.add(f.box(40 + i * 149, 118 + (0, 12)[i % 2], 135, 38, name, font="mono", dashed=True, weight=None))
    f.add(f.code(40, 210, "configure_sets(Update, (KitchenSet::Prep, KitchenSet::Cook, KitchenSet::Serve).chain())", 15.5))
    sets = [("KitchenSet::Prep", "chop", "peel"), ("KitchenSet::Cook", "fry", "boil"), ("KitchenSet::Serve", "plate", "ring_bell")]
    for i, (name, a, b) in enumerate(sets):
        x = 40 + i * 310
        frame = f.frame(x, 244, 260, 122, name, "mono", color="part-t")
        s1 = f.system(x + 20, 262, 220, 40, a)
        s2 = f.system(x + 20, 312, 220, 40, b)
        f.add(frame, s1, s2)
        if i < 2:
            f.add(f.arrow(x + 264, 305, x + 306, 305, "second", width=2.4))
            f.add(f.token(f.dot(x + 264, 305, "second", 6), [(2.1 + i * 2.6, 0, 0), (2.6 + i * 2.6, 34, 0)], 0.2))
        f.add(f.light(s1, i * 2.6, i * 2.6 + 2.2), f.light(s2, i * 2.6 if i != 1 else 2.6, i * 2.6 + 2.2))
    return f


def plugins():
    f = Figure("07_plugins", "Modules that plug into an app",
               "A plugin is a named piece of setup. add_plugins runs it against the App, once.",
               "Three plugins on the left: a unit struct, a plain function and a struct with settings. Each adds "
               "resources and systems to the App on the right, which ends up with all of them.", seconds=9)
    app = f.frame(560, 98, 360, 266, "App")
    f.add(app)
    f.add(f.text(584, 128, "resources", 15, "muted"), f.text(740, 128, "in Update", 15, "muted"))
    rows = [("LifeSupportPlugin", "impl Plugin for a struct", "Oxygen", "make_oxygen"),
            ("solar_array", "a function: fn(&mut App)", "Power", "collect_sunlight"),
            ("ThrusterPlugin { .. }", "a struct with settings", "Fuel", "a closure")]
    for i, (name, sub, res, system) in enumerate(rows):
        y = 142 + i * 72
        card = f.box(40, y, 320, 58, name, sub, "second", "mono")
        notch = f.rect(card.right, y + 19, 16, 20, fill="second", stroke=None, r=2)
        socket = f.path([(560, y + 17), (546, y + 17), (546, y + 41), (560, y + 41)], "muted", 1.8)
        a = f.box(584, y + 7, 130, 44, res, color="second", font="mono", weight=None, size=15)
        b = f.system(728, y + 7, 174, 44, system, size=15, weight=None)
        shift = 0.4 + i * 2.6
        f.add(socket, f.arrow(card.right + 26, y + 29, 538, y + 29, "second", "add_plugins" if i == 0 else None, font="mono"),
              a, b)
        f.add(f.animate(card + notch, [(0, "transform:translate(0px,0px)"), (shift / 9 * 100, "transform:translate(0px,0px)"),
                                       ((shift + 0.5) / 9 * 100, "transform:translate(10px,0px)"),
                                       ((shift + 1.6) / 9 * 100, "transform:translate(10px,0px)"),
                                       ((shift + 2.2) / 9 * 100, "transform:translate(0px,0px)"), (100, "transform:translate(0px,0px)")],
                        "transform:translate(0px,0px)"))
        f.add(f.light(a, shift + 0.6, shift + 2.6, "second"), f.light(b, shift + 0.8, shift + 2.6))
    return f


def conflicts():
    f = Figure("08_conflicts", "Two ways to change the same data",
               "Bevy refuses a system whose queries might overlap, even if they never do in your game.",
               "Left: the queries for Red and Blue fencers could both match an entity that has both markers, so error "
               "B0001. Middle: Without<Blue> keeps them apart. Right: a ParamSet lends out one query at a time.",
               code="two of Query<&mut Position, ..>", seconds=8)
    cols = [(40, "error[B0001]", "stop"), (346, "Without<Blue>", "part"), (652, "ParamSet<(A, B)>", "part")]
    for x, name, colour in cols:
        f.add(f.rect(x, 92, 268, 276, fill=None, stroke="rule"),
              f.text(x + 134, 122, name, 17, colour + "-t", "mono", 600, "middle"))

    def circle(cx, cy, r, colour, op=0.2):
        return f'<circle cx="{cx}" cy="{cy}" r="{r}" {f._cls(colour, colour)} fill-opacity="{op}" stroke-width="1.8"/>'
    # overlap
    lens = f'<path d="M174,163.2 Q206,210 174,256.8 Q142,210 174,163.2 Z" {f._cls("stop", "stop")} fill-opacity=".4" stroke-width="1.5"/>'
    f.add(circle(136, 210, 60, "second"), circle(212, 210, 60, "part"), lens)
    f.add(f.text(110, 215, "Red", 16, "ink", "mono", 600, "middle"), f.text(238, 215, "Blue", 16, "ink", "mono", 600, "middle"))
    f.add(f.text(174, 298, "both", 15, "stop-t", "sans", 600, "middle"), f.arrow(174, 284, 174, 262, "stop"))
    f.add(f.text(174, 330, "an entity may have", 15, "muted", anchor="middle"), f.text(174, 350, "Red and Blue", 15, "muted", anchor="middle"))
    f.add(f.during(lens, 0, 2.4), f.during(lens, 4, 6.4))
    # disjoint
    f.add(circle(418, 210, 52, "second"), circle(542, 210, 52, "part"), f.line(480, 146, 480, 274, "ink", 1.8, True))
    f.add(f.text(418, 215, "Red", 16, "ink", "mono", 600, "middle"), f.text(542, 215, "Blue", 16, "ink", "mono", 600, "middle"))
    f.add(f.text(480, 304, "(With<Red>, Without<Blue>)", 15, "ink", "mono", None, "middle"),
          f.text(480, 330, "no entity can be in both,", 15, "muted", anchor="middle"),
          f.text(480, 350, "and Bevy can prove it", 15, "muted", anchor="middle"))
    # one at a time
    p0, p1 = f.box(680, 152, 212, 48, "set.p0()", font="mono", color="second"), f.box(680, 222, 212, 48, "set.p1()", font="mono", color="part")
    f.add(p0, p1, f.text(786, 304, "take turns", 15, "ink", "sans", 600, "middle"),
          f.text(786, 330, "the first borrow ends", 15, "muted", anchor="middle"),
          f.text(786, 350, "before the next begins", 15, "muted", anchor="middle"))
    for i in range(2):
        f.add(f.light(p0, i * 4, i * 4 + 2, "second"), f.light(p1, i * 4 + 2, min(i * 4 + 4, 7.7), "part"))
    return f


def life():
    f = Figure("09_puzzle_life", "Five cells that walk",
               "Count on the old board, then apply every birth and death at once. That is one generation.",
               "Five boards show a glider over four generations. It ends in its first shape, moved one square right "
               "and one down. Below, the three system sets of a generation: Count, Evolve, Census.", seconds=7.5)
    size, cell = 8, 20
    living = {(2, 1), (3, 2), (1, 3), (2, 3), (3, 3)}
    for g in range(5):
        near = {}
        for x, y in living:
            for dx in (-1, 0, 1):
                for dy in (-1, 0, 1):
                    if dx or dy:
                        k = ((x + dx) % size, (y + dy) % size)
                        near[k] = near.get(k, 0) + 1
        after = {c for c, k in near.items() if k == 3 or (k == 2 and c in living)}
        ox, oy = 40 + g * 180, 112
        out = f.rect(ox, oy, 160, 160, stroke="ink", r=0)
        for i in range(1, size):
            out += f.line(ox + i * cell, oy, ox + i * cell, oy + 160, "rule", 1) + f.line(ox, oy + i * cell, ox + 160, oy + i * cell, "rule", 1)
        for x, y in sorted(living):
            out += f.rect(ox + x * cell + 2, oy + y * cell + 2, 16, 16, fill="part", stroke=None, r=2)
        for x, y in sorted(after - living) if g < 4 else []:
            out += f.rect(ox + x * cell + 3, oy + y * cell + 3, 14, 14, fill=None, stroke="second", width=1.8, r=2)
        f.add(out, f.text(ox + 80, 102, f"generation {g}" if g else "the seed", 15, "muted", anchor="middle"))
        f.add(f.during(f.rect(ox - 3, oy - 3, 166, 166, fill=None, stroke="part", width=3), g * 1.5, g * 1.5 + 1.5, 0.25))
        living = after
    f.add(f.rect(40, 286, 14, 14, fill="part", stroke=None, r=2), f.text(62, 298.5, "Alive", 15, "muted"),
          f.rect(126, 287, 13, 13, fill=None, stroke="second", width=1.8, r=2), f.text(148, 298.5, "born next: exactly 3 living neighbours", 15, "muted"))
    names = [("LifeSystems::Count", "neighbours of every cell"), ("LifeSystems::Evolve", "deaths and births"),
             ("LifeSystems::Census", "generation, population")]
    for i, (name, sub) in enumerate(names):
        b = f.system(40 + i * 310, 314, 260, 56, name, sub)
        f.add(b)
        if i < 2:
            f.add(f.arrow(b.right + 6, b.my, b.right + 44, b.my, "ink"))
    return f


FIGURES = {
    "00_intro": intro, "01_components": components, "02_systems": systems, "03_queries": queries,
    "04_resources": resources, "05_commands": commands, "06_scheduling": scheduling, "07_plugins": plugins,
    "08_conflicts": conflicts, "09_puzzle_life": life,
}
