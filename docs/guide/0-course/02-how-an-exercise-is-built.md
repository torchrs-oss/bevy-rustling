# How an exercise is built

Know the four parts of an exercise file, which of them you may change, and what it means to pass.

Every exercise is one Rust file, and every file is laid out the same way. This page assumes that you have solved the first exercise, as [Start here](01-start-here.md) shows.

## The four parts of a file

This is the exercise `intro2` with the middle of each part cut out:

```rust
//! intro2 -- "A Hero Needs Health"
//!
//! An `Entity` on its own is just an ID. It becomes *something* when you stick
//! `Component`s on it. [...]
//!
//! Your mission: spawn the hero with `Health(100)`.

use bevy::prelude::*;

fn spawn_hero(mut commands: Commands) {
    // TODO: the hero also needs a `Health` component with 100 hit points.
    commands.spawn(Hero);
}

fn main() {
    // [...]
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    // [...]
}
```

1. **The comment at the top** is the lesson. It tells a short story, explains one idea, and says what your mission is. Most of them end with a link to the page of the Bevy documentation, or the official example, that covers the same idea.
2. **The code with a `TODO`** is the puzzle. A `TODO` says what has to be true, not how to write it. The code around it is yours to change as well.
3. **`fn main`** is a small program that uses the code. The check does not run it. You can run it yourself, as described below.
4. **The tests** are below the line that says not to edit.

## The line you do not cross

The tests are the exact form of the task. Change one and the exercise may pass without being solved, so leave everything below this line as it is:

```rust
// ---- Do not edit below this line: the tests are the puzzle's lock ----
```

Do read the tests. When the words of the mission leave a question open, the tests answer it: which systems are added, how many frames run, and what the world must look like afterwards. If you changed them by accident, `bevy-rustling reset <name>` restores the file. That removes your solution too, so copy your code first.

## What it means to pass

Each exercise has a mode, which is shown beside its name in the output:

| Mode | The exercise passes when |
| --- | --- |
| `test` | it compiles and all of its tests pass. |
| `run` | it compiles, and the program ends without an error. |
| `compile` | it compiles. |

`test` is the default, and the one you will meet. The other two are there for authors of exercises, for puzzles where a test has nothing to say.

A check stops after 60 seconds. If you see this message, a loop in your code or an app that is never told to exit is keeping the program alive:

```text
Stopped after 60s: the program never finished. Is something looping forever, or is the app never told to exit?
```

## Run the program of an exercise

An exercise is an ordinary Rust program, so Cargo can run its `main`. The package is the name of the chapter's folder with `ch` in front:

```console
$ cargo run -p ch00_intro --bin intro2
```

Some of these programs print something worth seeing once the exercise is solved. The [Game of Life](../1-foundations/09-puzzle-life.md) shows its cells in the terminal. An app that is given no way to stop keeps running, and Ctrl+C ends it.

## Why there is no window

The exercises use Bevy without its renderer. A test creates an `App`, calls `app.update()` once for each frame, and then looks into the world:

```rust
let mut app = App::new();
app.add_systems(Startup, spawn_hero);
app.update();
```

This is how tests for a real Bevy game work too. It makes every check exact: the same frames run in the same way each time, and an answer is either right or not.

## Write an exercise yourself

The rules for a new exercise are in [AUTHORING.md](../../../AUTHORING.md), and the plan of the whole course is in [CURRICULUM.md](../../../CURRICULUM.md). The command `bevy-rustling dev check` verifies that each solution passes and that each unsolved exercise fails.

---

Next: [When you are stuck](03-when-you-are-stuck.md)
