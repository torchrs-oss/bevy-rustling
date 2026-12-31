<!-- Written by tools/gen_guide.py from exercises/02_systems. Change the exercises, not this file. -->

# Systems and the App

Write functions that Bevy can run, add them to a schedule, and step an app one frame at a time.

Up in the attic sits Tock, a clockwork automaton that has stopped working.
Repair it by learning what drives a Bevy app: systems are plain functions,
schedules decide when they run, and each `app.update()` plays one frame.
You will also build systems from closures and decode the compiler's
"not a valid system" complaint.

![Four frames side by side. Startup runs build_tock in the first frame only. Update runs walk in all four, and the component Steps counts 1, 2, 3, 4.](../../images/guide/02_systems.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## systems1: The Gear That Would Not Turn

Meet Tock, a clockwork automaton who has been gathering dust in an attic.
You wind the key, Tock just stares. Somewhere a gear is not turning.

In Bevy a *system* is nothing special: a plain Rust function whose parameters
say what it needs from the World. `Query<&mut Gear>` means "lend me every
`Gear` component, I want to change them".

Writing the function is only half the job. It never runs until the `App` is
told about it, and in which *schedule* it belongs:

```rust
app.add_systems(Update, my_system); // `Update` runs once every frame
```

`app.update()` runs exactly one frame.

> **Your task.** Make Tock's gear turn on every frame.

Open [`exercises/02_systems/systems1.rs`](../../../exercises/02_systems/systems1.rs), and check it with:

```console
$ bevy-rustling run systems1
```

<details>
<summary>Hint</summary>

`assemble` already registers one system with `add_systems`. Do the same for `turn_gear`, but in the schedule that runs every frame.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## systems2: An Attic Full of Tocks

Tock moves! But something is very wrong: every tick of the clock, another
brand new Tock appears, and none of them has a heartbeat.

Each system is added to a schedule, and the schedule decides *when* it runs:

* `Startup`: once, during the very first `app.update()`, before `Update`.
               Perfect for building things.
* `Update`: once on every `app.update()`, the first one included.
               Perfect for things that keep happening.

```rust
app.add_systems(Startup, build_the_stage)
    .add_systems(Update, dance);
```

> **Your task.** Build exactly one Tock, and let its heart tick every frame.

Open [`exercises/02_systems/systems2.rs`](../../../exercises/02_systems/systems2.rs), and check it with:

```console
$ bevy-rustling run systems2
```

<details>
<summary>Hint</summary>

Ask of each system: should this happen once, or every frame? `Startup` is for once, `Update` is for every frame.

</details>

Further reading: [`examples/ecs/startup_system.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/startup_system.rs).

## systems3: Turn the Crank

Tock has no battery. It moves only while somebody turns the crank, and each
turn of the crank is one *frame*.

An `App` is just a value you own. Nothing in it happens by itself:

* `app.update()` runs one frame: every `Update` system gets one run (and on
  the first frame, the `Startup` systems go first).
* `app.run()` hands the whole app over to its "runner", which decides how
  many frames to play. A game calls it once, at the end of `main`.

Calling `update` yourself gives you total control of time, which is exactly
how the tests in this course watch your game, one frame at a time.

> **Your task.** The crank is slipping. However many turns are asked for, Tock
> only gets one. Make `crank` play exactly `turns` frames.

Open [`exercises/02_systems/systems3.rs`](../../../exercises/02_systems/systems3.rs), and check it with:

```console
$ bevy-rustling run systems3
```

<details>
<summary>Hint</summary>

One `app.update()` is one frame. A plain Rust `for` loop over `0..turns` is all the gearbox you need.

</details>

Further reading: [`App::update` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/app/struct.App.html#method.update).

## systems4: Springs and Arms

Tock waves, but always at the same lazy speed, even when the springs are
wound tight (or not there at all!). The arm system never looks at them.

A system can ask for as many things as it likes: just add parameters. Bevy
reads the parameter list and hands each one over when it runs the system.

```rust
fn paint(brushes: Query<&Brush>, mut walls: Query<&mut Wall>) {
    //   read the brushes          change the walls
}
```

`&T` borrows a component to read it, `&mut T` to change it. The order of the
parameters does not matter, and nothing needs changing in `add_systems`.

> **Your task.** Every frame, each arm must rise by the total tension of all
> the springs. No springs, no movement.

Open [`exercises/02_systems/systems4.rs`](../../../exercises/02_systems/systems4.rs), and check it with:

```console
$ bevy-rustling run systems4
```

<details>
<summary>Hint</summary>

Give `drive_arms` a second parameter, a read-only `Query` of `Spring`. Then, for each arm, add up the springs instead of adding 1.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## systems5: The Gear Factory

Tock needs a small gear (1 tooth per frame) AND a big one (10 teeth per
frame) driving the same dial. Writing a new function for every size of gear
would fill the whole workshop.

Closures can be systems too. So a normal function can *build* a system,
and the closure it returns remembers the settings it captured:

```rust
fn greeter(name: &'static str) -> impl FnMut() {
    move || println!("Hello, {name}")
}
app.add_systems(Update, (greeter("Ada"), greeter("Grace")));
```

A closure system takes parameters like any other system, but you have to
write their types: `move |mut dials: Query<&mut Dial>| { ... }`.
Note that `greeter("Ada")` is *called* here: what gets added is its result.

> **Your task.** Make the factory respect `teeth`, then fit both gears.

Open [`exercises/02_systems/systems5.rs`](../../../exercises/02_systems/systems5.rs), and check it with:

```console
$ bevy-rustling run systems5
```

<details>
<summary>Hint</summary>

Use `teeth` inside the closure; it needs `move` to take the value with it. Then add `gear(10)` the same way `gear(1)` is added.

</details>

Further reading: [`examples/ecs/system_closure.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_closure.rs).

## systems6: The Grand Chime

The town wants Tock in the clock tower by noon. The apprentice wrote a
bell striker, and the compiler threw it straight back:

```text
error[E0277]: `...` does not describe a valid system configuration
```

That is how Bevy says "this function is not a system". Bevy can only run a
function if it knows how to supply *every* parameter from the World:
`Query<..>` and `Commands` are fine. A bare `&mut Bell`, a `u32` or a
`String` is not, because nobody is there to pass it in. The error shows the
function's signature, so check its parameters one by one.

To create entities, take `mut commands: Commands` and call
`commands.spawn((A, B, C))`.

Several systems can share a schedule, listed one at a time or as a tuple:
`app.add_systems(Update, (wash, rinse, spin));`. A tuple does not promise
any order.

> **Your task.** Finish Tock. After assembly there is exactly ONE automaton
> entity, with a `Hand`, a `Bell` and an `Oil` gauge, all starting at 0.
> Every frame:
>
> * the hand moves forward one hour, and after 11 comes 0 again;
> * the bell strikes once;
> * the automaton receives 3 drops of oil (an `oil_can` can do that).

Open [`exercises/02_systems/systems6.rs`](../../../exercises/02_systems/systems6.rs), and check it with:

```console
$ bevy-rustling run systems6
```

<details>
<summary>Hint</summary>

A system cannot take `&mut Bell`; take a `Query<&mut Bell>` and loop over it. Then you need a `Startup` system that spawns one entity with all three components, an `Update` system for the hand (`% 12` wraps it), and `oil_can(3)`.

</details>

Further reading: [`system` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/index.html).

---

Next: [Queries](03-queries.md)
