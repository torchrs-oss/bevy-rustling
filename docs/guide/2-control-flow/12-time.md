<!-- Written by tools/gen_guide.py from exercises/12_time. Change the exercises, not this file. -->

# Time and Timers

Move things at the same speed on every computer, and use timers, pauses and the fixed timestep.

All aboard the Bevy Valley Railway, where nothing matters more than the
timetable. You will move trains at the same speed on every computer, drive the
clock by hand, ring bells with `Timer`, measure delays with `Stopwatch`, pause
and speed up game time, and meet `FixedUpdate`, the signalman's steady clock.

![One second of game time with seven frames of different length. Whenever a frame runs, FixedUpdate catches up in steps of 125 milliseconds, so it runs 0, 1 or 2 times. A repeating timer of 250 milliseconds fills and starts over, and just_finished is true in the first frame after each wrap.](../../images/guide/12_time.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## time1: The 8:15 to Anywhere

The Bevy Valley Railway has a problem: its trains run faster on faster
computers. A passenger with a new laptop has already missed three stations.

`Update` runs once per frame, and frames do not all last the same time. If a
system moves a train by a fixed amount per run, the speed depends on the
frame rate. The `Time` resource tells you how long this frame took:

```rust
fn grow(time: Res<Time>, mut query: Query<&mut Height>) {
    // `delta_secs` is the seconds since the previous frame, as an `f32`.
    for mut height in &mut query {
        height.0 += 2.0 * time.delta_secs(); // 2 metres per *second*
    }
}
```

(The tests do not wait for a real clock: they tell Bevy how long each frame
lasts. You will do that yourself in the next exercise.)

> **Your task.** Make `Speed` mean metres per second, not metres per frame.

Open [`exercises/12_time/time1.rs`](../../../exercises/12_time/time1.rs), and check it with:

```console
$ bevy-rustling run time1
```

<details>
<summary>Hint</summary>

Add a `Res<Time>` parameter and scale the movement by the seconds this frame took.

</details>

Further reading: [`examples/time/time.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/time.rs).

## time2: The Dispatcher's Rehearsal

Before publishing a new timetable, the dispatcher rehearses it: ten seconds
of railway, played through instantly, with no waiting around.

The `TimeUpdateStrategy` resource decides how the clock advances on each
`app.update()`. By default it reads your computer's clock. For rehearsals
and tests you can dictate the length of a frame instead:

```rust
app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)));
app.update(); // one frame
```

Two traps await:

* The very first `update()` only starts the clock: its delta is zero.
* Game time never jumps more than 250 ms in one frame, so that a hiccup
  cannot teleport trains through walls. The rest is silently thrown away.

> **Your task.** Fix `rehearse` so that exactly `seconds` of game time pass.

Open [`exercises/12_time/time2.rs`](../../../exercises/12_time/time2.rs), and check it with:

```console
$ bevy-rustling run time2
```

<details>
<summary>Hint</summary>

Count frames: one priming `update()` that lasts zero seconds, then as many
frames as it takes, each no longer than 250 ms.

</details>

Further reading: [`TimeUpdateStrategy` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/time/enum.TimeUpdateStrategy.html).

## time3: All Aboard

At Kettle Junction, the platform bell rings every second, and the guard
sends the train off once, two seconds after it arrives. Today the bell rang
a single time and the guard has waved off the same train forty times.

A `Timer` counts up to a duration, but only when you `tick` it:

```rust
let mut egg = Timer::from_seconds(180.0, TimerMode::Once);
egg.tick(time.delta());
egg.just_finished(); // true only on the tick that reached the end
egg.is_finished();   // true from then on (for a `Once` timer)
```

`TimerMode::Once` stops at the end. `TimerMode::Repeating` wraps around and
starts over.

> **Your task.** Make the bell ring every second, and the train depart exactly
> once.

Open [`exercises/12_time/time3.rs`](../../../exercises/12_time/time3.rs), and check it with:

```console
$ bevy-rustling run time3
```

<details>
<summary>Hint</summary>

The bell needs a timer that starts over (`TimerMode`). The guard needs the
question that is true only on the tick where the timer ran out.

</details>

Further reading: [`examples/time/timers.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/timers.rs).

## time4: The Milk Train Cometh

The dairy at the end of the line loads churns onto a conveyor, one every
100 ms. The railway pays per churn, and the farmer says she is being robbed.

A frame can be longer than a repeating timer's duration. The timer then
wraps around *several times in a single tick*. `just_finished()` only says
"at least once". To learn how many times, ask:

