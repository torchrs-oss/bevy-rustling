<!-- Written by tools/gen_guide.py from exercises/00_intro. Change the exercises, not this file. -->

# Hello, ECS

Start an app, choose which systems it runs, and spawn an entity with components.

Welcome to bevy-rustling! Bevy is a data-driven game engine built on an
Entity Component System (ECS). In this first chapter you will start an App,
evict a troublesome System, and give a hero something to live for.

Fix the file named below, save it, and watch the result. Press `h` if stuck.

![An App holds two schedules and a World. Startup runs spawn_hero once, which adds an entity with Hero and Health(100). Update runs report every frame, and report reads the entity's Health.](../../images/guide/00_intro.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## intro1: The Gremlin in the Schedule

Welcome to bevy-rustling! Bevy is a game engine built around ECS:

* `World`: the big box that holds all your game data.
* `Entity`: just an ID ("thing number 42").
* `Component`: a piece of data stuck onto an entity (position, health, ...).
* `System`: a plain Rust function that reads and changes that data.
* `App`: owns the World and decides which systems run, and when.

This app adds one friendly system to the `Startup` schedule, which runs once
when the app begins. Unfortunately a gremlin snuck a second one in, and it
crashes the game before anyone can play it.

> **Your task.** Evict the gremlin so the app greets you and exits cleanly.
> The friendly greeting must stay on the `Startup` schedule.
> (There is no window here: every exercise is "headless" and runs in your terminal.)

Open [`exercises/00_intro/intro1.rs`](../../../exercises/00_intro/intro1.rs), and check it with:

```console
$ bevy-rustling run intro1
```

<details>
<summary>Hint</summary>

Look at what is passed to `add_systems`. A system only runs if it is added to
a schedule, so what happens if the troublemaker is simply not in the list?

</details>

## intro2: A Hero Needs Health

An `Entity` on its own is just an ID. It becomes *something* when you stick
`Component`s on it. Components are ordinary structs with `#[derive(Component)]`.
`commands.spawn(...)` creates an entity, and a tuple spawns it with several
components at once: `commands.spawn((A, B))`.

Our hero exists, but has no `Health`. A hero without health is just a rumour.

> **Your task.** Spawn the hero with `Health(100)`.

Open [`exercises/00_intro/intro2.rs`](../../../exercises/00_intro/intro2.rs), and check it with:

```console
$ bevy-rustling run intro2
```

<details>
<summary>Hint</summary>

`commands.spawn` accepts a tuple of components, so one call can give the
entity both `Hero` and a `Health` value.

</details>

---

Next: [Entities and Components](01-components.md)
