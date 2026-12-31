<a href="https://torchrs-oss.github.io/bevy-rustling">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/bevy-rustling-dark.svg">
    <img src="docs/images/bevy-rustling-light.svg" alt="bevy-rustling: animated slideshow of what the course is">
  </picture>
</a>

[![CI](https://github.com/torchrs-oss/bevy-rustling/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/torchrs-oss/bevy-rustling/actions/workflows/ci.yml)
[![Docs](https://github.com/torchrs-oss/bevy-rustling/actions/workflows/docs.yml/badge.svg?branch=main)](https://torchrs-oss.github.io/bevy-rustling)
[![Bevy 0.20](https://img.shields.io/badge/Bevy-0.20-c2551d)](https://docs.rs/bevy/0.20.1/bevy/)
[![Exercises](https://img.shields.io/badge/exercises-224-2c7a70)](#chapters)
[![Licence](https://img.shields.io/badge/licence-BSD--3--Clause-6b6357)](LICENSE)

**bevy-rustling** is a course for the [Bevy](https://bevy.org) game engine, version 0.20, in the manner of [rustlings](https://github.com/rust-lang/rustlings): 224 small programs that are wrong, which you correct one at a time in your own editor, with a terminal and no window or GPU.

- [What you will learn](#what-you-will-learn)
- [A quick look](#a-quick-look)
- [Getting started](#getting-started)
- [Watch mode](#watch-mode)
- [Other commands](#other-commands)
- [Chapters](#chapters)
- [What is not covered](#what-is-not-covered)
- [How the exercises are verified](#how-the-exercises-are-verified)
- [Contributing](#contributing)
- [Documentation](#documentation)
- [Licence](#licence)

## What you will learn

The course assumes basic Rust and no knowledge of Bevy. It has four parts:

- **Foundations.** Entities, components, systems, queries, resources, commands, the order in which systems run, and plugins.
- **Control flow and communication.** Run conditions, states, time, messages, observers, change detection, hierarchies and component hooks.
- **The engine.** Input, transforms, math, assets, cameras and sprites, UI, animation, reflection, scenes and background tasks.
- **Advanced ECS.** Your own system parameters, one-shot systems, direct access to the `World`, components made at run time, storage, custom schedules and sub-apps.

Three chapters are puzzles that you build in stages from what the chapters before them taught:

- **Game of Life** ends the first part. You finish with a glider that circles the world.
- **Sokoban** ends the second. You load a level from text, walk, push crates and win.
- **The dungeon** ends the course: a small roguelike with packs, armour, monsters, turns and a save game.

## A quick look

An exercise is one file. The comment at the top teaches one idea and sets the task, a `TODO` marks the code to change, and the tests below it decide when you are done. This is an excerpt from [`queries2.rs`](exercises/03_queries/queries2.rs):

```rust
//! A query takes a second type parameter, a *filter*, which narrows down which
//! entities match without fetching any data:
//!
//! * `With<Sheep>`                -- only entities that have `Sheep`
//! * `Without<Asleep>`            -- only entities that lack `Asleep`
//! * `(With<A>, Without<B>)`      -- a tuple means AND

// TODO: only sheep that are not asleep should walk.
fn walk_on(mut query: Query<&mut Position>) {
    for mut position in &mut query {
        position.0 -= 1;
    }
}

#[test]
fn only_waking_sheep_walk() {
    let mut app = App::new();
    app.add_systems(Update, walk_on);
    let world = app.world_mut();
    let awake = world.spawn((Sheep, Position(5))).id();
    let asleep = world.spawn((Sheep, Asleep, Position(5))).id();
    let gate = world.spawn(Position(5)).id();
    app.update();

    let at = |e| app.world().get::<Position>(e).unwrap().0;
    assert_eq!(at(awake), 4, "an awake sheep should step west");
    assert_eq!(at(asleep), 5, "a sleeping sheep must not move");
    assert_eq!(at(gate), 5, "only sheep walk: the gate must stay where it is");
}
```

As it ships, this code moves the sleeping sheep and the gate as well, so the test fails and says so.

## Getting started

You need:

- Rust 1.97.1 or newer, from [rustup](https://rustup.rs).
- `git`, which also restores an exercise when you reset it.
- On Linux, a C toolchain and linker: `build-essential`, or what your distribution calls it.
- Basic Rust: structs, traits, closures and borrowing. If these are new to you, do rustlings first.
- Disk space for build output: about 2 GB for Bevy, and 10 to 20 MB more for each exercise that you check, so about 6 GB for the whole course. On Windows, where Bevy is linked into every exercise, allow a little over 100 MB for each one.

Clone the course and start it:

```sh
git clone https://github.com/torchrs-oss/bevy-rustling
cd bevy-rustling
cargo run -p bevy-rustling
```

The first check compiles Bevy, which takes a few minutes on a laptop. After that, checking an exercise again takes seconds.

To type `bevy-rustling` instead of `cargo run -p bevy-rustling`, install the runner with `cargo install --path runner`. Run it from the course folder.

On Linux and macOS the runner builds Bevy once as a shared library, and every exercise links to it. Setting `BEVY_RUSTLING_DYNAMIC=0` links Bevy into each exercise instead, and `BEVY_RUSTLING_DYNAMIC=1` asks for the shared library on Windows. The build output of a chapter that you have finished can be deleted without compiling Bevy again: `cargo clean -p ch05_commands` does it for chapter 05.

## Watch mode

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/bevy-rustling-watch-dark.svg">
  <img src="docs/images/bevy-rustling-watch-light.svg" alt="bevy-rustling: animated session of the watch mode, in which an exercise fails, is corrected and passes">
</picture>

Without a command, `bevy-rustling` picks the first unsolved exercise, checks it and tells you which file to edit. Change the code and save the file, and it is checked again. An exercise passes when it compiles and its tests pass.

| Key | What it does |
| --- | --- |
| `n` | goes to the next exercise, once this one passes |
| `h` | shows the hint |
| `l` | lists all exercises |
| `r` | resets this exercise, after asking |
| `c` | checks again |
| `q` | quits |

Your progress is kept in `.bevy-rustling-state.toml`. Delete that file to start over; your changes to the exercises stay.

## Other commands

```sh
bevy-rustling list                 # every exercise, and whether it is done
bevy-rustling run <name>           # check one exercise
bevy-rustling hint <name>          # show its hint
bevy-rustling reset <name>         # restore the original file, discarding your changes
bevy-rustling solution <name>      # where its reference solution is, once you have solved it
```

`solution` takes `--force` if you want to look before you have solved the exercise. With `cargo run`, a command goes after `--`: `cargo run -p bevy-rustling -- list`.

## Chapters

<!-- CHAPTERS -->
224 exercises in 37 chapters, meant to be solved in order. Three chapters are larger staged puzzles that pull a whole part together.

### Part I: Foundations

| # | Chapter | Exercises |
| --- | --- | ---: |
| 00 | [Hello, ECS](exercises/00_intro) | 2 |
| 01 | [Entities and Components](exercises/01_components) | 6 |
| 02 | [Systems and the App](exercises/02_systems) | 6 |
| 03 | [Queries](exercises/03_queries) | 8 |
| 04 | [Resources and Locals](exercises/04_resources) | 6 |
| 05 | [Commands](exercises/05_commands) | 7 |
| 06 | [Ordering and System Sets](exercises/06_scheduling) | 7 |
| 07 | [Plugins and App Structure](exercises/07_plugins) | 5 |
| 08 | [Query Conflicts and Borrowing](exercises/08_conflicts) | 6 |
| 09 | [Puzzle: Game of Life](exercises/09_puzzle_life) | 4 |

### Part II: Control flow and communication

| # | Chapter | Exercises |
| --- | --- | ---: |
| 10 | [Run Conditions](exercises/10_run_conditions) | 5 |
| 11 | [States](exercises/11_states) | 7 |
| 12 | [Time and Timers](exercises/12_time) | 7 |
| 13 | [Messages](exercises/13_messages) | 6 |
| 14 | [Events and Observers](exercises/14_observers) | 8 |
| 15 | [Change Detection](exercises/15_change_detection) | 7 |
| 16 | [Hierarchies and Relationships](exercises/16_relationships) | 8 |
| 17 | [Required Components, Hooks, Immutability](exercises/17_lifecycle) | 7 |
| 18 | [Puzzle: Sokoban](exercises/18_puzzle_sokoban) | 4 |

### Part III: The engine

| # | Chapter | Exercises |
| --- | --- | ---: |
| 19 | [Input](exercises/19_input) | 5 |
| 20 | [Transforms](exercises/20_transforms) | 6 |
| 21 | [Math, Shapes, Curves, Color](exercises/21_math) | 7 |
| 22 | [Assets](exercises/22_assets) | 7 |
| 23 | [Cameras, Meshes, Sprites, Visibility](exercises/23_scene_parts) | 6 |
| 24 | [UI, Widgets, Picking](exercises/24_ui) | 7 |
| 25 | [Animation](exercises/25_animation) | 5 |
| 26 | [Reflection](exercises/26_reflection) | 7 |
| 27 | [Scenes: BSN and World Serialization](exercises/27_scenes) | 6 |
| 28 | [Tasks, Diagnostics, Logging](exercises/28_tasks) | 5 |

### Part IV: Advanced ECS

| # | Chapter | Exercises |
| --- | --- | ---: |
| 29 | [Custom System Params and Query Data](exercises/29_system_params) | 7 |
| 30 | [One-shot Systems, Callbacks, Errors](exercises/30_one_shot) | 6 |
| 31 | [Exclusive Systems and Direct World Access](exercises/31_world_access) | 7 |
| 32 | [Dynamic Components and Queries](exercises/32_dynamic) | 5 |
| 33 | [Storage, Archetypes, Parallelism](exercises/33_performance) | 6 |
| 34 | [Custom Schedules and Executors](exercises/34_schedules) | 6 |
| 35 | [Sub-apps and Extraction](exercises/35_render_world) | 5 |
| 36 | [Final Puzzle: The Dungeon Tick](exercises/36_puzzle_dungeon) | 5 |

The full map of what each chapter teaches is in [CURRICULUM.md](CURRICULUM.md).
<!-- /CHAPTERS -->

## What is not covered

The exercises have to run and be tested without a window, a GPU or an audio device. The course therefore leaves out:

- shaders, custom materials, the render graph and post-processing
- audio playback
- windows on a real screen, and gamepads
- loading glTF models

The chapters on cameras, meshes, sprites and UI teach the data that the renderer reads, and nothing is drawn. For the rest, continue with the [official Bevy examples](https://github.com/bevyengine/bevy/tree/v0.20.1/examples), which open a window.

## How the exercises are verified

One command checks the whole course, and CI runs it on every change:

```sh
cargo run -p bevy-rustling -- dev check
```

It fails unless all of this holds:

- Every reference solution compiles and passes.
- Every unsolved exercise fails, and does so by itself: one that hangs is an error.
- The tests are the same, byte for byte, in an exercise and in its solution.
- The files, the chapter's metadata and its Cargo targets agree, and every exercise has a hint.

## Contributing

[AUTHORING.md](AUTHORING.md) describes the files of a chapter, the rules that the check enforces and what makes a good puzzle. [CURRICULUM.md](CURRICULUM.md) says what each chapter teaches. For a mistake in an exercise, or a hint that did not help, open an [issue](https://github.com/torchrs-oss/bevy-rustling/issues).

After adding or renaming a chapter or an exercise, regenerate the list and the pictures on this page:

```sh
python3 tools/gen_readme_chapters.py
python3 tools/gen_readme_slides.py
```

## Documentation

- [The guide](https://torchrs-oss.github.io/bevy-rustling): the course as a website. Its pages are in [`docs/guide`](docs/guide/README.md).
- [CURRICULUM.md](CURRICULUM.md): the map of the course.
- [AUTHORING.md](AUTHORING.md): how to write a chapter.
- [Bevy 0.20 API documentation](https://docs.rs/bevy/0.20.1/bevy/): what the exercises link to for further reading.

## Licence

bevy-rustling is under the BSD 3-Clause licence; see [LICENSE](LICENSE).

[Bevy](https://github.com/bevyengine/bevy) is a separate project under its own licence, MIT or Apache 2.0. This course is not affiliated with it or endorsed by it.
