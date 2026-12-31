<!-- Written by tools/gen_guide.py from exercises/09_puzzle_life. Change the exercises, not this file. -->

# Puzzle: Game of Life

Build Conway's Game of Life in four stages from everything in Part I.

The end of Part I, and a puzzle box instead of a lesson. In four stages you will
grow a complete Game of Life: a dish of cells, a neighbour count, the rules of
birth and death, and finally a plugin in which a glider circles the world.

Nothing here is new. You will combine components, queries, resources, commands,
ordering, sets and plugins, and you will write more code than usual. Once a stage
is solved, run its program with `cargo run -p ch09_puzzle_life --bin life3` (or
another stage) to see it live in your terminal.

![Five boards show a glider over four generations. It ends in its first shape, moved one square right and one down. Below, the three system sets of a generation: Count, Evolve, Census.](../../images/guide/09_puzzle_life.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## life1: An Empty Petri Dish

Welcome to the lab! Over four exercises you will build one program: Conway's Game
of Life, a grid of cells that live, die and breed by simple rules. Each file starts
with the finished work of the previous one, so you will watch your program grow.

Stage 1 is the dish itself. In ECS terms:

* every square, living or dead, is an entity with a `Cell { x, y }`;
* a living cell also has the `Alive` marker. Birth and death will later be nothing
  more than inserting and removing that marker;
* a query can't jump straight to "the cell at (3, 4)", so the `Grid` resource
  remembers which entity sits on which square.

Filling an index while spawning looks impossible at first, because commands are
deferred: the entity does not exist yet. But its ID is reserved at once, and
`EntityCommands::id()` hands it to you:

```rust
let mut rock = commands.spawn(Rock);   // queued
rock.insert(Mossy);                    // queued
let entity = rock.id();                // available right now
```

The current code only spawns the living. Without dead cells, nobody can be born!

> **Your task.** Fill the dish and its index.

Open [`exercises/09_puzzle_life/life1.rs`](../../../exercises/09_puzzle_life/life1.rs), and check it with:

```console
$ bevy-rustling run life1
```

<details>
<summary>Hint</summary>

Use two nested loops over y and x. `commands.spawn(..)` returns `EntityCommands`:
keep it in a `let mut` variable, `insert(Alive)` only if `seed.living` contains
the square, and use its `id()` for the entry in the `Grid`'s HashMap.

</details>

Further reading: [`EntityCommands` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html).

## life2: Nosy Neighbours

The dish is full of cells (your `spawn_cells` from stage 1, which now also gives
every cell a `Neighbours(0)`). The fate of a cell depends on one number: how many of
the eight squares around it are alive.

Stage 2 is the head count. For each cell you need to look at *other* entities:

```text
cell (x, y) --AROUND--> square --Grid--> Entity --query--> is it Alive?
```

For the last step, remember that a query can be asked about one particular entity.
`query.contains(entity)` says whether that entity matches, and a query that fetches
nothing, `Query<(), With<Door>>`, is a fine way to ask a yes/no question.

House rules:
* a cell is not its own neighbour;
* a square that is not in the `Grid` is off the board and counts as dead;
* the count is redone from scratch every frame.

> **Your task.** Write `count_neighbours`.

Open [`exercises/09_puzzle_life/life2.rs`](../../../exercises/09_puzzle_life/life2.rs), and check it with:

```console
$ bevy-rustling run life2
```

<details>
<summary>Hint</summary>

Add two parameters: `Res<Grid>` and a query filtered by `With<Alive>`. For every
offset, `grid.0.get(&square)` gives an `Option<&Entity>` (None is off the board),
and `contains` on the second query tells you whether that entity is alive. Count
in a local variable and assign it at the end, so old counts never pile up.

</details>

Further reading: [`Query` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html).

## life3: Births, Deaths and a Helpful Assistant

The counts are right (your `count_neighbours` from stage 2 is below). Time for
Conway's rules, all of which apply to the whole board *at the same moment*:

* a living cell with 2 or 3 living neighbours survives, any other living cell dies;
* a dead cell with exactly 3 living neighbours is born.

"At the same moment" is the hard part, because systems run one after another. The
trick is a snapshot: `Neighbours` holds the counts of the *old* generation, and
every decision must be based on that same old board:

```text
count (old board) --> decide (queue commands) --> commands applied (new board)
```

Remember what happens between two chained systems if the first one uses `Commands`:
Bevy inserts a sync point, and the next system sees the changed world.

Your lab assistant has already scheduled everything in the `life` plugin, "and
I've made sure the numbers are nice and fresh!" Hmm.

> **Your task.** Write the two rule systems, then check the assistant's schedule.
> The first `app.update()` spawns the cells and plays generation 1.

Open [`exercises/09_puzzle_life/life3.rs`](../../../exercises/09_puzzle_life/life3.rs), and check it with:

```console
$ bevy-rustling run life3
```

<details>
<summary>Hint</summary>

Each rule system needs a query for `(Entity, &Neighbours)`: one filtered to the
living, the other to the dead. Change the marker through `commands.entity(..)`.

If everything passes except the blinker and the crowd, look at the schedule. The
deaths are applied before the second count, so the births are judged by a board
that is half old and half new. How many counts does one generation need?

</details>

Further reading: [`examples/ecs/nondeterministic_system_order.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs).

## life4: The Glider Goes Around the World

Your Game of Life works! One famous citizen is still missing: the glider, five cells
that crawl one square diagonally every 4 generations. In our dish it would crash
into the wall, so the final stage removes the walls: walk off one edge and you come
back on the opposite one, as on the surface of a doughnut.

The rest of the job is packaging. Other people want to use your simulation, so it
becomes a configurable `LifePlugin` with public system sets that they can order
their own systems against:

```text
Count  -->  Evolve  -->  Census
(count)     (deaths,     (generation and
             births)      population)
```

The census must report the *new* population, so it has to run after the births and
deaths have really been applied. Ordering the sets gives you that sync point.

> **Your task.** Finish the three TODOs. This is the end of Part I, so there is less
> scaffolding than usual. Everything you need has appeared in chapters 00 to 08.

Open [`exercises/09_puzzle_life/life4.rs`](../../../exercises/09_puzzle_life/life4.rs), and check it with:

```console
$ bevy-rustling run life4
```

<details>
<summary>Hint</summary>

1. `%` keeps the sign in Rust: -1 % 8 is -1. `(-1_i32).rem_euclid(8)` is 7. The
   board size is in the `Seed` resource.
2. The census needs `ResMut<Census>` and a query of the living.
3. `configure_sets(Update, (..).chain())` orders the sets, and `.in_set(..)` puts a
   system, or a tuple of systems, into one. `build` only gets `&self`, so the list
   of living squares has to be cloned.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

---

Next: [Control flow and communication](../2-control-flow/README.md)
