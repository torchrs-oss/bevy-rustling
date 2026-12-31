<!-- Written by tools/gen_guide.py from exercises/08_conflicts. Change the exercises, not this file. -->

# Query Conflicts and Borrowing

Read Bevy's access conflict errors and resolve them with `Without`, `ParamSet` and `get_many_mut`.

Welcome to the fencing hall. A duel has rules, and so does borrowing: a system
may not hold two ways to change the same data. Here you will meet Bevy's
access conflicts (errors B0001 and B0002, which panic when the system is first
set up) and the tools that solve them: `Without`, `ParamSet`, `get_many_mut`.
You will finish with the parameters that quietly skip a system altogether.

![Left: the queries for Red and Blue fencers could both match an entity that has both markers, so error B0001. Middle: Without<Blue> keeps them apart. Right: a ParamSet lends out one query at a time.](../../images/guide/08_conflicts.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## conflicts1: En Garde!

The duel begins: Red and Blue should each take one step towards the other.
Instead the game panics with `error[B0001]` before anyone moves.

Rust forbids two live `&mut` to the same value, and Bevy applies the same rule
to the parameters of one system. It only looks at the *types*: both queries
below write `Position`, and nothing says an entity can't be both `Red` and
`Blue`. The compiler can't see this, so Bevy checks when the system is first
set up, and panics. Query filters can prove that two queries never overlap:

```rust
Query<&mut Mana, (With<Wizard>, Without<Goblin>)>  // no goblins in here...
Query<&mut Mana, With<Goblin>>                     // ...so no overlap with this
```

> **Your task.** Run the tests, read the panic, and let both fencers advance.

Open [`exercises/08_conflicts/conflicts1.rs`](../../../exercises/08_conflicts/conflicts1.rs), and check it with:

```console
$ bevy-rustling run conflicts1
```

<details>
<summary>Hint</summary>

The panic names the system and the second query. Add a `Without<..>` filter so
that one query can never contain an entity that the other one holds. Filters can
be combined in a tuple: `(With<A>, Without<B>)`.

</details>

Further reading: [Bevy's page on error B0001](https://bevy.org/learn/errors/b0001).

## conflicts2: Second Wind

The team captain shouts a rallying cry: *every* fencer, the captain included,
gains as much stamina as the captain has at that moment. The system needs one
query to read the captain and one to write everybody, and those overlap.

`Without<Captain>` would silence the panic, but then the captain would miss
out of the second query. When two parameters really do overlap, you can put
them in a `ParamSet`, which lets you use only one of them at a time:

```rust
fn tally(mut set: ParamSet<(Query<&Gold, With<King>>, Query<&mut Gold>)>) {
    let royal = set.p0().iter().count();   // borrow the first, then let go
    for mut gold in &mut set.p1() { /* ... */ }
}
```

`p0()` and `p1()` borrow the whole set, so copy what you need out of one
before you ask for the other.

> **Your task.** Let the whole team, captain and all, catch its second wind.
> There are other ways around this clash, but this bout is fought with a
> `ParamSet`, and the referee checks for one.

Open [`exercises/08_conflicts/conflicts2.rs`](../../../exercises/08_conflicts/conflicts2.rs), and check it with:

```console
$ bevy-rustling run conflicts2
```

<details>
<summary>Hint</summary>

Use one parameter: `mut set: ParamSet<(FirstQuery, SecondQuery)>`. Read the
captain through `set.p0()` and copy the number out (`.map(..)` on the result of
`single()` helps). Only then loop over `&mut set.p1()`.

</details>

Further reading: [`ParamSet` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/prelude/struct.ParamSet.html).

## conflicts3: Two Scorekeepers

Each touch raises the score, and the commentator announces it with the old
and the new value. Someone hired two scorekeepers for one scoreboard: one
only reads it (`Res`), one writes it (`ResMut`). Bevy panics with
`error[B0002]`.

The borrowing rule covers resources as well as queries: in one system you may
have any number of `Res<T>`, *or* exactly one `ResMut<T>`, never both. A
`ResMut<T>` can read as well as write, so one is all you ever need. To
remember an old value, copy it into an ordinary variable.

(Bevy's error text also suggests query filters such as `Without`. Those are
for queries; here two parameters name the very same resource.)

> **Your task.** Award the touch with a single scorekeeper.

Open [`exercises/08_conflicts/conflicts3.rs`](../../../exercises/08_conflicts/conflicts3.rs), and check it with:

```console
$ bevy-rustling run conflicts3
```

<details>
<summary>Hint</summary>

A `ResMut<Score>` can do everything a `Res<Score>` can. Delete one parameter,
and save the old number in a `let` before you add the point.

</details>

Further reading: [Bevy's page on error B0002](https://bevy.org/learn/errors/b0002).

## conflicts4: Blades Crossed

The blades lock! Whoever has more stamina (the attacker wins a tie) gains 1,
and the other loses 2. To decide, the system must hold *both* fencers at once.

This time it is the Rust compiler that objects: each `get_mut` borrows the
whole query mutably until you are done with the result. A query can instead
hand out several entities in one go, after checking that they are different:

```rust
if let Ok([mut a, mut b]) = query.get_many_mut([first, second]) {
    // `a` and `b` are both usable here
}
```

It returns an `Err` if an entity doesn't match the query, or if the same
entity is listed twice. A fencer cannot cross blades with themselves: then
(or if someone has left the hall) nothing should happen.

> **Your task.** Borrow both fencers at the same time.

Open [`exercises/08_conflicts/conflicts4.rs`](../../../exercises/08_conflicts/conflicts4.rs), and check it with:

```console
$ bevy-rustling run conflicts4
```

<details>
<summary>Hint</summary>

`fencers.get_many_mut([a, b])` returns a `Result` holding an array, which you
can take apart with `let Ok([mut x, mut y]) = .. else { return };`.

</details>

Further reading: [`Query::get_many_mut` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.get_many_mut).

## conflicts5: The Greedy Armourer

After the bout the armourer goes over every piece of equipment, fixing nicked
blades and dented masks, and notes the number of repairs in the `Workshop`
ledger. To rummage through anything at all, the system uses
`Query<EntityMut>`: mutable access to *every* component of each entity.

In Bevy a resource is also a component, living on an entity of its own. So
"every component of every entity" includes the ledger, which the system also
asks for with `ResMut`: `error[B0002]`. Narrowing the query with `With<...>`
does not help, as Bevy cannot rule out that a resource entity has that
component too. Every resource entity carries the marker `IsResource`, found at
`bevy::ecs::resource::IsResource`, and a filter can leave those out.

> **Your task.** Keep the `EntityMut` query, but stop it from grabbing resources.
> All of them, not just the ledger: whatever lives on a resource entity is none
> of the armourer's business.

Open [`exercises/08_conflicts/conflicts5.rs`](../../../exercises/08_conflicts/conflicts5.rs), and check it with:

```console
$ bevy-rustling run conflicts5
```

<details>
<summary>Hint</summary>

`Query` takes a filter as its second type argument. You want the entities
`Without` the marker that all resource entities have. Remember the `use` line.

</details>

Further reading: [`IsResource` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/resource/struct.IsResource.html).

## conflicts6: The Grand Final

Some parameters do more than fetch data: they decide whether the system runs.

* `Single<D, F>` runs only if exactly one entity matches.
* `Populated<D, F>` is a `Query` that runs only if at least one matches.
* `Option<Single<..>>` always runs, and is `None` instead of skipping.

A skip is *silent*: no panic, no log. That is handy when intended and baffling
when not. (`Single` is still a query, so the B0001 rule applies to it too.)

> **Your task.** Run the final. The rules for each system are:
>
> 1. `advance`: the Red and Blue fencers each step one metre towards the other.
> 2. `catch_breath`: *every* fencer regains 1 stamina.
> 3. `tick_clock`: the clock counts frames, but only while at least one fencer
>    is in the hall.
> 4. `announce`: every frame the herald says either `<name> is the champion!`
>    or, if there is no champion, `No champion yet.`

Open [`exercises/08_conflicts/conflicts6.rs`](../../../exercises/08_conflicts/conflicts6.rs), and check it with:

```console
$ bevy-rustling run conflicts6
```

<details>
<summary>Hint</summary>

`advance`: `Without`, as in the first duel. `catch_breath`: `Single` skips when
there are two matches; you want a parameter that accepts one or more, then a loop.
`tick_clock`: a `Populated<(), With<..>>` parameter you never read is enough.
`announce`: take `Option<Single<&Name, With<..>>>` and `match` on it.

</details>

Further reading: [`examples/ecs/fallible_params.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fallible_params.rs).

---

Next: [Puzzle: Game of Life](09-puzzle-life.md)
