<!-- Written by tools/gen_guide.py from exercises/03_queries. Change the exercises, not this file. -->

# Queries

Find the entities a system works on with data, filters, lookups by ID and pairwise comparisons.

Welcome to the sheepdog trial! Queries are how systems find and change data in
the World. You will learn to fetch and mutate components, filter entities,
cope with optional parts, look entities up by ID, and compare them in pairs,
until every sheep is safely in the pen.

![Query<&mut Position, (With<Sheep>, Without<Lost>)> goes over a table of five animals. The rows that have Sheep and lack Lost match, and only their Position is handed to the system.](../../images/guide/03_queries.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## queries1: Sheep That Stay Put

Welcome to the sheepdog trial! Before the dog can herd anything, the sheep
have to be able to walk.

A `Query` is how a system asks the World for components. Name what you want,
and how you want it:

* `Query<&Position>`: read every `Position`
* `Query<&mut Position>`: change every `Position`
* `Query<(&mut Position, &Stride)>`: only entities that have BOTH

To change things you loop with `&mut query`, and the item binding needs `mut`:
`for (mut position, stride) in &mut query { ... }`.

> **Your task.** The sheep think they are walking, but they never get anywhere.
> Make `walk` really move them.

Open [`exercises/03_queries/queries1.rs`](../../../exercises/03_queries/queries1.rs), and check it with:

```console
$ bevy-rustling run queries1
```

<details>
<summary>Hint</summary>

`&Position` only lets you look. Ask for `&mut Position` instead, loop over
`&mut query`, and mark both the `query` parameter and the `position` binding `mut`.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## queries2: That'll Do, Dog

The shepherd whistles "walk on!" and EVERYTHING on the field shuffles west:
the sheep, the dog, even the gate. Time to be picky.

A query takes a second type parameter, a *filter*, which narrows down which
entities match without fetching any data:

* `With<Sheep>`: only entities that have `Sheep`
* `Without<Asleep>`: only entities that lack `Asleep`
* `(With<A>, Without<B>)`: a tuple means AND
* `Or<(With<A>, With<B>)>`: either one is enough

```rust
Query<&mut Position, (With<Sheep>, Without<Asleep>)>
```

> **Your task.** * `walk_on`: only sheep that are awake step west.
> * `bark`: the dog barks once at every sheep that is `Lost` OR `Tangled`.

Open [`exercises/03_queries/queries2.rs`](../../../exercises/03_queries/queries2.rs), and check it with:

```console
$ bevy-rustling run queries2
```

<details>
<summary>Hint</summary>

Filters go in the second type parameter of `Query`. `walk_on` needs a `With` and
a `Without` in a tuple. In `bark`, a tuple means "all of these"; `Or<(..)>` means
"any of these", and can itself sit in a tuple next to a `With`.

</details>

Further reading: [`Or` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Or.html).

## queries3: The Judge's Scorecard

Every sheep scores 10 points. A sheep with a `Ribbon` adds the ribbon's
points, and a black sheep counts double. But the judge's system only scores
sheep that have a ribbon AND black wool, so most of the flock gets nothing!

A component named in a query's data is a requirement: entities without it are
skipped. When a component is optional, say so:

* `Option<&Ribbon>`: every entity still matches; you get `Some(&Ribbon)`
  or `None`.
* `Has<BlackWool>`: every entity still matches; you get a `bool`. Perfect
  for markers, where there is no data to read.

> **Your task.** Score every sheep correctly.

Open [`exercises/03_queries/queries3.rs`](../../../exercises/03_queries/queries3.rs), and check it with:

```console
$ bevy-rustling run queries3
```

<details>
<summary>Hint</summary>

Change the query data to `Option<&Ribbon>` and `Has<BlackWool>`. The first gives
you an `Option` to unwrap with a default, the second a `bool` to test.

</details>

Further reading: [`Has` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Has.html).

## queries4: Get That One!

One sheep has wandered off. The dog has to pick it out and head its way.

`Entity` can be asked for in a query just like a component, and gives you the
ID of each match: `Query<(Entity, &Position)>`. You can keep that ID in a
component of your own, and later look up that exact entity:

```rust
match query.get(entity) {
    Ok(position) => { /* found it */ }
    Err(_) => { /* despawned, or it does not match this query */ }
}
```

> **Your task.** * `pick_stray`: put the ID of the sheep with the largest `x` into the dog's
>   `Chasing` (`None` if there are no sheep).
> * `steer`: point the dog's `Heading` one step (-1, 0 or 1 on each axis) toward
>   the sheep it is chasing. If it is chasing nothing, or that sheep is gone,
>   the heading is 0, 0.

Open [`exercises/03_queries/queries4.rs`](../../../exercises/03_queries/queries4.rs), and check it with:

```console
$ bevy-rustling run queries4
```

<details>
<summary>Hint</summary>

Add `Entity` to the sheep query of `pick_stray`; `sheep.iter().max_by_key(..)`
finds the easternmost one. In `steer`, `sheep.get(id)` returns `Err` when that
sheep no longer exists. Remember to handle `Chasing(None)` too.

</details>

Further reading: [`Query::get` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.get).

## queries5: One Shepherd, One Dog

Trial rules: one shepherd, one dog. The judge has to say when that is broken.

When exactly one entity should match, there are two tools:

* `Single<D, F>` as a system parameter gives you the item directly, with no
  loop. If zero entities (or two or more) match, Bevy silently SKIPS the
  whole system.
* `query.single()` (or `single_mut()`) returns a `Result`, so your code can
  decide what to do. The errors are `QuerySingleError::NoEntities(_)` and
  `QuerySingleError::MultipleEntities(_)`.

> **Your task.** * `obey`: a "Come by!" moves the dog one step, but only when there is exactly
>   one shepherd and exactly one dog.
> * `judge`: always deliver a verdict: `Ready`, `NoDog` or `TooManyDogs`.

Open [`exercises/03_queries/queries5.rs`](../../../exercises/03_queries/queries5.rs), and check it with:

```console
$ bevy-rustling run queries5
```

<details>
<summary>Hint</summary>

In `obey`, replace each `Query` by a `Single`; the loops disappear. `judge` must
run even with 0 or 2 dogs, so give it an ordinary `Query` for the dogs and
`match` on `.single()`.

</details>

Further reading: [`Single` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Single.html).

## queries6: Roll Call

The shepherd carries a list of sheep IDs and calls them in order. Some of
those sheep have since vanished, and the current headcount never notices.

`query.iter_many(list)` looks up each `Entity` of a list, in the list's order.
It yields one `Result` per ID, so a failed lookup is not lost:

```rust
for result in query.iter_many(&list) {
    match result {
        Ok(item) => { /* found */ }
        Err(_) => { /* not in this query */ }
    }
}
```

Adding `.matched()` to the iterator throws the errors away. Handy when you
don't care, but today we do.

> **Your task.** Fill in the shepherd's `Report`: the names of the sheep that
> answered, in roll-call order, and the number that did not.

Open [`exercises/03_queries/queries6.rs`](../../../exercises/03_queries/queries6.rs), and check it with:

```console
$ bevy-rustling run queries6
```

<details>
<summary>Hint</summary>

Drop `.matched()`. Each item is then a `Result`: `Ok` carries the name, `Err`
means that sheep did not answer.

</details>

Further reading: [`Query::iter_many` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.iter_many).

## queries7: Mind Your Elbows

Sheep that crowd each other get grumpy. The judge wants every bump counted.

To compare entities with one another, ask for every unordered pair:
`query.iter_combinations::<2>()` yields `[a, b]`, never `[a, a]`, and never
both `[a, b]` and `[b, a]`. To change the items, use the `_mut` version,
which is not a normal `for` iterator:

```rust
let mut pairs = query.iter_combinations_mut::<2>();
while let Some([mut a, mut b]) = pairs.fetch_next() {
    // `a` and `b` are two different entities
}
```

> **Your task.** Two sheep are crowding each other when they are at most 1 apart
> in `x` AND at most 1 apart in `y`. For each such pair, give BOTH sheep a bump.

Open [`exercises/03_queries/queries7.rs`](../../../exercises/03_queries/queries7.rs), and check it with:

```console
$ bevy-rustling run queries7
```

<details>
<summary>Hint</summary>

After resetting the counts, use `sheep.iter_combinations_mut::<2>()` with a
`while let ... = pairs.fetch_next()` loop. `i32::abs_diff` measures the gap.

</details>

Further reading: [`examples/ecs/iter_combinations.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/iter_combinations.rs).

## queries8: Into the Pen!

The final round. Get every sheep and goat into the pen, using what you have
learned about queries. The rules, applied once per frame:

`herd`
* Every `Sheep` and every `Goat` walks toward the `Pen`, on both axes at once.
* An animal covers `Pace` tiles per axis (1 if it has no `Pace`), and never
  overshoots the pen. A `Lame` animal covers 1 tile, whatever its `Pace`.
* An animal with a `Nap` above 0 does not walk: its `Nap` drops by 1 instead.

`whistle`
* The dog's `Chasing` is the animal farthest from the pen, counting steps in
  `x` plus steps in `y`. It is `None` once everyone is in.

`keep_score`
* The `Scoreboard` shows how many animals are on the pen's tile.

There is one pen, one dog and one scoreboard. `i32::clamp` and `abs_diff` are
handy.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/03_queries/queries8.rs`](../../../exercises/03_queries/queries8.rs), and check it with:

```console
$ bevy-rustling run queries8
```

<details>
<summary>Hint</summary>

`Single<&Pen>` for the pen. `herd`: filter with `Or`, and query `&mut Position`,
`Option<&Pace>`, `Has<Lame>` and `Option<&mut Nap>`. `whistle`: ask for `Entity`,
ignore animals already home, then `max_by_key`. `keep_score`: filter and `count()`.

</details>

Further reading: [`Query` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html).

---

Next: [Resources and Locals](04-resources.md)
