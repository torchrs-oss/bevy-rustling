<!-- Written by tools/gen_guide.py from exercises/06_scheduling. Change the exercises, not this file. -->

# Ordering and System Sets

Say which system goes first with `before`, `after`, `chain` and system sets.

The dinner rush is here and your kitchen brigade is full of eager systems,
all working at once unless you tell them otherwise. Learn to say who goes
first: `before`, `after`, `chain`, sync points, system sets, the built-in
schedules and `chain_weak`.

Most tests in this chapter replay your kitchen with every undeclared order
shuffled, so "it worked when I ran it" is not good enough.

![Above, six kitchen systems in one schedule with no declared order. Below, the same systems grouped into the sets Prep, Cook and Serve, which are chained and so run left to right.](../../images/guide/06_scheduling.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## scheduling1: Light the Stove First

Welcome to the kitchen. The brigade is three systems: one lights the stove,
one cooks the soup, one serves it.

Listing systems in a tuple does NOT make them run in that order (or in any
particular order). Bevy may run unrelated systems in parallel, so if one
system must go first, you have to say so:

```rust
app.add_systems(Update, (eat.after(wash_hands), set_table.before(eat)));
```

The tests are a fussy inspector: they open your kitchen 64 times, each time
shuffling every order that you did not declare. It starts each visit with a
cold kitchen (`Kitchen::default()`) and runs only the `Update` schedule.

> **Your task.** The stove is lit, then the soup is cooked, then it is served,
> all three in `Update`.

Open [`exercises/06_scheduling/scheduling1.rs`](../../../exercises/06_scheduling/scheduling1.rs), and check it with:

```console
$ bevy-rustling run scheduling1
```

<details>
<summary>Hint</summary>

Two rules are enough: one between lighting and cooking, one between cooking
and serving. `.after(other_system)` goes right on a system inside the tuple.

</details>

Further reading: [`examples/ecs/nondeterministic_system_order.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs).

## scheduling2: The Burger Line

A burger is built from the bottom up: bun, patty, cheese, lettuce, bun.
The previous cook pinned up a few `.before`/`.after` notes, but not enough
of them, so some burgers leave the kitchen inside out.

When systems form one straight line, don't write the rules pair by pair.
Call `.chain()` on the tuple: each system runs after the one to its left.

```rust
app.add_systems(Update, (wash, chop, fry).chain()); // wash, then chop, then fry
```

> **Your task.** Make every burger come out in the right order. All five steps
> stay in `Update`, and each burger starts from an empty `Burger`.

Open [`exercises/06_scheduling/scheduling2.rs`](../../../exercises/06_scheduling/scheduling2.rs), and check it with:

```console
$ bevy-rustling run scheduling2
```

<details>
<summary>Hint</summary>

One call on the whole tuple does it, as long as the tuple is written from the
bottom of the burger to the top.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## scheduling3: The Ticket Rail

The waiter system hangs a `Ticket` entity on the rail for every order, and
the chef system calls them out. But `Commands` are only a to-do list: the
tickets don't exist until the commands are applied, at a "sync point".

Good news: when you order one system after another that uses `Commands`,
Bevy puts a sync point between them for you, so `.chain()`, `.before()` and
`.after()` let the second system see the new entities in the same frame.

Each also has an `_ignore_deferred` variant that orders the systems but
skips the sync point. Someone here thought that was a clever shortcut.

> **Your task.** The chef must call every `Ticket` on the rail in the
> frame its order was taken, with both systems staying in `Update`.

Open [`exercises/06_scheduling/scheduling3.rs`](../../../exercises/06_scheduling/scheduling3.rs), and check it with:

```console
$ bevy-rustling run scheduling3
```

<details>
<summary>Hint</summary>

`Commands` are applied at a sync point. One flavour of chaining inserts it
automatically, and the other deliberately doesn't.

</details>

Further reading: [`ApplyDeferred` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/struct.ApplyDeferred.html).

## scheduling4: Stations!

The brigade has grown. Each station registers its own systems, and no cook
wants to know the names of everyone else's. A `SystemSet` is a label for a
group of systems: order the labels once, and every member obeys.

```rust
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum Day { Morning, Evening }

app.configure_sets(Update, (Day::Morning, Day::Evening).chain()); // order the sets
app.add_systems(Update, (yawn, stretch).in_set(Day::Morning));    // join a set
```

> **Your task.** All prepping happens before any cooking, and all cooking
> before any serving. Inside one station, any order is fine. Other cooks may
> join a station later, so use the `KitchenSet` labels. Everything stays in
> `Update`.

Open [`exercises/06_scheduling/scheduling4.rs`](../../../exercises/06_scheduling/scheduling4.rs), and check it with:

```console
$ bevy-rustling run scheduling4
```

<details>
<summary>Hint</summary>

`app.configure_sets(Update, (..).chain())` orders the sets. In each station
function, `.in_set(..)` can be called on the whole tuple.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## scheduling5: Opening Hours

Some jobs don't need `.before`/`.after` at all: Bevy's built-in schedules
already run in a fixed order.

```text
first frame only:  PreStartup -> Startup -> PostStartup
every frame:       First -> PreUpdate -> Update -> PostUpdate -> Last
```

On the first frame the three startup schedules run before `First`.
(There are more schedules, for fixed timesteps and such, for later.)

The new apprentice wrote the timetable by guessing.

> **Your task.** Give each job its proper schedule. The comment above each job
> says when it must happen. Each of the eight schedules gets exactly one job.

Open [`exercises/06_scheduling/scheduling5.rs`](../../../exercises/06_scheduling/scheduling5.rs), and check it with:

```console
$ bevy-rustling run scheduling5
```

<details>
<summary>Hint</summary>

Read the comment above each job, then the two timetable lines in the header.
"Pre" comes before the ordinary one, "Post" after it.

</details>

Further reading: [`examples/ecs/startup_system.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/startup_system.rs).

## scheduling6: The Silent Bell

`.chain()` is strict: every station waits for the one before it, even a
porter with a mop who needs nothing from the cooks.

`.chain_weak()` keeps an order only between systems that *conflict*: one
writes data the other reads or writes (systems using `Commands` count too).
Everyone else is free to run in any order, even in parallel.

The catch: Bevy only sees the access written in system parameters. The cook's
bell here is an `AtomicBool`, rung through a shared `Res`. To Bevy, ringing
it and listening for it are two harmless reads. For a hidden dependency like
that, you still have to add a strict rule such as `.after(..)` yourself.

> **Your task.** Stop making unrelated cooks wait for each other, without ever
> letting the waiter miss the bell.

Open [`exercises/06_scheduling/scheduling6.rs`](../../../exercises/06_scheduling/scheduling6.rs), and check it with:

```console
$ bevy-rustling run scheduling6
```

<details>
<summary>Hint</summary>

`chain_weak()` replaces `chain()` on the sets. Then ask which two systems talk
through the bell, and give that pair its own `.after`.

</details>

Further reading: [`IntoScheduleConfigs::chain_weak` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.IntoScheduleConfigs.html#method.chain_weak).

## scheduling7: Dinner Is Served

The final service: a three-course dinner. Each course has a cooking system
that spawns a `Plate` with `Commands`, and a serving system that needs to
find that plate in the same frame.

Sets and ordering work together: order the *sets* to order the courses, and
order the *systems* inside a course to get cooking before serving.

Your mission, inside `kitchen`:
1. Declare a `SystemSet` enum named `Course` with the variants `Starter`,
   `Main` and `Dessert`, and make the courses run in that order in `Update`.
2. For each course, put its cook and serve systems in its set, cooking first.
3. `set_table` happens once, at startup.
4. `wash_up` happens every frame, after everything else (even jobs you don't
   know about that run after `Update`).

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/06_scheduling/scheduling7.rs`](../../../exercises/06_scheduling/scheduling7.rs), and check it with:

```console
$ bevy-rustling run scheduling7
```

<details>
<summary>Hint</summary>

Derive `SystemSet, Debug, Clone, PartialEq, Eq, Hash`. You need
`configure_sets` with `chain`, `(cook, serve).chain().in_set(..)` per course,
and two more schedules: one for once at the start, one for the very end.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

---

Next: [Plugins and App Structure](07-plugins.md)
