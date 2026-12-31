# Authoring contract

Read this before adding a chapter. `bevy-rustling dev check` enforces most of it.
Bevy 0.20 renamed a lot: **check APIs against the Bevy v0.20.1 source and examples (clone https://github.com/bevyengine/bevy at tag `v0.20.1`)
before writing code; do not trust memory.** `exercises/00_intro` is the model chapter.

## Layout

```
exercises/NN_slug/Cargo.toml     package `chNN_slug`
exercises/NN_slug/chapter.toml   single source of metadata
exercises/NN_slug/<name>.rs      what the learner edits (unsolved)
solutions/NN_slug/<name>.rs      reference solution (same file name)
support/                         shared headless scaffolding (see "The support crate")
```

Start with `cargo run -p bevy-rustling -- dev new-chapter 07_observers --title "Observers"`;
it creates a valid chapter with a placeholder exercise. Stay inside your two
directories: never edit the root `Cargo.toml`, the runner or another chapter.

**One broken manifest breaks every cargo command for everyone.** Create both
`.rs` files *before* adding their `[[bin]]` entries, and delete the entries
before (or together with) the files.

`Cargo.toml` (the only dependency is `bevy`, plus the support crate below if the chapter
needs it; no extra features or dev-dependencies):

```toml
[package]
name = "ch07_observers"
version = "0.1.0"
edition.workspace = true
publish = false
autobins = false

[dependencies]
bevy = { workspace = true }

[lints.rust]
warnings = { level = "allow", priority = -1 }   # learners see errors, not noise

[[bin]]
name = "observers1"
path = "observers1.rs"

[[bin]]
name = "observers1_sol"
path = "../../solutions/07_observers/observers1.rs"
```

`chapter.toml` (unknown keys are rejected):

```toml
title = "Observers"
intro = """Shown when the learner enters the chapter. A few short lines."""

[[exercise]]          # order here is the order learners see
name = "observers1"   # [a-z][a-z0-9_]*, unique across ALL chapters, no `_sol` suffix
mode = "test"         # "test" (default) | "run" | "compile"
hint = """Shown on `h`. Point at the idea, don't paste the answer."""
```

| mode | passes when |
|------|-------------|
| `test` | compiles and `cargo test --bin <name>` passes |
| `run` | compiles and `cargo run --bin <name>` exits 0 |
| `compile` | compiles |

## Anatomy of an exercise file

1. `//!` header: puzzle story, the concept in a few lines, the mission.
2. Code with `// TODO` comments at the gaps.
3. `fn main()` (a small demo that works once solved).
4. For `mode = "test"`, this exact line, then `#[cfg(test)] mod tests`:

```rust
// ---- Do not edit below this line: the tests are the puzzle's lock ----
```

## The support crate

`support/` (package `bevy_rustling_support`, imported as `support`) holds bulky headless
stand-ins, so that the tests, which are the learner's specification, are not buried below
them. It has one module per chapter that needs one:

* `support::assets` (chapter 22): `Depot`, an asset source in memory whose files can be held
  back; `run_until`, which steps an app until something has loaded; `TextLoader<A>`.
* `support::ui` (chapter 24): `app(width, height)` with a UI camera and no window; `rect`,
  `find`, `find_named`, `read_text`; input with `click`, `press`, `move_to`, `release`, `tap`.

To use it, add `bevy_rustling_support = { workspace = true }` below `bevy` in the chapter's
`Cargo.toml` and write e.g. `use support::assets::{Depot, run_until};`.

Use it only for scaffolding that is long **and** not the lesson. A few lines of test setup
stay in the exercise, and so does anything the chapter teaches. Say in the first exercise
that uses it what the helpers do. The crate depends on nothing but `bevy`, its docs are
written for a curious learner, and it has its own tests
(`cargo test -p bevy_rustling_support`). Changing it affects every chapter that uses it:
run `dev check` on those.

## Rules checked by `dev check`

* The chapter depends on `bevy` and, optionally, `bevy_rustling_support`; nothing else.
* `[[bin]]` entries match `chapter.toml` exactly (`<name>` and `<name>_sol`, paths as above).
* Every `.rs` file in your two directories is a listed exercise; names are globally unique.
* Title, intro and every hint are non-empty; the exercise contains `TODO`.
* `test` mode has the marker and at least one `#[test]` below it.
* From the marker to end of file, exercise and solution are **byte-identical**
  (so put anything the tests need either below the marker or in code both share).
* The solution **passes** and the unsolved exercise **fails** (compile error, failing
  test or panic). Exercises are stopped after 60 s, and a hang counts as a violation.

## Good puzzles (not checked, still required)

* Unsolved code fails for the reason the puzzle is about. Look with `dev check -v`.
* The tests should reject lazy workarounds (hard-coded answers, deleting the system).
* Tests exercise the learner's own functions/plugins. Deterministic: no real sleeps,
  no dependence on system order you didn't declare, network, or wall-clock time.
* In `run` mode remember `MinimalPlugins` **loops forever** unless something writes
  `AppExit` or you use `ScheduleRunnerPlugin::run_once()`. A `run` puzzle is a weak
  lock (anything that exits 0 passes); prefer `test`.
* Short, friendly, one new idea per exercise.

## Commands

```sh
# one exercise (fastest loop)
cargo test -p ch07_observers --bin observers1_sol      # or: cargo run -p ... for run mode
cargo test -p ch07_observers --bin observers1          # must fail
cargo run -p bevy-rustling -- run observers1
# one chapter (do this before you finish; -v shows why each unsolved exercise fails)
cargo run -p bevy-rustling -- dev check --chapter 07_observers -v
# everything
cargo run -p bevy-rustling -- dev check
```

On Linux and macOS the runner builds Bevy as a shared library (`--features
bevy/dynamic_linking`), which keeps an exercise to a few megabytes and halves relink
time. `BEVY_RUSTLING_DYNAMIC=0` turns it off; `=1` turns it on for Windows. A full
`dev check` leaves about 8 GB in `target`.

Build times on the 72-core build host: first build about 65 s, then about 1.5 s to
rebuild and relink one exercise (0.75 s dynamic). Expect several minutes for the
first build on a laptop. Parallel cargo runs are safe; they queue on cargo's lock.
Don't run `cargo clean`, and don't override profiles or `CARGO_TARGET_DIR`.

## What Bevy you have

Enabled (see the commented list in the root `Cargo.toml`): ECS, app, tasks, time,
input (keyboard, mouse, gamepad, touch, gestures), states, messages/observers, log,
reflect (incl. functions), serialize, `extract`, assets, `bsn!` scenes, world
serialization, transform, math, color, curve, image, mesh, shader and material
types, camera, light, window components, sprite, animation, gizmo API, text, UI,
UI widgets, input focus, picking (mesh/sprite/UI).

**Not available:** a window, GPU or audio device; `bevy_render`, `sprite_render`,
`pbr`, `ui_render`, core pipeline, `bevy_audio`, winit, gilrs, glTF, dev tools,
remote protocol. Don't write exercises about rendering or audio playback.
(`bevy_render` was left out on purpose: with it, `DefaultPlugins` panics headless.)

## Headless idioms (compiled and run against 0.20.1)

Bare world, no app:

```rust
let mut world = World::new();
let e = world.spawn((Pos(0.0), Vel(2.0))).id();
let mut schedule = Schedule::default();
schedule.add_systems(movement);
schedule.run(&mut world);
assert_eq!(world.get::<Pos>(e).unwrap().0, 2.0);

// or a single system: `use bevy::ecs::system::RunSystemOnce;`
world.run_system_once(movement).unwrap();
let mut q = world.query::<&Pos>();        // needs &mut World to create
let pos = q.single(&world).unwrap();      // also q.iter(&world)
```

An app, stepped by hand:

```rust
let mut app = App::new();
app.add_plugins(MinimalPlugins).add_systems(Update, movement);
app.update();                              // one frame; runs Startup the first time
let mut q = app.world_mut().query::<(Entity, &Pos)>();
let n = q.iter(app.world()).count();
let hits = app.world().resource::<Hits>();
```

Deterministic time (`use bevy::time::TimeUpdateStrategy; use std::time::Duration;`):

```rust
app.add_plugins(MinimalPlugins)
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
app.update();   // first frame has delta 0
app.update();   // delta is exactly 100 ms

// FixedUpdate, exactly one step per frame (again none on the first frame):
app.insert_resource(Time::<Fixed>::from_hz(10.0))
    .insert_resource(TimeUpdateStrategy::FixedTimesteps(1));
```

Messages, events, states, input:

```rust
app.add_message::<Ping>();
app.world_mut().write_message(Ping);       // read with MessageReader<Ping>
app.add_observer(|_: On<Boom>, mut h: ResMut<Hits>| h.0 += 1);
app.world_mut().trigger(Boom);             // #[derive(Event)]; observers run at once

app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin)).init_state::<G>();
app.world_mut().resource_mut::<NextState<G>>().set(G::B);
app.update();                              // then app.world().resource::<State<G>>().get()

app.add_plugins((MinimalPlugins, bevy::input::InputPlugin));
app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Space);
app.update();  // `pressed` is true, but InputPlugin has already cleared `just_pressed`
```

To test `just_pressed`, leave out `InputPlugin` and `init_resource::<ButtonInput<KeyCode>>()`
yourself (then call `clear()` between frames), or write `KeyboardInput` messages.

Assets and scenes (`MinimalPlugins` has no transform, input, state or asset plugins):

```rust
app.add_plugins((MinimalPlugins, AssetPlugin::default(),
    bevy::world_serialization::WorldSerializationPlugin,
    bevy::scene::ScenePlugin, TransformPlugin));
app.init_asset::<Image>();
app.update();
let e = app.world_mut().spawn_scene(bsn! { Transform }).unwrap().id();
```

`DefaultPlugins` also works headless (no `ScheduleRunnerPlugin` in it, so `run()`
does one update and returns), but prefer the smallest set of plugins you need.
Relative asset paths resolve from the chapter directory (`exercises/NN_slug/assets/`).
