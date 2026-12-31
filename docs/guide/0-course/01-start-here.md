# Start here

Install Rust, download the course, solve the first exercise, and learn what the watch mode shows you.

This page takes you from an empty folder to a solved exercise. It assumes that you know some Rust and have a terminal and a text editor. It does not assume that you have seen Bevy.

## Install the tools

You need three things:

- **Rust**, installed with [rustup](https://rustup.rs). Bevy needs a recent compiler. If you installed Rust some time ago, run `rustup update stable`.
- **git**, to download the course. The course also uses it to restore an exercise that you want to start again.
- **A C toolchain**, because Rust uses its linker.

<details>
<summary>The C toolchain on Linux, macOS and Windows</summary>

- On Debian and Ubuntu, run `sudo apt install build-essential`. Other distributions have a package of the same kind.
- On macOS, run `xcode-select --install`.
- On Windows, the rustup installer offers to install the Visual Studio C++ build tools. Accept the offer.

</details>

The course uses Bevy without its window, its renderer and its sound, so you do not need the extra Linux packages that Bevy's own instructions ask for.

## Download the course

```console
$ git clone https://github.com/torchrs-oss/bevy-rustling
$ cd bevy-rustling
```

Install the program that checks the exercises:

```console
$ cargo install --path runner
```

This gives you the command `bevy-rustling`. It works in the course folder and in every folder below it. If you do not want to install anything, write `cargo run -p bevy-rustling --` wherever these pages write `bevy-rustling`.

## Run it for the first time

```console
$ bevy-rustling
```

The first check compiles Bevy and everything Bevy depends on. That is a game engine and a few hundred libraries, compiled with optimization, so it takes minutes on a laptop. Cargo keeps the result in the `target` folder. After that, only the exercise you changed is compiled again, which takes seconds.

> [!NOTE]
> The `target` folder grows as you work. On Linux and macOS, Bevy is built once as a shared library that every exercise uses: expect about two gigabytes for Bevy, and ten to twenty megabytes for each exercise after that. On Windows, each exercise becomes a program with Bevy inside it, which takes roughly a hundred megabytes for each one. When you have finished a chapter, `cargo clean -p ch00_intro` deletes the programs of that chapter and keeps Bevy. Use the name of the chapter's folder with `ch` in front.

## What the watch mode shows

`bevy-rustling` without a command starts the watch mode. It begins with the first exercise that you have not solved:

```console
=== Hello, ECS ===
Welcome to bevy-rustling! Bevy is a data-driven game engine built on an
Entity Component System (ECS). In this first chapter you will start an App,
...

[------------------------------] 0/224  Hello, ECS
Exercise: intro1  (exercises/00_intro/intro1.rs)
...
NOT YET: intro1 (test mode). Edit exercises/00_intro/intro1.rs

h:hint  l:list  r:reset  c:re-check  q:quit   (saving the file re-checks)
```

From top to bottom, you see the introduction of the chapter, your progress, the exercise with the path of its file, the output of the compiler or the tests, the verdict, and the keys.

Open the file in your editor. Read the comment at the top, find the `TODO`, make your change and save. The exercise is checked again each time you save. When it passes, the verdict changes and a new key appears:

```console
PASSED: intro1 is done. Nicely played!

n:next  h:hint  l:list  r:reset  c:re-check  q:quit   (saving the file re-checks)
```

Press `n` to go to the next exercise.

| Key | What it does |
| --- | --- |
| `n` | Goes to the next unsolved exercise, once this one passes. |
| `h` | Shows the hint. |
| `l` | Lists every exercise and whether it is done. |
| `r` | Restores the file as it was, after asking. Your changes to it are lost. |
| `c` | Checks again without a save. |
| `q` | Quits. Your progress is kept. |

## Read a failing test

A failing test is the most useful thing on the screen, because the tests are the rules of the puzzle. This is the start of what the exercise `commands2` prints before you solve it:

```console
running 2 tests
test tests::strays_are_bound_too ... FAILED
test tests::the_new_spirit_is_bound_at_once ... FAILED

failures:

---- tests::strays_are_bound_too stdout ----

thread 'tests::strays_are_bound_too' (2094851) panicked at exercises/05_commands/commands2.rs:98:9:
assertion `left == right` failed: the stray (or the newcomer) is still loose
  left: 1
 right: 0
...
```

Read it in this order:

1. **The name of the test** is the rule: strays are bound too.
2. **The message after `failed:`** says how the rule was broken: a spirit is still loose.
3. **`left` and `right`** are the two values that should have been equal. `left` is usually what your code produced, and `right` what the test wanted.
4. **The file and line** lead to the assertion. Read the test around it to see how the world was set up.

If the program does not compile, there are no tests in the output. You see the error of the compiler instead. Read the first error first, since later ones often follow from it.

## Work without the watch mode

You can also give one command at a time, for any exercise, solved or not:

| Command | What it does |
| --- | --- |
| `bevy-rustling list` | Shows every exercise, its file and whether it is done. |
| `bevy-rustling run <name>` | Checks one exercise. |
| `bevy-rustling hint <name>` | Prints its hint. |
| `bevy-rustling reset <name>` | Restores the file at once, without asking. |
| `bevy-rustling solution <name>` | Prints the path of the reference solution. |

`solution` refuses until you have solved the exercise:

```console
$ bevy-rustling solution intro1
error: solve `intro1` first, or pass --force to peek
```

Reading the solution afterwards is worthwhile, because it may take another way than yours. Several answers are right in most exercises, and the tests accept any that follows the rules.

Your progress is in the file `.bevy-rustling-state.toml` in the course folder. Delete the file to start over. The exercises themselves keep your changes until you reset them.

---

Next: [How an exercise is built](02-how-an-exercise-is-built.md)
