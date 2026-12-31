<!-- Written by tools/gen_guide.py from exercises/34_schedules. Change the exercises, not this file. -->

# Custom Schedules and Executors

Create schedules of your own, run them when you choose, and pick the executor that runs them.

It is game night, and the Goose Race is on the table: roll the die, move your
goose, first one home wins. A board game does not care about frames, it goes turn
by turn. So you will build schedules of your own: run them on demand, slip them
into Bevy's frame, run them many times in a blink, choose the threads they run on,
and have Bevy check the rulebook for gaps. In the end you direct the TV final,
with a remote control that steps through a turn.

The finer tool for that, stepping through single systems, needs an extra cargo
feature. See Bevy's official example `ecs/system_stepping` for it in action.

![The schedules of one frame in order, with a custom one, Referee, inserted after Update. Inside Update an exclusive system runs the schedule Turn four times, each time all three systems in order.](../../images/guide/34_schedules.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## schedules1: Whose Turn Is It?

Game night! The Goose Race is on the table: roll the die, move your goose,
first one home wins. But the digital version has a bug. The goose waddles off
by itself, one roll per frame, before anyone has touched the die.

`Update` is the wrong home for these systems: it runs every frame, and a turn
should run when a player takes one. A *schedule* is just a list of systems with
a name, and you can make your own. The name is a type that derives
`ScheduleLabel`:

```rust
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Deal;

app.add_systems(Deal, (shuffle, hand_out).chain()); // creates the schedule
world.run_schedule(Deal);                           // runs it once, right now
```

Nothing runs a custom schedule for you. In return, you decide exactly when it
happens. When `run_schedule` returns, every system in it has finished and all
their commands have been applied.

> **Your task.** Frames alone must not move the goose; `take_turn` must.

Open [`exercises/34_schedules/schedules1.rs`](../../../exercises/34_schedules/schedules1.rs), and check it with:

```console
$ bevy-rustling run schedules1
```

<details>
<summary>Hint</summary>

There are two gaps. In `goose_race`, the first argument of `add_systems` says which
schedule the systems go into, and it takes your own label just as well as `Update`.
In `take_turn` you have the `World`: it can run a schedule if you give it the label.

</details>

Further reading: [`World::run_schedule` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.run_schedule).

## schedules2: The Referee Nobody Called

The Goose Race has a referee. She checks the board after the players have
moved (`Update`) and before the scoreboard is painted (`PostUpdate`). Her
systems are in a schedule of her own, `Referee`, and yet geese are cheating
freely: she never shows up, and nothing even warns you about it.

Every frame, Bevy goes through a list of schedule labels and runs them in turn.
That list is a resource, `MainScheduleOrder`:

```text
first frame only:  PreStartup, Startup, PostStartup
every frame:       First, PreUpdate, RunFixedMainLoop, Update, SpawnScene,
                   PostUpdate, Last
```

`app.add_systems(MyLabel, ..)` creates the schedule, but does not put its label
on the list. You do that with the methods of the resource:

```rust
let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
order.insert_after(First, MyLabel);              // the every-frame list
order.insert_startup_after(Startup, MyOther);    // the first-frame list
```

There are `insert_before` and `insert_startup_before` as well. Do it while you
build the app: during a frame the resource is in use and not in the world.
(`FixedMainScheduleOrder` does the same for the `FixedUpdate` family.)

> **Your task.** Call the referee every frame, and give the game a startup
> schedule of its own for unboxing, between `PreStartup` and `Startup`.

Open [`exercises/34_schedules/schedules2.rs`](../../../exercises/34_schedules/schedules2.rs), and check it with:

```console
$ bevy-rustling run schedules2
```

<details>
<summary>Hint</summary>

Copy the derive line of `Referee` for `Unboxing`. After the `add_systems` calls, get
`MainScheduleOrder` with `app.world_mut().resource_mut::<..>()`. The referee goes on
the every-frame list (`insert_after`), the unboxing on the startup list
(`insert_startup_after`). The first argument is the neighbour, the second is yours.

</details>

Further reading: [`examples/ecs/custom_schedule.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_schedule.rs).

## schedules3: The Impatient Table

Tonight's Goose Race seats one human and a few clockwork geese. Clockwork geese
don't need to think, so nobody wants to watch them play at one turn per frame.
When the human has rolled, all the clockwork turns should be over in a blink.

A schedule is not tied to the frame. An exclusive system can call
`world.run_schedule(..)` as often as it likes, and look at the world in between
to decide whether to go on:

```rust
fn deal_all(world: &mut World) {
    while !world.resource::<Deck>().is_empty() {
        world.run_schedule(DealOneCard);
    }
}
```

Each run is complete: commands are applied, and `Local`s and change detection
carry over to the next run. This is how `FixedUpdate` works, too: Bevy runs it
zero, one or many times per frame, until it has caught up with the clock.

The danger is obvious: a loop that never ends freezes the frame. Always ask
what makes it stop.

> **Your task.** Finish `run_table`, which runs once per frame. It plays turns
> until one of these is true:
> - somebody has won, or
> - it is a human's turn and `RollButton` is not pressed.
> A human turn uses up the button press; a clockwork turn leaves it alone.

Open [`exercises/34_schedules/schedules3.rs`](../../../exercises/34_schedules/schedules3.rs), and check it with:

```console
$ bevy-rustling run schedules3
```

<details>
<summary>Hint</summary>

Use a `loop` that ends with `world.run_schedule(Turn)` and starts with the reasons to
`return`. Read the `Table` afresh in every round of the loop, because a turn changes
it. Look at the button only when the current player is human, and set it back to
`false` right before that turn.

</details>

Further reading: [`FixedMain` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/app/struct.FixedMain.html).

## schedules4: The Antique Dice Cup

Somebody brought an antique dice cup, and it is a fussy thing: whatever you put
in can only be taken out by the same *thread*. (Real libraries do this too: many
old C libraries, and everything that uses `thread_local!`.) So far, the cup has
come up empty all evening.

Who decides which thread a system runs on? The schedule's *executor*:

- `MultiThreadedExecutor` is the default. It hands systems to a pool of worker
  threads, and runs those that don't conflict at the same time. Good for big
  schedules with real work in them.
- `SingleThreadedExecutor` runs one system after another on the thread that
  called the schedule. No parallelism, but no handing over either, so it is often
  the faster one for a tiny schedule that runs many times per frame.

Each schedule has its own, and you can swap it:

```rust
app.edit_schedule(MyLabel, |schedule| {
    schedule.set_executor(SingleThreadedExecutor::new());
});
```

One warning: a single thread does not replace `.before()` and `.chain()`. Systems
you left unordered still run in an order that *Bevy* picks.

> **Your task.** Get all the dice out of the cup again. Only the schedule that uses
> the cup may give up its worker threads. The other one should keep all it can get.

Open [`exercises/34_schedules/schedules4.rs`](../../../exercises/34_schedules/schedules4.rs), and check it with:

```console
$ bevy-rustling run schedules4
```

<details>
<summary>Hint</summary>

Which systems call the `antique_cup`, and which schedule are they in? Use
`app.edit_schedule` with that label, and `set_executor` inside, as in the header. A
schedule that you leave alone already has the multi-threaded executor.

</details>

Further reading: [`SystemExecutor` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.SystemExecutor.html).

## schedules5: The Rules Lawyer

"First you find the coins, THEN you pay the toll!" – "Says who?" Says nobody:
the rulebook forgot to mention it. On some evenings the goose ends up rich, on
others poor, and no one can tell why.

Two systems are *ambiguous* when one writes data that the other reads or writes,
and nothing says which goes first. Bevy picks an order, and an unrelated change
can make it pick another. Such a bug may sleep for months. You don't have to
find it by reading, though: Bevy can look for you. Each schedule has its own
build settings:

```rust
schedule.set_build_settings(ScheduleBuildSettings {
    ambiguity_detection: LogLevel::Error, // the default is `Ignore`
    ..default()
});
```

With `Error`, the schedule refuses to run while it is ambiguous, and names each
pair and the data they fight over. (`Warn` only logs it.) Settle each pair:

- The order matters: declare it, with `.before()`, `.after()` or `.chain()`.
- It truly makes no difference: say so with `a.ambiguous_with(b)`. The two stay
  unordered, and Bevy stops asking.

A sibling of this setting, `shuffle_seed: Some(n)`, makes Bevy pick another legal
order for each `n`. The tests use it to wake sleeping bugs.

> **Your task.** Turn the detector on for `Turn`, run the tests, and settle every
> pair it reports. The rulebook says: move, then collect, then pay. The crowd may
> clap and stomp in any order.

Open [`exercises/34_schedules/schedules5.rs`](../../../exercises/34_schedules/schedules5.rs), and check it with:

```console
$ bevy-rustling run schedules5
```

<details>
<summary>Hint</summary>

Use `app.edit_schedule(Turn, |schedule| ..)` for the settings, as in the last puzzle.
Then read the panic message of `the_rulebook_has_no_gaps`: it lists the pairs. Three
of the systems form a chain. The other two only need `.ambiguous_with(..)` on one of
them, naming the other. Tuples of systems can be nested.

</details>

Further reading: [`examples/ecs/nondeterministic_system_order.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs).

## schedules6: Slow-Motion Replay

The final of the Goose Race goes on television. The director wants three buttons:
STEP through a turn phase by phase, CONTINUE to the end of the turn, and PLAY
until somebody wins.

One label type can name several schedules: with an enum, each variant is its own
schedule. Labels are plain values, so you can keep them in an array and loop over
them. That is all you need for a debugger that pauses *between* schedules: keep a
cursor to the next phase, and only run as many phases as the director asks for.

(Bevy has a finer tool that pauses between single *systems*: the `Stepping`
resource. It needs the cargo feature `bevy_debug_stepping`, which this course does
not enable. Its buttons are the same: `step_frame` and `continue_frame`.)

> **Your task.** 1. Set up every phase schedule in `PHASES` with a single-threaded executor and
>    with ambiguities as errors. Then settle what the detector finds in
>    `Phase::Settle`: slide first, then crown the winner, then pass the die.
> 2. Declare a schedule `Director` that runs once per frame between `Update` and
>    `PostUpdate`, and put `direct` in it.
> 3. Write `direct`. What it does depends on the `Remote`:
>    - `Pause`: nothing.
>    - `Step`: run the next phase, then set the remote to `Pause`.
>    - `Continue`: run the phases that are left of this turn (a whole turn, if none
>      has run yet), then set the remote to `Pause`.
>    - `Play`: run phase after phase, turn after turn, until there is a `Winner`.
>    `NextPhase` always points at the phase to run next; after the last phase comes
>    the first. Once there is a winner, no phase runs any more, whatever the button.

Open [`exercises/34_schedules/schedules6.rs`](../../../exercises/34_schedules/schedules6.rs), and check it with:

```console
$ bevy-rustling run schedules6
```

<details>
<summary>Hint</summary>

Start with the setup: `for phase in PHASES { app.edit_schedule(phase, ..) }`. For
`direct`, first write a helper that runs `PHASES[next]` and moves the cursor on, with
`% PHASES.len()` to wrap around. All three buttons are then the same loop, "while
there is no winner, run the next phase", and differ only in when they leave it: `Step`
at once, `Continue` when the cursor is back at 0, `Play` never.

</details>

Further reading: [`examples/ecs/system_stepping.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_stepping.rs).

---

Next: [Sub-apps and Extraction](35-render-world.md)
