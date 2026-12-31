<!-- Written by tools/gen_guide.py from exercises/11_states. Change the exercises, not this file. -->

# States

Move an app between screens with states, and tie systems and entities to the state they belong to.

The arcade cabinet needs repairs! Learn Bevy's state machine: screens, the
moments between them, entities that belong to a screen, sub-states and more.
States need `StatesPlugin` (part of `DefaultPlugins`, not `MinimalPlugins`).
A `NextState` set before an `app.update()` is applied by that one update; set
from a system in `Update`, it is applied by the following update.

![Three states of an arcade cabinet, Attract, Playing and GameOver, joined by arrows. Below, one frame: PreUpdate, then StateTransition running OnExit, OnTransition and OnEnter in that order, then Update.](../../images/guide/11_states.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## states1: Insert Coin

Welcome to the arcade! An old cabinet is either showing off (the attract
screen) or being played. Code that asks "which screen are we on?" all over
the place gets messy, so Bevy has **states**:

```rust
#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
enum Screen { #[default] Attract, Playing }

app.init_state::<Screen>();                      // start in the #[default]
fn read(state: Res<State<Screen>>) { state.get(); }        // where are we?
fn go(mut next: ResMut<NextState<Screen>>) { next.set(Screen::Playing); }
app.add_systems(Update, demo.run_if(in_state(Screen::Attract)));
```

`State<S>` holds the current state. You never edit it: you put a request in
`NextState<S>` and Bevy performs the switch. `in_state(..)` is a ready-made
run condition. (States need `StatesPlugin`, part of `DefaultPlugins`.)

> **Your task.** The cabinet has no state machine, ignores coins, and keeps
> blinking "INSERT COIN" even during a game. Fix all three.

Open [`exercises/11_states/states1.rs`](../../../exercises/11_states/states1.rs), and check it with:

```console
$ bevy-rustling run states1
```

<details>
<summary>Hint</summary>

`app.init_state::<Screen>()` creates the state, `next.set(..)` requests a switch, and
`.run_if(in_state(..))` limits a system to one state.

</details>

Further reading: [`examples/state/states.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/states.rs).

## states2: The Laggy Start Button

Players complain that the START button feels sluggish: the game begins one
frame after they press it. Frame-perfect speedrunners are furious.

`next.set(..)` does **not** change the state right away. It only files a
request. The switch happens when the `StateTransition` schedule runs, which
is once per frame, at this point in the frame:

```text
First -> PreUpdate -> StateTransition -> (fixed loop) -> Update -> PostUpdate -> Last
```

So a request filed *before* `StateTransition` takes effect in the same
frame, while a request filed *after* it must wait for the next frame. Until
then, every system still sees the old `State<S>`.

> **Your task.** Make a press of START count in the very same frame, so that
> the gameplay system in `Update` already sees `Screen::Playing`.

Open [`exercises/11_states/states2.rs`](../../../exercises/11_states/states2.rs), and check it with:

```console
$ bevy-rustling run states2
```

<details>
<summary>Hint</summary>

`StateTransition` runs right after `PreUpdate` and before `Update`. In which schedule
could the button be read so the request is filed before the switch happens?

</details>

Further reading: [`StateTransition` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/state/state/struct.StateTransition.html).

## states3: Lights, Score, Action!

Some jobs must happen **once**, at the moment the screen changes: zeroing
the score, saving a record. Bevy has special schedules for that moment:

```rust
app.add_systems(OnEnter(Screen::Playing), setup);    // just arrived
app.add_systems(OnExit(Screen::Playing), tidy_up);   // about to leave
app.add_systems(
    OnTransition { exited: Screen::GameOver, entered: Screen::Playing },
    rematch,                                         // only this exact move
);
```

They run inside `StateTransition`, in the order exit, transition, enter.

The last repair person put everything in `Update`, so the score is wiped
every single frame.

> **Your task.** Run each of the three jobs at the right moment.
> * `start_round`: each time a game begins.
> * `save_high_score`: each time a game ends.
> * `count_rematch`: only when a player goes straight from `GameOver` back
>   into `Playing`.

Open [`exercises/11_states/states3.rs`](../../../exercises/11_states/states3.rs), and check it with:

```console
$ bevy-rustling run states3
```

<details>
<summary>Hint</summary>

Use the `OnEnter(..)`, `OnExit(..)` and `OnTransition { exited: .., entered: .. }`
schedules as the first argument of `add_systems`, one system each.

</details>

Further reading: [`examples/state/states.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/states.rs).

## states4: Ghosts of Games Past

When a game ends, its ghosts stay on the glass. The next player starts with
last round's ghosts *plus* a fresh set, and soon the maze is solid ghost.

You could write an `OnExit` system that queries and despawns them, but Bevy
has a component that does it for you. Put it on an entity when you spawn it:

```rust
commands.spawn((Popup, DespawnOnExit(Screen::GameOver)));
```

When the app leaves that state, the entity is despawned (children too).
Entities without the component are left alone.

> **Your task.** Use `DespawnOnExit` so ghosts vanish when their game ends. The
> cabinet's lamp is part of the machine itself and must stay lit.

Open [`exercises/11_states/states4.rs`](../../../exercises/11_states/states4.rs), and check it with:

```console
$ bevy-rustling run states4
```

<details>
<summary>Hint</summary>

Add `DespawnOnExit(..)` to the tuple each ghost is spawned with, naming the state
whose end should remove it.

</details>

Further reading: [`examples/ecs/state_scoped.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/state_scoped.rs).

## states5: The Sticky Coin

A coin is jammed in the slot, so the cabinet asks for `Playing` on every
frame. Now the game restarts sixty times a second! Meanwhile the RESTART
button, which *should* restart the game, does nothing at all.

In Bevy you can transition to the state you are already in, and there are
two ways to ask:

* `next.set(s)`: always a transition. If `s` is the current state, you leave
  it and enter it again: `OnExit`, `OnEnter` and `DespawnOnExit` all fire.
* `next.set_if_different(s)`: a transition only if `s` differs from the
  current state. Otherwise nothing happens.

> **Your task.** The coin slot must start a game without ever restarting one,
> and RESTART must give a fresh round.

Open [`exercises/11_states/states5.rs`](../../../exercises/11_states/states5.rs), and check it with:

```console
$ bevy-rustling run states5
```

<details>
<summary>Hint</summary>

`set` re-enters the current state, `set_if_different` ignores a request for it.
Which of the two inputs wants which behaviour?

</details>

Further reading: [`NextState` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/state/state/enum.NextState.html).

## states6: Pause, Player One

The cabinet got a PAUSE button, built as a second, independent state. Now a
player who walks away while paused leaves the *next* game frozen, and the
ghosts march around on the title screen.

Pausing only makes sense while playing. A **sub-state** says exactly that:

```rust
#[derive(SubStates, Debug, Clone, PartialEq, Eq, Hash, Default)]
#[source(Menu = Menu::Options)]     // exists only while Menu is Options
enum Tab { #[default] Video, Sound }

app.init_state::<Menu>().add_sub_state::<Tab>();
```

When the source state is entered, the sub-state appears with its default.
When the source is left, its `State<..>` resource is removed, so
`in_state(..)` on it is false. While it exists, `NextState` works as usual.

> **Your task.** Turn `Pause` into a sub-state of `Screen::Playing`.

Open [`exercises/11_states/states6.rs`](../../../exercises/11_states/states6.rs), and check it with:

```console
$ bevy-rustling run states6
```

<details>
<summary>Hint</summary>

Derive `SubStates` instead of `States`, put `#[source(Screen = Screen::Playing)]`
under the derive, and register it with `add_sub_state`.

</details>

Further reading: [`examples/state/sub_states.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/sub_states.rs).

## states7: The Bonus Stage

The cabinet's grand finale: levels, a bonus stage, and a HUD (score panel)
that must stay on the glass for the *whole* game. Right now it is tied to
level 1, so it vanishes on level 2.

"Is a game in progress?" is not a screen of its own. It can be worked out
from `Screen`, and Bevy calls that a **computed state**:

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct MenuOpen;                       // no `derive(States)` needed

impl ComputedStates for MenuOpen {
    type SourceStates = Screen;
    fn compute(screen: Screen) -> Option<Self> {
        matches!(screen, Screen::Menu | Screen::Options).then_some(MenuOpen)
    }
}
app.add_computed_state::<MenuOpen>();  // after the source state
```

`Some` means the state exists, `None` means it does not. You cannot set it
yourself, but `OnEnter`, `OnExit`, `in_state` and `DespawnOnExit` all work.

One catch: by default, every change of `Screen` re-enters a computed state
(like `set`), even if the result is the same as before. To stay put instead,
add this to the `impl` block:
`const ALLOW_SAME_STATE_TRANSITIONS: bool = false;`

> **Your task.** Make `InGame` exist during every level *and* the bonus stage.
> Then use it so that each game gets exactly one `Hud`, which lasts until the
> game is over, and so that the game clock ticks only during a game.

Open [`exercises/11_states/states7.rs`](../../../exercises/11_states/states7.rs), and check it with:

```console
$ bevy-rustling run states7
```

<details>
<summary>Hint</summary>

In `compute`, `matches!(..)` plus `bool::then_some` is handy; `Playing { .. }` matches
any level. Register with `add_computed_state`, then use `InGame` for `OnEnter`,
`DespawnOnExit` and `in_state`. If the HUD gets replaced, reread "One catch".

</details>

Further reading: [`examples/state/computed_states.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/computed_states.rs).

---

Next: [Time and Timers](12-time.md)
