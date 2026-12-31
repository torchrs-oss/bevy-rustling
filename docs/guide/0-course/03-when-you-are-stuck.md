# When you are stuck

Work out what an error is telling you, look up the part of Bevy it is about, and avoid the usual surprises of testing without a window.

This page is for the moment when an exercise fails and you cannot see why. It assumes that you know how to [read a failing test](01-start-here.md#read-a-failing-test).

## Try these first

1. Read the lesson at the top of the file again. The example in it nearly always has the form of the answer.
2. Read the test that fails, from its first line.
3. Press `h` for the hint. It names the part of Bevy to use.
4. Follow the link below the lesson.
5. Print what you do not know. `println!` works in any system, and the output of a failing test is shown.
6. If you must, `bevy-rustling solution <name> --force` prints where the solution is. Read it, close it, and write your own from memory.

## Errors that have a code

Some mistakes compile, and Bevy finds them when it sets up or runs your systems. The most common ones have a code, and the message ends with the address of a page about it:

```console
error[B0001]: Query<&mut Position, With<Blue>> in system conflicts1::advance accesses component(s) Position in a way that conflicts with a previous system parameter. Consider using `Without<T>` to create disjoint Queries or merging conflicting Queries into a `ParamSet`. See: https://bevy.org/learn/errors/b0001
```

Read three things in it: the query that is at fault, the system it is in, and the component that two parameters want at the same time.

| Code | What happened | What helps |
| --- | --- | --- |
| [B0001](https://bevy.org/learn/errors/b0001) | Two queries of one system can reach the same component, and at least one of them writes it. | `Without<T>` in a filter, or a `ParamSet`. See [Query Conflicts and Borrowing](../1-foundations/08-conflicts.md). |
| [B0002](https://bevy.org/learn/errors/b0002) | One system asks for the same resource twice, and at least once to write it. | Keep the `ResMut` alone, since it can read too. |
| [B0003](https://bevy.org/learn/errors/b0003) | A command was carried out for an entity that no longer existed. | Check who else despawns it, or use a forgiving command such as `try_insert`. See [Commands](../1-foundations/05-commands.md). |
| [B0004](https://bevy.org/learn/errors/b0004) | A child has a component that is passed down from parent to child, and its parent lacks it. This is a warning. | Give the parent the component as well. |

## "Does not describe a valid system configuration"

This error comes from the compiler, and it is long. Only its first lines matter:

```console
error[E0277]: `for<'a> fn(&'a mut Bell) {strike_bell}` does not describe a valid system configuration
   --> exercises/02_systems/systems6.rs:61:29
    |
 61 |     app.add_systems(Update, strike_bell);
    |         -----------         ^^^^^^^^^^^ invalid system configuration
...
```

It means that Bevy cannot run the function as a system, because it does not know how to supply one of the parameters. Here the parameter is `&mut Bell`, a plain reference. A system asks for data with types such as `Query`, `Res`, `ResMut` and `Commands`. The types that Bevy lists further down are its own and do not help you.

## Facts about apps without a window

These surprise most people once:

- **Commands are deferred.** `commands.spawn(..)` writes an order. The entity is in no query until the order has been carried out, which happens later in the schedule and never in the middle of your system.
- **Nothing runs without `app.update()`.** Each call is one frame. The first call also runs the `Startup` systems, before `Update`.
- **The first frame takes no time.** `time.delta()` is zero in the first `app.update()`, so movement starts with the second.
- **Order must be declared.** Two systems in one `add_systems` call have no order between them unless you use `.chain()`, `.before()` or `.after()`.
- **`MinimalPlugins` is small.** It has task pools, a frame counter, time, and a loop that runs the app. States, input, assets and transforms each need their own plugin.
- **A message is not kept.** A reader that comes too late, or that does not run for a while, misses it.
- **`InputPlugin` clears what was pressed.** If a test presses a key by hand and then updates an app with this plugin, `just_pressed` is false by the time your system runs. `pressed` is still true.

## Where to look things up

- [The Bevy API at version 0.20.1](https://docs.rs/bevy/0.20.1/bevy/), which is the version of the course. Its search finds a type by name. Look for the examples at the top of a type's page.
- [The official examples at the same version](https://github.com/bevyengine/bevy/tree/v0.20.1/examples). Each one is a complete program about one feature.
- [The list of error codes](https://bevy.org/learn/errors/).
- [Bevy's own help pages](https://bevy.org/learn/), which also lead to the community.

> [!TIP]
> Check the version of anything you find elsewhere. Bevy changes a good deal from one release to the next, and an answer written for another version may not compile.

---

Next: [Beyond the terminal](04-beyond-the-terminal.md)
