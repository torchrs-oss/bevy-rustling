# Bevy Rustling

Learn the [Bevy](https://bevy.org) game engine (version 0.20) by fixing small
broken programs, in the spirit of [rustlings](https://github.com/rust-lang/rustlings).
Every exercise is headless: no window or GPU needed, just a terminal.

## Prerequisites

* A recent Rust toolchain from [rustup](https://rustup.rs) (Bevy 0.20 needs a current stable).
* `git` (used to reset exercises).
* Basic Rust: structs, traits, closures, borrowing. Do rustlings first if these are new.
* About 6 GB of free disk space for build output.
* On Linux, a C toolchain and linker (`build-essential` or your distro's equivalent).

## Start

Run these from the course folder:

```sh
cargo run -p bevy-rustling          # or: cargo install --path runner && bevy-rustling
```

The first check compiles Bevy, which takes a few minutes on a laptop. After that,
re-checking an exercise takes seconds.

## Watch mode

`bevy-rustling` (or `bevy-rustling watch`) picks the first unsolved exercise and tells you
which file to edit. Open that file in your editor, fill in the `TODO`s and save:
it is re-checked automatically. An exercise passes when it compiles and, depending
on its mode, its tests pass (`test`) or the program exits successfully (`run`).

| Key | Action |
|-----|--------|
| `n` | next exercise (once the current one passes) |
| `h` | hint |
| `l` | list all exercises |
| `r` | reset the current exercise (asks first) |
| `c` | check again |
| `q` | quit |

## Other commands

```sh
bevy-rustling list                 # progress table
bevy-rustling run <name>           # check one exercise
bevy-rustling hint <name>          # show its hint
bevy-rustling reset <name>         # restore the original file (discards your changes)
bevy-rustling solution <name>      # where the reference solution is (add --force to peek early)
```

With `cargo run`, put the command after `--`: `cargo run -p bevy-rustling -- list`.
Progress is stored in `.bevy-rustling-state.toml`; delete it to start over.

## Chapters

<!-- CHAPTERS -->
224 exercises in 37 chapters, meant to be solved in order. Three chapters are larger staged puzzles that pull a whole part together.


### Part I: Foundations

| # | Chapter | Exercises |
|---|---|---|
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
|---|---|---|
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
|---|---|---|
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
|---|---|---|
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

Writing exercises? See [AUTHORING.md](AUTHORING.md).