```rust
drip.tick(time.delta());
let drops: u32 = drip.times_finished_this_tick(); // may be 0, 1, 2, ...
```

> **Your task.** Count every churn, on slow frames and fast ones alike.

Open [`exercises/12_time/time4.rs`](../../../exercises/12_time/time4.rs), and check it with:

```console
$ bevy-rustling run time4
```

<details>
<summary>Hint</summary>

`Timer::times_finished_this_tick()` tells you how many churns to add, even zero.

</details>

Further reading: [`Timer` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/time/struct.Timer.html).

## time5: Cow on the Line

A cow has wandered onto the track. The station master must halt the whole
railway, note how long the delay lasts, and later run the trains at double
speed to catch up.

Bevy keeps more than one clock:

* `Time<Virtual>` is game time. You can `pause()`, `unpause()` and
  `set_relative_speed(..)` it. In `Update`, plain `Res<Time>` follows it.
* `Time<Real>` is the wall clock. Pausing the game does not stop it.

A `Stopwatch` counts up with no end. Like a `Timer` it must be `tick`ed, and
it has its own `pause()` and `unpause()`:

```rust
watch.tick(delta);
watch.elapsed(); // a `Duration`
```

> **Your task.** Obey the station master's orders, and time the delay.

Open [`exercises/12_time/time5.rs`](../../../exercises/12_time/time5.rs), and check it with:

```console
$ bevy-rustling run time5
```

<details>
<summary>Hint</summary>

`obey_orders` needs `ResMut<Time<Virtual>>`: pause, unpause, set_relative_speed.
The `Delay` stopwatch has its own pause/unpause, and should be ticked with a
clock that the halt does not stop: `Res<Time<Real>>`.

</details>

Further reading: [`examples/time/virtual_time.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/virtual_time.rs).

## time6: By the Signalman's Clock

The signalling computer must give the same answers on every machine, so the
railway's rule book says: signals are computed in steps of exactly 125 ms.

`Update` runs once per frame, whatever a frame lasts. `FixedUpdate` runs in
equal steps of game time: before `Update`, Bevy runs it as many times as
whole steps have piled up. On a fast computer that is often *zero* times in
a frame; after a slow frame it is several times. Inside it, `Res<Time>` is
the fixed clock, so `delta_secs()` is always one step.

The step length is a resource (64 steps per second unless you say otherwise):

```rust
app.insert_resource(Time::<Fixed>::from_hz(20.0))
    .add_systems(FixedUpdate, simulate);
```

> **Your task.** Run the trains on the signalman's clock, 8 steps per second.

Open [`exercises/12_time/time6.rs`](../../../exercises/12_time/time6.rs), and check it with:

```console
$ bevy-rustling run time6
```

<details>
<summary>Hint</summary>

Two changes in `signalling`: choose the schedule for fixed steps, and insert a
`Time::<Fixed>` with the right number of steps per second.

</details>

Further reading: [`examples/ecs/fixed_timestep.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fixed_timestep.rs).

## time7: The Lever and the Lost Express

The signal box lever switches the points between the Main and Branch lines.
Meanwhile a train is dispatched every half second down whichever line the
points select. Sometimes a pull of the lever does nothing. Sometimes it
switches the points and switches them straight back.

`Lever::just_pulled` is true for exactly one *frame*, like a key that was
just pressed. `FixedUpdate` does not run once per frame: it may skip that
frame completely, or run twice during it.

The cure is to *latch* the pull: every frame, before the fixed steps (for
instance in `PreUpdate`), remember that it happened. The first fixed step to
see the note acts on it and wipes it.

```rust
if button_was_just_pressed { note.waiting = true; } // every frame
if note.waiting { note.waiting = false; /* act */ } // in FixedUpdate
```

> **Your task.** 1. Make every pull switch the points exactly once. `SignalBox` is your note.
>    Safety rule: the points themselves only move during a fixed step.
> 2. Every 0.5 s of fixed time, push the current line onto `Departures`.

Open [`exercises/12_time/time7.rs`](../../../exercises/12_time/time7.rs), and check it with:

```console
$ bevy-rustling run time7
```

<details>
<summary>Hint</summary>

Add a system in `PreUpdate` that only sets `pull_waiting`; let `throw_points`
read and clear that flag. For the trains, a resource holding a repeating
`Timer`, ticked with `time.delta()` in `FixedUpdate`, does the job. If the order
of your two fixed systems matters to you, `.chain()` them.

</details>

Further reading: [`examples/movement/physics_in_fixed_timestep.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/movement/physics_in_fixed_timestep.rs).

---

Next: [Messages](13-messages.md)
