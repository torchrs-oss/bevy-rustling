<!-- Written by tools/gen_guide.py from exercises/19_input. Change the exercises, not this file. -->

# Input

Read the keyboard and the mouse, and keep the actions of a game apart from its buttons.

A player piano has turned up at auction! You will read keys and mouse, play the
keyboard from a paper roll, and keep the music apart from the buttons. There is
no window here: input arrives as messages, sent by your code and by the tests.
Gamepads are not covered here, as they need a real controller. Optional reading:
<https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/gamepad_input.rs>

![Five frames of one piano key. It goes down in frame 2 and comes up in frame 5. pressed is true in frames 2 to 4, just_pressed only in frame 2, just_released only in frame 5.](../../images/guide/19_input.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## input1: One Key, One Note

You have bought a player piano at auction. Before it can play by itself it has
to work for a human, and right now one finger on C sounds like a woodpecker.

`InputPlugin` keeps a resource, `ButtonInput<KeyCode>`, up to date before
`Update` runs. You can ask it three different questions about a key:

```text
frame:            1     2     3     4     5
finger:           up    DOWN  down  down  UP
pressed           no    yes   yes   yes   no     is it down right now?
just_pressed      no    yes   no    no    no     did it go down this frame?
just_released     no    no    no    no    yes    did it come up this frame?
```

> **Your task.** A hammer strikes once when its key goes down, the damper falls
> once when the key comes up, and the pedal lamp glows for as long as Space is held.

Open [`exercises/19_input/input1.rs`](../../../exercises/19_input/input1.rs), and check it with:

```console
$ bevy-rustling run input1
```

<details>
<summary>Hint</summary>

`ButtonInput` has `pressed`, `just_pressed` and `just_released`. Match each one
to its sentence: "while it is down", "the moment it goes down", "the moment
it comes up".

</details>

Further reading: [`examples/input/keyboard_input.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input.rs).

## input2: The Paper Roll

Now for the clever part: a paper roll with holes punched in it, turning one row
per frame, so that the piano plays with nobody on the bench.

Where do key presses come from? A window backend *writes a message*,
`KeyboardInput`, for every key that goes down or up. In `PreUpdate`,
`InputPlugin`'s systems (the set `InputSystems`) first forget last frame's
`just_pressed`, then read those messages into `ButtonInput<KeyCode>`.

So anything can play the keys by writing the same message, and everything
downstream is fooled: this piano, a replay, a bot, a test with no keyboard.
(Calling `press()` on the resource is not the same: do it before `InputSystems`
and `just_pressed` is wiped before `Update` ever sees it.)

```rust
KeyboardInput { key_code, logical_key, state: ButtonState::Pressed,
                text: None, repeat: false, window: Entity::PLACEHOLDER }
```

> **Your task.** Make the roll press the keys, in time: what a row says must be
> heard in the very frame that row is turned.

Open [`exercises/19_input/input2.rs`](../../../exercises/19_input/input2.rs), and check it with:

```console
$ bevy-rustling run input2
```

<details>
<summary>Hint</summary>

Add a `MessageWriter<KeyboardInput>` to `turn_roll` and write one message per
hole (`keycap` gives you the `logical_key`). Schedule it in `PreUpdate`,
`.before(InputSystems)`, so the message is read in the same frame.

</details>

Further reading: [`examples/input/keyboard_input_events.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input_events.rs).

## input3: Lever and Wheel

The piano has a brass tempo lever and a volume wheel. You work both with the
mouse, and at the moment both are rusted solid.

Mouse buttons are a `ButtonInput<MouseButton>`, with the same questions as
keys. Movement and scrolling are not buttons: they are amounts. Each frame,
`InputPlugin` adds up everything that arrived into two resources (both in
`bevy::input::mouse`), which drop back to zero when nothing happens:

```text
AccumulatedMouseMotion.delta : Vec2   how far the mouse travelled this frame
AccumulatedMouseScroll.delta : Vec2   how far the wheel turned (y is up/down)
```

The rules of the machine:

* Drag: while the left button is held, every unit the mouse moves to the right
  adds 1 to the tempo (leftwards subtracts). Without the button, nothing moves.
* The tempo stays between 40 and 200. A right click sets it back to 100, once.
* Each line scrolled up adds 1 to the volume, which stays between 0 and 10.

> **Your task.** Write the two systems.

Open [`exercises/19_input/input3.rs`](../../../exercises/19_input/input3.rs), and check it with:

```console
$ bevy-rustling run input3
```

<details>
<summary>Hint</summary>

The parameters are `Res<ButtonInput<MouseButton>>`, `Res<AccumulatedMouseMotion>`
and `Res<AccumulatedMouseScroll>`. The lever needs `pressed` for dragging and
`just_pressed` for the reset; `f32::clamp` makes end stops.

</details>

Further reading: [`examples/input/mouse_input.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/mouse_input.rs).

## input4: The Control Panel

A previous owner fitted the piano with a motor and a row of switches, then
lost the wiring diagram. As it stands, every gadget runs all the time.

A system that only does something when a key says so does not need to read
the keyboard itself. Bevy ships ready-made run conditions for that, in
`bevy::input::common_conditions`:

```rust
fire.run_if(input_just_pressed(KeyCode::KeyF))   // the frame it goes down
aim.run_if(input_pressed(MouseButton::Right))    // every frame it is held
throw.run_if(input_just_released(KeyCode::KeyG)) // the frame it comes up
map.run_if(input_toggle_active(false, KeyCode::KeyM)) // on, off, on, ...
```

(`false` is where the toggle starts.) The wiring, as it should be:

* Space switches the motor on and off. While on, it turns the roll each frame.
* R rewinds the roll, once per press.
* The right arrow winds the roll forward for as long as it is held.
* The bell rings when Enter is let go.

> **Your task.** Wire up the four systems without touching their bodies.

Open [`exercises/19_input/input4.rs`](../../../exercises/19_input/input4.rs), and check it with:

```console
$ bevy-rustling run input4
```

<details>
<summary>Hint</summary>

Put `.run_if(...)` on each system inside the tuple: `input_just_pressed`,
`input_toggle_active(false, ..)`, `input_pressed` and `input_just_released`.
Match them to the four sentences in the header.

</details>

Further reading: [`common_conditions` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/input/common_conditions/index.html).

## input5: The Grand Recital

Tonight is the recital, and the pianist wants her own keys, a mouse button for
the pedal, and no rewiring of the strings every time she changes her mind.

The trick is a layer in between. One system translates raw input into your own
message saying what the player *means*; the game reads only that message:

```text
keyboard --\
            >-- read_controls --> Action --> perform --> Sounds, Pedal
mouse -----/         ^                 ^
                  Bindings        replays, bots and tests can write it too
```

> **Your task.** 1. `read_controls`: for every `(binding, control)` in `Bindings`, write
>    `Action::Press(control)` when the bound button goes down and
>    `Action::Release(control)` when it comes up.
> 2. `perform`: obey every `Action`. A note pushes `"strike C"` on press and
>    `"damp C"` on release (with its own name); the pedal sets `Pedal` to `true`
>    on press and `false` on release.
> 3. Connect it all up. A key must sound in the same frame it goes down.

Open [`exercises/19_input/input5.rs`](../../../exercises/19_input/input5.rs), and check it with:

```console
$ bevy-rustling run input5
```

<details>
<summary>Hint</summary>

`read_controls` takes both `ButtonInput` resources and a `MessageWriter<Action>`,
and `match`es each binding to know which resource to ask. `perform` loops over a
`MessageReader<Action>`. Add both systems to `Update`,
`.chain()`ed.

</details>

Further reading: [`examples/input/keyboard_input.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input.rs).

---

Next: [Transforms](20-transforms.md)
