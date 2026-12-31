<!-- Written by tools/gen_guide.py from exercises/18_puzzle_sokoban. Change the exercises, not this file. -->

# Puzzle: Sokoban

Build the crate-pushing puzzle Sokoban in four stages from everything in Part II.

The Part II capstone. You are the new keeper of a very small warehouse, and you
will build Sokoban, the classic crate-pushing puzzle, in four stages: load a
level from text, walk, push crates, win. Each file contains the finished code of
the stage before it, and each asks you to write a little more on your own.

No new Bevy features here: messages, observers, states, hierarchies and query
filters from the earlier chapters are all you need. There is no window and no
keyboard either. The tests send the moves, and draw the warehouse as text when a
rule is broken.

![Three small warehouses. In the first the square beyond the crate is free, so keeper and crate move. In the second another crate is behind it and nothing moves. In the third every goal has a crate and Solved is triggered.](../../images/guide/18_puzzle_sokoban.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## sokoban1: The Warehouse on Paper

Congratulations, you are the new warehouse keeper! Your job is Sokoban: push every
crate onto a goal, never pull, and never get stuck. Over four exercises you will
build the whole game. Today only the floor plan has arrived, drawn in plain text:

```text
#  wall        $  crate       *  crate standing on a goal
@  keeper      .  goal        +  keeper standing on a goal
```

Anything else is bare floor, and bare floor needs no entity at all.

A tile-based game does not need a 2D array of "cells". Each *thing* can be its own
entity with a `Pos` component, and two entities may share a `Pos`. That matters:
a goal has to stay put when the crate on top of it is pushed away, so `*` is not
some special kind of crate. It is a crate AND a goal, on the same square.

Everything in the level is a child of one `Warehouse` entity. Despawning a parent
despawns its children, so a single despawn clears the whole level.

> **Your task.** Finish `load_level`, which turns the text into entities.

Open [`exercises/18_puzzle_sokoban/sokoban1.rs`](../../../exercises/18_puzzle_sokoban/sokoban1.rs), and check it with:

```console
$ bevy-rustling run sokoban1
```

<details>
<summary>Hint</summary>

The wall shows the pattern: `commands.spawn((Marker, pos, inside.clone()))`.
Ask one question per kind of thing instead of one per symbol: "is there a crate
here?" is true for both `$` and `*`, and "is there a goal here?" is true for
three symbols. `matches!(symbol, 'a' | 'b')` reads nicely for that. Two answers
can be yes for the same square, and then you spawn two entities.

</details>

Further reading: [`examples/ecs/hierarchy.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/hierarchy.rs).

## sokoban2: One Step at a Time

The warehouse is built and the keeper is standing in it, frozen solid. Orders are
coming in over the radio ("Left! Up! Up!") but nobody is listening.

The game does not care *who* gives the orders: a keyboard, a replay file, or a test.
So a step is a `Move` message, and one system turns messages into motion. When you
add a keyboard later, this system will not change by a single line.

Two things to keep in mind:

* Several messages may arrive in the same frame. Handle all of them, in order, and
  judge each one from the square where the previous one left the keeper.
* Walls and keeper both have a `Pos`, and only one of those queries is mutable. Look
  at the filters that keep the two queries from conflicting.

> **Your task.** Fill in `move_keeper`. A step into a wall is ignored; the keeper stays
> put and waits for the next order.

Open [`exercises/18_puzzle_sokoban/sokoban2.rs`](../../../exercises/18_puzzle_sokoban/sokoban2.rs), and check it with:

```console
$ bevy-rustling run sokoban2
```

<details>
<summary>Hint</summary>

Loop over `moves.read()`. For each direction, compute the target square with
`keeper.step(*direction)`, then ask whether any wall has that same `Pos`
(`walls.iter().any(..)`). If so, `continue` with the next message: a `return`
would throw away the orders still waiting. Otherwise assign to `**keeper`.

</details>

Further reading: [`examples/ecs/message.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs).

## sokoban3: Put Your Back Into It

The keeper walks, the walls hold, and the crates are... ghosts. The keeper strolls
right through them. Time to give them some weight.

The rules of pushing:

1. Stepping towards a crate pushes it one square further in the same direction.
2. The keeper is strong enough for ONE crate. If another crate is behind it, nothing
   moves: neither the crates nor the keeper.
3. A crate cannot enter a wall. Again, nothing moves.
4. Goals are painted on the floor and never get in the way.

Think of it as looking two squares ahead: `target` is where the keeper wants to
stand, and the square beyond it is where a crate would have to go.

Now three queries want `Pos`, and two of them want to change it. Bevy refuses to run
a system whose queries *might* reach the same component mutably (error B0001), so
each pair needs filters proving that no entity can be in both. Rust has an opinion
as well: finish asking questions about the crates before you borrow one mutably.

> **Your task.** Teach `move_keeper` to push crates.

Open [`exercises/18_puzzle_sokoban/sokoban3.rs`](../../../exercises/18_puzzle_sokoban/sokoban3.rs), and check it with:

```console
$ bevy-rustling run sokoban3
```

<details>
<summary>Hint</summary>

The new query is `Query<&mut Pos, ..>` for entities with `Crate` and without
`Keeper`; the walls then also need `Without<Crate>`. In the loop, first work out
whether the square beyond the target is blocked by a wall or by any crate, and
keep the answer in a `bool`. Only then look for the crate on the target with
`crates.iter_mut().find(..)`. If there is one and the way is blocked, `continue`
before anything has moved.

</details>

Further reading: [Bevy's page on error B0001](https://bevy.org/learn/errors/b0001/).

## sokoban4: Closing Time

Crates slide, walls hold, and the keeper has worked all night, because nothing in
the game ever says "well done, go home". This is the last piece: winning.

Each tool from Part II gets the job it is best at:

```text
Move (message) -> move_keeper -> detect_win -> Solved (event) -> on_solved -> Phase
```

* `Move` is a *message*: a queue of orders, handled when the system gets to them.
* `Solved` is an *event*: it happens at one moment, and observers react right there.
  Anyone can listen (fanfare, high scores) without `detect_win` knowing about it.
* `Phase` is a *state*: it lasts, and it decides which systems run at all.

The rules of winning:

1. The level is solved when every goal has a crate on it. Spare crates don't matter.
   A warehouse without any goals is never solved.
2. `Solved` is triggered in the same frame as the winning push, exactly once, and
   reports how many steps the keeper took. A refused step is not a step.
3. `Solved` leads to `Phase::Solved`, and from then on the keeper ignores all orders.

> **Your task.** Work through the four TODOs, then watch the tests play a real level.

Open [`exercises/18_puzzle_sokoban/sokoban4.rs`](../../../exercises/18_puzzle_sokoban/sokoban4.rs), and check it with:

```console
$ bevy-rustling run sokoban4
```

<details>
<summary>Hint</summary>

1. `ResMut<Steps>`, increased right where the keeper's position is assigned.
2. `detect_win` needs `Commands`, the goals, the crates and `Res<Steps>`. An
   `all` over the goals with an `any` over the crates inside answers the
   question, but `all` is also true for an empty list! Then `commands.trigger`.
3. An observer is a system whose first parameter is `On<Solved>`. It can take
   `ResMut<NextState<Phase>>` next to it.
4. `.chain()` for the order, `.run_if(in_state(..))` on the whole tuple, and
   `add_observer`. If `Solved` fires again and again, check the run condition.

</details>

Further reading: [`examples/ecs/observers.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs), [`examples/state/states.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/states.rs).

---

Next: [The engine](../3-engine/README.md)
