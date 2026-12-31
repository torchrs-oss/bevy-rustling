<!-- Written by tools/gen_guide.py from exercises/33_performance. Change the exercises, not this file. -->

# Storage, Archetypes, Parallelism

See how Bevy stores components, what moving an entity costs, and how to spread work over threads.

Welcome to the ant colony, where thousands of entities do small jobs all day.
Here you will look below the floor of the ECS: how archetypes, tables and sparse
sets store your components, what it costs to move between them, how to put all CPU
cores to work, and how to skip work that nobody needs.

Speed is hard to test, so these puzzles count instead: tables, batches, columns.
In your own game, measure first (in a release build!) and optimise second.

![Left, Carrying as a table column: picking up a crumb copies the ant's whole row into another table. Middle, Carrying in a sparse set: the row stays and only an entry is added. Below, par_iter_mut splits a query into batches for several threads.](../../images/guide/33_performance.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## performance1: One Nest, Many Chambers

The colony is growing, and the Queen has noticed that her ants spend more time
moving house than working. Every ant that picks up a crumb is packed up and
carried to another chamber. When she drops the crumb, she is carried back.

The chambers are real. Bevy files every entity by its exact set of components:

* An *archetype* is one such set, for example `[Ant, Position]`. Inserting or
  removing a component always moves the entity to another archetype.
* A *table* is where the data lives: one tightly packed column per component.
  Reading a column from top to bottom is the fastest thing a CPU can do.

By default a component is a table column, so inserting or removing it copies
*all* the table data of that entity into another table. A component with
`#[component(storage = "SparseSet")]` lives in its own side storage instead. The
archetype still changes, but that is mere bookkeeping: the table data stays put.
The price is paid when reading: each value has to be looked up entity by entity.

So: tables for what you *read* all the time, sparse sets for what *comes and
goes* all the time.

> **Your task.** One of the four components below changes hands every frame. Give
> that one, and only that one, the right storage.

Open [`exercises/33_performance/performance1.rs`](../../../exercises/33_performance/performance1.rs), and check it with:

```console
$ bevy-rustling run performance1
```

<details>
<summary>Hint</summary>

Look at `pick_up_or_drop`: which component does it insert and remove? Chapter 17
used the attribute you need, on a marker for books on loan.

</details>

Further reading: [`Component` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html#choosing-a-storage-type).

## performance2: A Thousand Eggs

Tonight a thousand eggs hatch at once. The nurses do it the slow way: they carry
out an egg, put it down, fetch it again to add some energy, put it down, fetch it
once more to assign a bunk...

You now know what that costs: every `insert` of a new component moves the ant to
another archetype and another table. Those half-finished stops, `[Ant]` and
`[Ant, Energy]`, also never go away. An archetype, once created, stays in the
`World` even when it is empty, and every query that matches it keeps it on its
list. Two rules follow:

* Spawn an entity *complete*, with one bundle.
* To spawn many of the same kind, hand over the whole crowd at once:

```rust
commands.spawn_batch((0..3).map(|i| (Egg, Size(i))));
```

`spawn_batch` takes any iterator of bundles (or a `Vec`, or an array). It looks up
the archetype once and makes room for everybody before the first one moves in,
while single spawns make the table grow, and be copied, again and again.
(The iterator is used later, when the command is applied, so it must own its data.)

> **Your task.** Hatch the same thousand ants without half-finished archetypes and
> without a table that has to grow.

Open [`exercises/33_performance/performance2.rs`](../../../exercises/33_performance/performance2.rs), and check it with:

```console
$ bevy-rustling run performance2
```

<details>
<summary>Hint</summary>

`commands.spawn_batch(..)` replaces the whole loop. Map each number from the range
to a tuple with all three components.

</details>

Further reading: [`Commands::spawn_batch` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html#method.spawn_batch).

## performance3: Many Feet, Many Baskets

The Queen wants a new tunnel. A thousand ants stand ready, yet only one digs at a
time, because an ordinary `for` loop runs on a single CPU core.

`par_iter` / `par_iter_mut` cut a query into *batches* and share them out over
all cores:

```rust
ants.par_iter_mut()
    .batching_strategy(BatchingStrategy::fixed(100)) // optional
    .for_each(|(mut hunger, size)| hunger.0 += size.0);
```

The closure runs on many threads at once, so it cannot change captured variables:
no `total += 1`, and no `Commands`. There is a tool for each:

* `for_each_init(|| make(), |mine, item| ..)` calls the first closure once per
  batch. Collect into `mine`, and nobody has to wait for anybody.
* The system parameter `ParallelCommands` lends you `Commands` for a moment:
  `par_commands.command_scope(|mut commands| { .. })`.

Handing out batches has a cost, so for cheap work on few entities a plain loop
wins. The order of items, and of the commands, is up to the threads.

> **Your task.** Make `dig` parallel, in batches of `BATCH` ants. Every batch takes
> *one* basket. The outcome must be the same as that of the loop.

Open [`exercises/33_performance/performance3.rs`](../../../exercises/33_performance/performance3.rs), and check it with:

```console
$ bevy-rustling run performance3
```

<details>
<summary>Hint</summary>

Chain three calls: `par_iter_mut`, `batching_strategy`, `for_each_init`. The first
closure of `for_each_init` takes the basket; the second gets that basket and the
query item. Swap `Commands` for `ParallelCommands`, and wrap the insert in
`command_scope`. The basket empties itself when the batch is done.

</details>

Further reading: [`examples/ecs/parallel_query.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/parallel_query.rs).

## performance4: The Parade

Once a year the ants parade before the Queen, largest first. At rehearsal the line
was perfect. Then one ant put on a hat, and suddenly she marched somewhere else.

A query visits table after table, row after row. A new component moves an ant to
another table, and the last ant of the old table fills the gap she leaves. So the
order of a query is *not* the spawn order, and you must never rely on it. If the
order matters, ask for it:

```rust
for (name, age) in query.iter().sort::<&Age>() { .. }        // needs `Age: Ord`
for name in query.iter().sort_by::<&Age>(|a, b| b.cmp(a)) { .. }   // descending
for mut food in query.iter_mut().sort::<(&Age, &Name)>() { .. }
```

The type in `::<..>` is what to compare. It can be any part of the query's data,
or `Entity`. A tuple compares its first item, then the second to break a tie.
Sorting has a price: it is done again on every call, so don't sort out of habit.

> **Your task.** 1. `parade`: largest ants first; ants of equal size in alphabetical order.
> 2. `share_honey`: one drop each, hungriest (least `Energy`) first, until the pot is
>    empty; again, ants with equal energy in alphabetical order.

Open [`exercises/33_performance/performance4.rs`](../../../exercises/33_performance/performance4.rs), and check it with:

```console
$ bevy-rustling run performance4
```

<details>
<summary>Hint</summary>

`share_honey` wants everything ascending, so `sort` with a tuple of two references
is enough. `parade` mixes descending and ascending: use `sort_by`, whose closure
gets two such tuples. Compare the sizes the other way round, and add the names with
`Ordering::then`.

</details>

Further reading: [`QueryIter::sort` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.QueryIter.html#method.sort).

## performance5: Whole Columns at Once

The colony has bought a treadmill. It is wide enough for hundreds of ants, and
starting it is the expensive part. The ants step onto it one by one.

A table keeps each component in one unbroken array. A normal query shows you
that array item by item; a *contiguous* query hands you the whole slice, one per
table. Loops over slices are what compilers turn into SIMD code, which handles
several values per instruction.

```rust
for (mut hunger, size) in query.contiguous_iter_mut().unwrap() {
    // `size` is a `&[Size]`; `hunger` dereferences to a `&mut [Hunger]`.
    // Same length, same order: index 3 is the same ant in both.
}
```

There is a condition: the query must be *dense*, that is, everything it mentions,
filters included, must be stored in tables. A sparse set has no column to lend
you. If the query is not dense, you get a `QueryNotDenseError` instead of slices.

> **Your task.** Start the treadmill once per table instead of once per ant. Resting
> ants stay in bed. Then deal with what `Resting` does to your query. It changes
> only twice a day, so was its storage a good choice?

Open [`exercises/33_performance/performance5.rs`](../../../exercises/33_performance/performance5.rs), and check it with:

```console
$ bevy-rustling run performance5
```

<details>
<summary>Hint</summary>

Loop over `ants.contiguous_iter_mut().unwrap()` and pass the two columns straight
to `run` (`&mut energy` turns into a slice by itself). If that panics with
`QueryNotDenseError`, look for the one type in the query that is not stored in a
table. Keep the filter, change the storage.

</details>

Further reading: [`examples/ecs/contiguous_query.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/contiguous_query.rs).

## performance6: The Night Shift

Ants find their way by scent. The ground is made of thousands of tiles, most of
them empty and quiet. Even so, the mapmaker copies the whole colony every night,
because somebody keeps telling her that everything has changed.

One new tool. Checking `Changed<Scent>` still means looking at every tile. A
component can also keep one *summary tick* per table column: "when was anything in
here last changed?" If that was before your last run, skip the whole column.

```rust
#[derive(Component)]
#[component(summary_tick)]
struct Water(u32);

for water in query.contiguous_iter().unwrap() {     // query: Query<Ref<Water>>
    let (values, ticks) = ContiguousRef::split(water);  // values: &[Water]
    ticks.summary_tick_is_changed();                    // Option<bool>
}
```

The answer is `None` if the component keeps no summary tick. And it only helps if
nobody writes without need: a single careless `*scent = ..` wakes the column.

Your mission, the rules of the night shift:
1. `Trodden` moves on with every step. That must not move tiles between tables.
2. `evaporate` halves the scent of all tiles that are not trodden. A tile whose
   scent stays the same must not be flagged as changed.
3. `redraw` hands every column that may have changed to `ScentMap::copy`, whole,
   and skips the quiet ones. It asks the summary tick, not the tiles: a tile that
   changed may be gone by now, and then only the summary still knows.
4. `find_trail` lists the three strongest tiles, strongest first. On a tie, the
   lower `TileId` comes first.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/33_performance/performance6.rs`](../../../exercises/33_performance/performance6.rs), and check it with:

```console
$ bevy-rustling run performance6
```

<details>
<summary>Hint</summary>

Each rule has its own test; take them in order, but note that rule 3 also needs a
quiet `evaporate`. Rule 2: `set_if_neq`. Rule 3: ask for `Ref<Scent>`, loop with
`contiguous_iter`, take the `ContiguousRef` apart with `split`, and skip a column
only when the summary says `Some(false)`. Rule 4 is the parade again, with `take(3)`.

</details>

Further reading: [`ContiguousComponentTicksRef` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/struct.ContiguousComponentTicksRef.html).

---

Next: [Custom Schedules and Executors](34-schedules.md)
