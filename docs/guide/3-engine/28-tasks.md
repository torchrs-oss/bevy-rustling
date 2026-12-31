<!-- Written by tools/gen_guide.py from exercises/28_tasks. Change the exercises, not this file. -->

# Tasks, Diagnostics, Logging

Do slow work on background threads, record diagnostics, and log at the right level.

The bakery is busy! Order tickets pile up, ovens are slow, the telephone rings
and the health inspector is on the way. You will bake on background threads
without stalling a frame, record your own diagnostics, bridge a thread into
messages and log at the right level.

![Six frames on the main thread. In frame 1 start_baking spawns a task on another thread. In frames 2 to 4 check_ready returns None. The task ends during frame 4, and in frame 5 check_ready returns the loaf.](../../images/guide/28_tasks.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## tasks1: The Cold Oven

The bakery opens at dawn. Every order ticket should send a loaf into the
oven, but baking is slow and the counter must not stop while it happens.
Today the tickets go in and no bread ever comes out.

Slow work belongs on a task pool. Bevy's `AsyncComputeTaskPool` runs a
future on background threads and hands you back a `Task`:

```rust
let task: Task<u32> = AsyncComputeTaskPool::get().spawn(async { 6 * 7 });
```

The `Task` is your only claim on that work: **dropping it cancels it**. The
usual home for it is a component on the entity that is waiting for the
answer. (How a game takes the answer out again is the next puzzle.)

> **Your task.** Keep the ovens burning.

Open [`exercises/28_tasks/tasks1.rs`](../../../exercises/28_tasks/tasks1.rs), and check it with:

```console
$ bevy-rustling run tasks1
```

<details>
<summary>Hint</summary>

`spawn` returns a `Task`. Keep it: insert `Baking(task)` on the ticket's entity
with `commands.entity(entity).insert(..)`.

</details>

Further reading: [`examples/async_tasks/async_compute.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/async_tasks/async_compute.rs).

## tasks2: The Baker Who Stared at the Oven

The new apprentice takes bread out of the ovens, but he does it by standing
in front of the first oven until it is done. Meanwhile the queue grows, and
the rye in oven two sits there getting cold.

`block_on(task)` waits for a task to finish. Inside a system that means the
whole frame waits too: no input, no movement, no drawing. A game looks in,
and if the work is not ready it comes back next frame:

```rust
if let Some(answer) = check_ready(&mut task) {
    // use it
}
```

One catch: a finished task has handed over its result. Polling it again
panics, so get rid of it as soon as it has answered.

> **Your task.** Serve whichever loaf is ready, without ever standing still.

Open [`exercises/28_tasks/tasks2.rs`](../../../exercises/28_tasks/tasks2.rs), and check it with:

```console
$ bevy-rustling run tasks2
```

<details>
<summary>Hint</summary>

Swap `block_on` for `check_ready(&mut baking.0)`, which returns an `Option`.
In the `Some` case insert the `Loaf` and also `remove::<Baking>()`.

</details>

Further reading: [`check_ready` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/tasks/futures/fn.check_ready.html).

## tasks3: Rush Hour

The baker wants a sign that says RUSH when the queue stays long. She already
has a system that measures the queue every frame, but her measurements seem
to vanish into thin air.

A *diagnostic* is a named series of numbers with a short history. FPS is one,
and you can make your own. Three parts:

```rust
const HEAT: DiagnosticPath = DiagnosticPath::const_new("oven/heat");

// 1. Register it on the app (keeping, say, the last 10 values).
app.register_diagnostic(Diagnostic::new(HEAT).with_max_history_length(10));
// 2. Measure in a system with a `Diagnostics` parameter.
diagnostics.add_measurement(&HEAT, || 230.0);
// 3. Read from the `DiagnosticsStore` resource.
let average: Option<f64> = store.get(&HEAT).and_then(|d| d.average());
```

A measurement for a path nobody registered is silently thrown away. One busy
frame should not flip the sign, which is why we read the *average*.

> **Your task.** Keep the last 4 measurements of the queue, and light the sign
> while their average is above 5.

Open [`exercises/28_tasks/tasks3.rs`](../../../exercises/28_tasks/tasks3.rs), and check it with:

```console
$ bevy-rustling run tasks3
```

<details>
<summary>Hint</summary>

In the plugin: `register_diagnostic(Diagnostic::new(QUEUE)` plus
`.with_max_history_length(4))`. In `update_sign`: `store.get(&QUEUE)`, then
`average()` on the diagnostic; both give an `Option`.

</details>

Further reading: [`examples/diagnostics/custom_diagnostic.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/diagnostics/custom_diagnostic.rs).

## tasks4: The Telephone

The bakery got a telephone! Somebody has to sit by it, and it must not be
the game loop: waiting for a ring would stop everything else. So far the
"clerk" is the main thread itself, and it only takes one call per frame.

Work that never really ends (a phone, a socket, a sensor) suits a thread of
its own. It talks to the ECS through a channel:

```rust
let (sender, receiver) = std::sync::mpsc::channel::<u32>();
std::thread::spawn(move || sender.send(7));   // the other thread
// ...later, in a system, take everything that has arrived without waiting:
for number in receiver.try_iter() { /* turn it into a message */ }
```

A std `Receiver` cannot be shared between threads on its own, so it sits in
a `Mutex` to be a resource. Messages then carry the news to any system that
cares.

> **Your task.** Give the caller a thread of its own, and pin every call that
> has arrived to the board in the same frame.

Open [`exercises/28_tasks/tasks4.rs`](../../../exercises/28_tasks/tasks4.rs), and check it with:

```console
$ bevy-rustling run tasks4
```

<details>
<summary>Hint</summary>

`std::thread::spawn` takes a `move ||` closure: call `caller(sender)` inside it
and do not `join` it. In `answer_phone`, loop over `receiver.try_iter()`
(`recv` and `iter` would wait; one `try_recv` takes only one call).

</details>

Further reading: [`examples/async_tasks/external_source_external_thread.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/async_tasks/external_source_external_thread.rs).

## tasks5: The Health Inspector's Logbook

The inspector is coming! The bakery writes everything down with `info!`, so
the one burnt loaf hides among a thousand fine ones, and "low on flour" is
written again every single frame.

Bevy logs have five levels, from loudest to quietest:

* `error!`: something is broken
* `warn!`: suspicious, somebody should look
* `info!`: normal news
* `debug!`: details for whoever is hunting a bug
* `trace!`: every tiny step

`LogPlugin` (part of `DefaultPlugins`) prints `info!` and louder unless you
set its `level`. `warn_once!` and its siblings speak only the first time
that line of code is reached in the whole program, no matter which system or
schedule gets there. That suits systems that run every frame.

The inspector's rules:

1. Every new loaf is noted at *debug* level, by name.
2. Then its verdict, by name: over 45 minutes is an *error*, anything else
   is *info*.
3. Fewer than 10 scoops of flour is a *warning*, written once per program.
4. The bakery's `LogPlugin` must let debug notes through.

> **Your task.** Get the logbook past inspection.

Open [`exercises/28_tasks/tasks5.rs`](../../../exercises/28_tasks/tasks5.rs), and check it with:

```console
$ bevy-rustling run tasks5
```

<details>
<summary>Hint</summary>

Use `debug!`, `error!` and `info!` in the inspection, `warn_once!` for the
flour, and `LogPlugin { level: Level::DEBUG, ..default() }`.

</details>

Further reading: [`examples/app/logs.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/logs.rs).

---

Next: [Advanced ECS](../4-advanced/README.md)
