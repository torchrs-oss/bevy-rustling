<!-- Written by tools/gen_guide.py from exercises/25_animation. Change the exercises, not this file. -->

# Animation

Write animation clips from curves, play and blend them, and fire events from inside a clip.

The lights go down in the puppet theatre. So far you moved things yourself, one
system and one frame at a time. Now you write scripts instead: clips made of
curves, played by an `AnimationPlayer` and blended into each other, with events
that fire at just the right moment. The curves of the maths chapter return here.
The theatre is dark (there is no window), so the tests check poses at given times.
To see it all move, run the official examples `animated_transform` and
`animation_graph`.

![Top, a curve through three keyframes gives the height of a puppet at every moment, with a playhead and the puppet moving together. Below, a crossfade: the weight of rest falls to 0 as soar rises to 1.](../../images/guide/25_animation.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## animation1: Up on a String

Welcome to the puppet theatre! The first number is simple: Pierrot rises from
the floor, hangs in the air, and sinks back down. The strings are tied and the
puppeteer is ready, but the script she was handed is a blank page.

That script is an `AnimationClip`: an asset that says how properties change
over time. A clip is a collection of curves, and each curve needs three things:

  1. a *target*: an `AnimationTargetId`, saying which puppet (or part) moves;
  2. a *property*: `animated_field!(Component::field)`, saying what changes;
  3. a *curve*: the value at every moment, in seconds.

Animators think in keyframes: "be here at this time". An
`AnimatableKeyframeCurve` takes `(time, value)` pairs and fills in the rest:

```rust
let grow = AnimatableKeyframeCurve::new([
    (0.0, Vec3::ONE),
    (0.5, Vec3::splat(3.0)),
])
.unwrap(); // an Err if there are fewer than two keyframes
clip.add_curve_to_target(
    target,
    AnimatableCurve::new(animated_field!(Transform::scale), grow),
);
```

The clip grows as long as its longest curve. No system of yours has to touch
the `Transform`: Bevy samples the clip and writes the pose in `PostUpdate`.

> **Your task.** Write Pierrot's clip.

Open [`exercises/25_animation/animation1.rs`](../../../exercises/25_animation/animation1.rs), and check it with:

```console
$ bevy-rustling run animation1
```

<details>
<summary>Hint</summary>

The example in the header is nearly what you need: it animates `Transform::scale`
with two keyframes, and you want `Transform::translation` with three. The function
already receives the target, so pass that on to `add_curve_to_target`.

</details>

Further reading: [`examples/animation/animated_transform.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/animated_transform.rs).

## animation2: Who Pulls the Strings?

Columbine is made of two parts: a body, and a hand that is a child of the
body. Her clip is written: the body sways while the hand waves. Yet the curtain
is up and she hangs there like laundry. Somebody forgot to tie the strings.

Four pieces connect a clip to an entity. Two belong to the *puppeteer*:

  - `AnimationGraphHandle`: points at an `AnimationGraph` asset, which holds
    the available clips. Each clip in it is a node with an index.
  - `AnimationPlayer`: which of those nodes are playing, and how far along they
    are. A new player plays nothing until you call `player.play(node)`.

And two belong to *every part that moves*:

  - `AnimationTargetId`: which curves of the clip are meant for me?
  - `AnimatedBy(entity)`: which entity has the player that moves me?

A target id is a hash of names. By convention it is the whole path of names
from the top of the puppet to the part, so that a left and a right "finger"
differ: `AnimationTargetId::from_names([&arm, &finger].into_iter())`.

If a piece is missing or an id does not match, there is no error: the part
just hangs still. Remember that when your own animation does nothing!

> **Your task.** Tie the missing strings. The clip itself is fine. Here the body
> is also the puppeteer, which is common but not required.

Open [`exercises/25_animation/animation2.rs`](../../../exercises/25_animation/animation2.rs), and check it with:

```console
$ bevy-rustling run animation2
```

<details>
<summary>Hint</summary>

There are three knots to tie. `player.play(..)` takes the node index that
`from_clip` returned (and needs a `mut` player). The hand's id is built with
`from_names`, from the body's name and then the hand's, as `greeting_clip` does it.
`AnimatedBy(body)` belongs on both parts; the body's own id is only known after the
spawn, so insert it afterwards with `commands.entity(body)`.

</details>

Further reading: [`AnimatedBy` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimatedBy.html).

## animation3: Three Bows, No More

Three performers share one script, a rise from height 0 to 1 that takes one
second. But each has to perform it in their own way:

  - the drumstick goes up again and again, for as long as the show lasts;
  - Harlequin does it exactly three times, then stays up;
  - the curtain rises only once and stays up, but at half the speed.

`AnimationPlayer::play(node)` returns `&mut ActiveAnimation`, the settings of
that one playback, made for chaining:

```rust
player.play(node).set_speed(3.0).set_repeat(RepeatAnimation::Count(10));
```

`RepeatAnimation` (from `bevy::animation`) is `Never` (the default), `Count(n)`
for n runs in total, or `Forever`, for which `.repeat()` is a shortcut. A
finished animation holds its last pose.

There is a second problem. The stage manager calls out the acts on *every*
frame, and everybody twitches at the first beat and gets no further. Two
methods look alike here:

  - `start(node)` plays from the beginning, even if the node is playing already;
  - `play(node)` starts the node only if it is not active, and otherwise leaves
    its progress alone.

> **Your task.** Stop the twitching and give each role its own playback settings.
> An act that was stopped by somebody else should begin again at the next call.

Open [`exercises/25_animation/animation3.rs`](../../../exercises/25_animation/animation3.rs), and check it with:

```console
$ bevy-rustling run animation3
```

<details>
<summary>Hint</summary>

`play` leaves a running animation alone, `start` rewinds it. Then use the methods of
`ActiveAnimation` in each arm: `repeat`, `set_repeat` with a `RepeatAnimation`, and
`set_speed`. They return a reference, so end the line with a semicolon inside braces.

</details>

Further reading: [`ActiveAnimation` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/animation/struct.ActiveAnimation.html).

## animation4: The Moth Must Not Teleport

The paper moth has two acts: resting on the floor (height 0) and soaring under
the roof (height 4). On cue it should glide from one to the other. Instead it
vanishes from the floor and pops up at the ceiling. A child starts to cry.

An `AnimationPlayer` can play several nodes of its graph at once. When they
animate the same property, the results are *blended* by their weights: with
weights 0.75 and 0.25 the pose is three quarters the first animation. So a
smooth change is a crossfade: the old weight sinks to 0 as the new one rises.

Bevy does this bookkeeping for you with the `AnimationTransitions` component,
which sits next to the `AnimationPlayer`:

```rust
transitions.play(&mut player, run_node, Duration::from_millis(200)).repeat();
```

It fades out whatever *it* played last, and stops it when the fade is over.
Two consequences: play everything through it, including the first animation,
and do not stop the old animation yourself, or there is nothing left to fade.

> **Your task.** Let the moth glide between its acts in one second.

Open [`exercises/25_animation/animation4.rs`](../../../exercises/25_animation/animation4.rs), and check it with:

```console
$ bevy-rustling run animation4
```

<details>
<summary>Hint</summary>

`moth_controls` can return a tuple with `AnimationTransitions::new()` in it. Then add
`&mut AnimationTransitions` to the query and call `play` on that instead of on the
player: it wants the player, the node and a `Duration`. If the moth still teleports,
look for a line that stops the old act before it can fade.

</details>

Further reading: [`AnimationTransitions` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/animation/transition/struct.AnimationTransitions.html).

## animation5: The Grand Finale

The tumblers! Each one somersaults across the stage, hits the boards twice in
a cloud of dust, and then hangs swaying on its strings while the crowd roars.
The dust has to fly at the exact moment of the landing, and the swaying has to
begin when the somersault is over. Timers would drift; the script itself knows.

A clip can carry events as well as curves. The event is triggered when playback
passes its time, and you react with an ordinary observer:

```rust
#[derive(AnimationEvent, Clone)]     // note: `Clone` is needed too
struct Meow { volume: u32 }

clip.add_event(0.5, Meow { volume: 7 });

fn on_meow(meow: On<Meow>, cats: Query<&Name>) {
    let cat = meow.trigger().target; // the entity with the AnimationPlayer
    println!("{:?}: {}", cats.get(cat), meow.volume);
}
```

An event at the very end of a clip still fires, which makes it a fine signal
that the clip is over.

The rules of the finale:
  1. The somersault clip triggers `Thud { dust: 3 }` at 1 s, `Thud { dust: 5 }`
     at 1.5 s and `ActOver` at 2 s.
  2. A new tumbler (think of `Added`) starts its somersault at once, and performs
     it once.
  3. A `Thud` adds its `dust` to the `Dust` of the tumbler that landed, only.
  4. On `ActOver`, that tumbler crossfades to `sway` in half a second, and
     sways for ever.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/25_animation/animation5.rs`](../../../exercises/25_animation/animation5.rs), and check it with:

```console
$ bevy-rustling run animation5
```

<details>
<summary>Hint</summary>

Work rule by rule; the tests are numbered the same way. For rule 2, a system with an
`Added<AnimationPlayer>` filter sees each new tumbler once. Start the somersault
through `AnimationTransitions` as well (`Duration::ZERO` means no fade), otherwise
rule 4 has nothing to fade from. In the observers, `.trigger().target` is the tumbler
to look up with `get_mut`.

</details>

Further reading: [`examples/animation/animation_events.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/animation_events.rs).

---

Next: [Reflection](26-reflection.md)
