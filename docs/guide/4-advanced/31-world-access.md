<!-- Written by tools/gen_guide.py from exercises/31_world_access. Change the exercises, not this file. -->

# Exclusive Systems and Direct World Access

Work on the whole `World` at once in exclusive systems, and borrow it in pieces.

Ordinary systems see the stage from the audience. You are the stage manager, and you
work behind the curtain, where you can reach everything at once: scenery, costumes,
cue sheet and fuse box. This chapter hands you the `World` itself. You will learn to
borrow it in pieces, to use queries and commands inside exclusive code, what hooks and
observers get instead, and how to show a query to a helper through a lens. With this
power comes a price: while you hold the whole world, nobody else can work.

![Three worker threads over time. Ordinary systems run side by side. Then change_scene, which takes the whole World, runs alone across all three lanes. After it the others run in parallel again.](../../images/guide/31_world_access.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## world_access1: The Whole Stage to Yourself

You are the stage manager. While the curtain is down you have seconds to clear
away the old scenery, push on the new, and write the number of pieces on stage
into the stage book. The book is always wrong: it is filled in while the
stagehands are still holding your *orders*, before anything has moved.

`Commands` are orders for later. A system may instead ask for the world itself:

```rust
fn blackout(world: &mut World) {
    let lamp = world.spawn(Lamp).id();     // exists on the very next line
    world.despawn(lamp);                   // and now it does not
    world.resource_mut::<Dimmer>().0 = 0;
}
```

This is an **exclusive system**. You schedule it like any other, and everything
it does happens at once. The price: `&mut World` covers *everything*, so it cannot
be combined with `Query` or `Res` parameters, and no other system can run at the
same time. Use it when you need the power, not by default.

You make queries by hand: `world.query::<D>()` or `world.query_filtered::<D, F>()`
gives you a query state, and `.iter(world)` runs it. While you iterate, the world
is borrowed, so `collect()` the entities before you despawn any of them.

> **Your task.** Turn `change_scene` into an exclusive system, so the book is right.

Open [`exercises/31_world_access/world_access1.rs`](../../../exercises/31_world_access/world_access1.rs), and check it with:

```console
$ bevy-rustling run world_access1
```

<details>
<summary>Hint</summary>

Start with the signature `fn change_scene(world: &mut World)`; the compiler then lists
every line that has to change. `world.query_filtered::<Entity, (..)>().iter(world)`
replaces the first query: collect it into a `Vec` so the borrow ends. Store the final
count in a variable before you reach for `world.resource_mut`.

</details>

Further reading: [`World` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html).

## world_access2: Thirty-Second Quick Change

In the wings an actor climbs out of one costume and into the next. The old one,
hand-sewn and irreplaceable, belongs in the laundry basket. At the moment it is
thrown on the floor and swept away, and the actor walks on in underwear.

You know `EntityCommands`, from `commands.entity(e)`. With direct access to the
world there is a stronger sibling, `EntityWorldMut`:

|                   | `EntityCommands`     | `EntityWorldMut`                |
|-------------------|----------------------|---------------------------------|
| you get it from   | `commands.entity(e)` | `world.entity_mut(e)`           |
|                   | `commands.spawn(..)` | `world.spawn(..)`               |
| insert, remove    | later                | now                             |
| read the entity   | no                   | `get::<T>()`, `contains::<T>()` |
| give back a value | no                   | `take::<T>() -> Option<T>`      |

`remove` destroys the component; `take` removes it and hands it to you. An
`EntityWorldMut` also reaches resources, with `resource_mut::<R>()`.

The two work together. An ordinary system can queue a function that takes an
`EntityWorldMut`: `commands.entity(e).queue(function)`. It runs, with full power,
when the commands are applied. `call_changes` below does that.

> **Your task.** Write `quick_change` so that no costume is lost. (A `Costume` cannot
> be cloned, so there is no way around moving it.)

Open [`exercises/31_world_access/world_access2.rs`](../../../exercises/31_world_access/world_access2.rs), and check it with:

```console
$ bevy-rustling run world_access2
```

<details>
<summary>Hint</summary>

`actor.take::<UpNext>()` returns an `Option<UpNext>`, and `let Some(UpNext(new)) = ..
else { return }` unpacks it. Inserting over an existing `Costume` destroys the old
one, so `take` that first. `actor.resource_mut::<Laundry>()` finds the basket.

</details>

Further reading: [`EntityWorldMut` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.EntityWorldMut.html).

## world_access3: The Vanishing Cue Sheet

The cue sheet lists everything that must happen tonight, and each cue may do
anything at all to the world: it is a function taking `&mut World`. So here is a
riddle. The cue sheet is a resource, it lives *in* the world. How do you read the
sheet while giving the whole world away to a cue? The borrow checker says no.

The stage manager's answer was to take the sheet out of the world, call the cue,
and put the sheet back. That works, until somebody shouts "Hold!" and the system
returns early. The sheet is gone, and the show never resumes.

`World::resource_scope` does this trick properly. It lifts the resource out, hands
your closure both halves, and puts the resource back when the closure ends, no
matter how it ends:

```rust
world.resource_scope(|world, mut score: Mut<Score>| {
    // `world` is everything except `Score`: use both freely
    score.0 += world.query::<&Coin>().iter(world).count();
});
```

"No matter how" includes `return`, `?` and even a panic. Two things to know:

* While the scope is open, the resource is *not* in the world. Asking for
  `world.resource::<Score>()` in there panics.
* Going out and in again counts as an insertion, so to change detection the
  resource looks added and changed after every scope.

> **Your task.** Rewrite `call_next_cue` with `resource_scope`.

Open [`exercises/31_world_access/world_access3.rs`](../../../exercises/31_world_access/world_access3.rs), and check it with:

```console
$ bevy-rustling run world_access3
```

<details>
<summary>Hint</summary>

The body of the function barely changes: it moves into a closure
`|world, mut sheet: Mut<CueSheet>| { .. }` passed to `world.resource_scope`. A `return`
in the closure only leaves the closure. Removing and inserting is no longer your job.

</details>

Further reading: [`World::resource_scope` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.resource_scope).

## world_access4: The Understudies

An actor has fallen ill! You send in an understudy, then immediately reprint the
programme with the number of understudies playing. Reprinting looks at the world
after the change, so the system is exclusive. But illness is reported by message,
and a `MessageReader` is a system parameter: how do you get one from a `&mut World`?

With `SystemState`. It holds whatever a system would keep for its parameters:

```rust
fn audit(world: &mut World, state: &mut SystemState<(Query<&Coin>, Commands)>) -> Result {
    let (coins, mut commands) = state.get_mut(world)?;  // borrow the parameters
    commands.spawn(Receipt(coins.iter().count()));      // use them
    state.apply(world);                                 // carry out the commands
    Ok(())                                              // `world` is free again
}
```

Two things that Bevy does for ordinary systems are now up to you:

* **Apply.** Commands from a `SystemState` go nowhere until you call `apply`.
* **Remember.** The state is the memory: which messages were read, what `Changed`
  has already seen. A state made with `SystemState::new(world)` remembers nothing.
  Taken as a `&mut SystemState<..>` parameter, as above, Bevy keeps it between runs.

> **Your task.** `send_understudies` gets both wrong. No understudy ever arrives, and
> once they do, you will find that every illness is reported twice. (Others read the
> reports too, so do not take the messages away.)

Open [`exercises/31_world_access/world_access4.rs`](../../../exercises/31_world_access/world_access4.rs), and check it with:

```console
$ bevy-rustling run world_access4
```

<details>
<summary>Hint</summary>

`state` can be the second parameter of the system: `&mut SystemState<(..)>` with the same
tuple inside. Then the line with `SystemState::new` goes away. Call `state.apply(world)`
after the loop, when `reports` and `commands` are no longer needed.

</details>

Further reading: [`SystemState` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.SystemState.html).

## world_access5: Fuse Box

The rain machine drips on the lamps, and the mains supply has surges. In both cases
a lamp blows: it goes dark, its circuit carries less load, and a puff of smoke
appears. The first is noticed by a component hook, the second by an observer.

An observer would love to have `&mut World`, but Bevy refuses. Hooks and observers
run *in the middle* of some other change to the world. If they could spawn or
despawn right there, they would saw off the branch that the world is sitting on.

What they can have is a `DeferredWorld`: everything except structural changes.

* now: `get::<T>(e)`, `get_mut::<T>(e)`, `resource_mut::<R>()`, `trigger(..)`
* later: spawn, despawn, insert and remove, through `world.commands()`

You met it as the first argument of hooks. It is also a system parameter, so
observers can ask for one. That makes it the ideal type for a helper which both of
them call. (Someone with a `&mut World` can call it too: `(&mut world).into()`.)

> **Your task.** Give the observer a parameter it is allowed to have, then write the
> shared helper `blow_lamp`.

Open [`exercises/31_world_access/world_access5.rs`](../../../exercises/31_world_access/world_access5.rs), and check it with:

```console
$ bevy-rustling run world_access5
```

<details>
<summary>Hint</summary>

Replace `&mut World` in `on_surge` by `DeferredWorld`. In `blow_lamp`, the `Mut<Lamp>` from
`world.get_mut::<Lamp>(..)` borrows the world: copy `watts` and `circuit` out of it before
you ask for the `Circuit`. The smoke goes through `world.commands()`.

</details>

Further reading: [`DeferredWorld` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.DeferredWorld.html).

## world_access6: Weight Limits

Two safety checks before the show: how much stands on the trapdoor, and how hard the
ropes above the stage are pulling. The formulas come from the safety inspector as
two helper functions, and the report accepts only `Kilos` that they have worked out.
But helpers are fussy:
`total_weight` wants a `Query<&Weight>`, and your system has a
`Query<(&Name, &Weight), With<OnTrapdoor>>`. That is a different type.

Adding a second, plain `Query<&Weight>` parameter is a trap: it matches *everything*
with a weight, on the trapdoor or not. You want your own query, seen through a lens
that shows less of each entity:

```rust
fn system(mut heroes: Query<(&Health, &Name), With<Hero>>) {
    let mut lens = heroes.transmute_lens::<&Health>();
    average(lens.query());      // a Query<&Health>, still only over heroes
}
```

A `QueryLens` can also show more, by joining two queries. The result covers the
entities found in *both*:

```rust
let mut lens: QueryLens<(&Health, &Armor)> = healths.join(&mut armors);
defence(lens.query());
```

A lens can never reach data that the original queries did not ask for: that panics.
Making one costs a little work, so make it once per system, not once per entity.

> **Your task.** Feed both helpers through lenses. Leave the helpers as they are, and
> do not add any queries. In `check_ropes`, the two queries that are there must do.

Open [`exercises/31_world_access/world_access6.rs`](../../../exercises/31_world_access/world_access6.rs), and check it with:

```console
$ bevy-rustling run world_access6
```

<details>
<summary>Hint</summary>

`standing.transmute_lens::<&Weight>()` gives a lens, and `.query()` on it is what the
helper wants. For `join`, write the type of the result on the variable, so that Bevy
knows what to show: `QueryLens<(&Weight, &Ropes)>`. A lens in a variable must be `mut`.

</details>

Further reading: [`Query::transmute_lens` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.transmute_lens).

## world_access7: Opening Night

The house is full and the script is in your hands. You call cue after cue, and each
one must be finished before the next begins: an actor who enters on cue 3 has to be
there to bow on cue 4, in the same frame. A job for an exclusive system.

You have all the tools but one. Some cues are already written, as ordinary systems
with queries and commands. There is no need to rewrite them:

```rust
use bevy::ecs::system::RunSystemOnce;
let coins: usize = world.run_system_once(count_coins)?;
```

`run_system_once` runs a system right now, applies its commands, and gives you what
it returned, or a `RunSystemError`. It builds the system from scratch each time, so a
`Local` or a `MessageReader` in it starts empty. For a system that must remember,
use a registered system or a `SystemState`.

> **Your task.** Write `run_show`. Every frame it performs the cues of the `Script`
> from `next` onwards, until it has performed an `Interval` or reached the end:
>
> | cue                  | what happens                                               |
> |----------------------|------------------------------------------------------------|
> | `Enter(role)`        | spawn an actor: a `Role` with a `Costume` named "plain"    |
> | `Exit(role)`         | despawn that actor; if there is none, add the line         |
> |                      | "\<role> missed the exit" to the `Review`                   |
> | `SwapCostumes(a, b)` | the two actors trade costumes (both are on stage)          |
> | `ChangeScenery`      | run the system `change_scenery`                            |
> | `Bow`                | run the system `take_a_bow`, and add the line              |
> |                      | "\<n> took a bow" to the `Review`, where n is its result    |
> | `Interval`           | stop for this frame; the next frame goes on after it       |

Open [`exercises/31_world_access/world_access7.rs`](../../../exercises/31_world_access/world_access7.rs), and check it with:

```console
$ bevy-rustling run world_access7
```

<details>
<summary>Hint</summary>

Build it one cue at a time; each kind has its own test. Frame: `world.resource_scope(|world,
mut script: Mut<Script>| { .. Ok(()) })` around a `while script.next < script.cues.len()`
loop. Copy the index and advance `next` first, then `match &script.cues[index]`, so that
`Interval` can simply `break`. For the swap, `take` both costumes before inserting either.
Inside the closure, `?` works on `run_system_once`, because the closure returns a `Result`.

</details>

Further reading: [`RunSystemOnce` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.RunSystemOnce.html).

---

Next: [Dynamic Components and Queries](32-dynamic.md)
