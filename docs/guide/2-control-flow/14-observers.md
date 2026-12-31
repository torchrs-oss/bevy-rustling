<!-- Written by tools/gen_guide.py from exercises/14_observers. Change the exercises, not this file. -->

# Events and Observers

Run code at the moment something happens, on one entity or along a chain of them.

You are standing at the mouth of a trapped dungeon corridor. Plates click, wires
snap, levers creak, and every trap must answer at once. That is a job for events
and observers: code that runs the moment something happens, not when the schedule
gets around to it. You will aim events at single entities, listen to components
coming and going, let a blow travel through layers of armour, and finally set off
a chain reaction.

![A Strike with damage 30 is triggered on a cloak. The cloak's observer absorbs 3, the plate's absorbs 20, and the knight at the root of the ChildOf chain feels the remaining 7.](../../images/guide/14_observers.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## observers1: The Pressure Plate

A long, dark corridor. Every flagstone looks the same, except the one that
goes *click*. Darts should fly the instant somebody steps on it, but the
dungeon's builder never connected the plate to the dart launcher.

An `Event` is something that *happens*. You define it as a struct and
`trigger` it. An observer is a system that runs in answer. Its first
parameter is `On<E>`, which gives you the event's fields:

```rust
#[derive(Event)]
struct BellRung { loudness: u32 }

fn wake_guard(bell: On<BellRung>) { println!("{}!", bell.loudness); }

commands.trigger(BellRung { loudness: 3 });
```

An observer is not part of a schedule like `Update`: you hand it to the app
with `app.add_observer(..)`, and it runs once for every matching trigger. If
nobody observes an event, triggering it silently does nothing.

> **Your task.** Connect the plate to the launcher.

Open [`exercises/14_observers/observers1.rs`](../../../exercises/14_observers/observers1.rs), and check it with:

```console
$ bevy-rustling run observers1
```

<details>
<summary>Hint</summary>

The event is triggered and the observer function is finished, but the app has
never heard of it. `App` has a method for observers next to `add_systems`. It
takes only the function: which event it reacts to is already in its `On<..>`.

</details>

Further reading: [`examples/ecs/observers.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs).

## observers2: The Axe That Fell Too Late

A tripwire, and above it an axe. The hero snaps the wire and sprints on, all
within one frame. The axe hears about it by *message*, politely waits for its
turn in the schedule, and splits an empty floor.

Messages and events both say "this happened", but they are delivered differently:

* A **message** is put in a mailbox. A reader system finds it when the
  schedule next runs that reader: later this frame, or in the next one.
* An **event** is not stored anywhere. Triggering it runs its observers right
  there, before anything else continues.

One detail: `commands.trigger(..)` is a command, so it waits in the queue like
every other command. When the queue is applied, the observers run. In a
`.chain()`, that is before the next system starts. (With `&mut World` you can
call `world.trigger(..)`, which does not wait at all.)

> **Your task.** Turn `WireSnapped` from a message into an event, and `swing_axe`
> from a scheduled system into an observer, so the axe falls before the sprint.

Open [`exercises/14_observers/observers2.rs`](../../../exercises/14_observers/observers2.rs), and check it with:

```console
$ bevy-rustling run observers2
```

<details>
<summary>Hint</summary>

There are four places to change: the derive (`Event`), `snap_wire` (it needs
`Commands` and `trigger`), `swing_axe` (its first parameter becomes
`On<WireSnapped>`, and the loop goes away: an observer runs once per event), and
the plugin (`add_observer` replaces both the message and the `PostUpdate` system).

</details>

Further reading: [`Event` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/event/trait.Event.html).

## observers3: One Statue at a Time

Stone knights line both walls. Tap one with a hammer and it should crack.
Right now, tapping one cracks *all* of them, and the noise is dreadful.

A plain `Event` happens to the world in general. An `EntityEvent` happens *to
one entity*, its target. The target is stored in a field called `entity`:

```rust
#[derive(EntityEvent)]
struct Poke { entity: Entity, strength: u32 }

commands.trigger(Poke { entity: sleeping_dragon, strength: 1 });

fn wake(poke: On<Poke>, mut dragons: Query<&mut Dragon>) {
    // `poke.entity` is the dragon that was poked: look up that one only.
}
```

An observer added with `add_observer` still hears about *every* target, so it
is the observer's job to look at `poke.entity`. The target may lack the
component you want (somebody poked a chair), so expect `query.get_mut(..)`
to return an `Err` and ignore it.

> **Your task.** Make `HammerBlow` an `EntityEvent` and crack only its target.

Open [`exercises/14_observers/observers3.rs`](../../../exercises/14_observers/observers3.rs), and check it with:

```console
$ bevy-rustling run observers3
```

<details>
<summary>Hint</summary>

Give `HammerBlow` an `entity: Entity` field and derive `EntityEvent` instead of
`Event`. In the observer, `blow.entity` tells you who was hit, and
`statues.get_mut(..)` looks up a single entity instead of looping over all.

</details>

Further reading: [`EntityEvent` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/event/trait.EntityEvent.html).

## observers4: Two Levers

Two levers stick out of the wall. The brass one opens the door. The bone one
opens the pit under your feet. Whoever wired them up connected both levers to
both mechanisms, so every visitor gets a door *and* a pit.

`app.add_observer(f)` is global: `f` runs whichever entity is targeted. You can
also attach an observer to one entity, and it runs only for events that target
that entity:

```rust
commands.spawn(Dragon).observe(breathe_fire);   // this dragon only
```

This is how you give things individual behaviour (think of buttons in a menu)
without a marker component and an `if` for each. Such an observer goes away
together with the entity it watches.

> **Your task.** Attach each mechanism to its own lever, and to nothing else.

Open [`exercises/14_observers/observers4.rs`](../../../exercises/14_observers/observers4.rs), and check it with:

```console
$ bevy-rustling run observers4
```

<details>
<summary>Hint</summary>

`commands.spawn(..)` returns `EntityCommands`, and those have an `observe` method
that takes the same functions as `add_observer`. Do not forget to take the global
observers out of the plugin.

</details>

Further reading: [`EntityCommands::observe` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html#method.observe).

## observers5: The Torch Keeper's Journal

An old ghost writes down everything that happens to the torches. He has three
rules, but he reacts to the wrong moments and his journal is full of nonsense.

You do not have to trigger everything yourself. Bevy triggers *lifecycle
events* on an entity whenever its components come and go. You name the
component you care about, and the target is again in the `entity` field:

| observe            | runs when `T`                                            |
|--------------------|----------------------------------------------------------|
| `On<Add<T>>`       | was added to an entity that did not have it              |
| `On<Insert<T>>`    | was added, or its value was replaced by a new insert     |
| `On<Discard<T>>`   | is about to lose its value: replaced, removed, despawned |
| `On<Remove<T>>`    | is about to leave the entity: removed, or despawned      |
| `On<Despawn<T>>`   | is on an entity that is about to be despawned            |

Changing a component through `&mut T` triggers none of these.

The ghost's rules:
1. Write "lit" when a torch starts burning. Adding fuel to a burning torch
   (inserting `Burning` again) is not worth any ink.
2. Write "out" when a torch stops burning, whatever the reason.
3. Write "smashed" when a torch, burning or not, is destroyed (despawned).
   A stick that merely stops being a `Torch` was not smashed.

> **Your task.** Pick the right lifecycle event for each of the three observers.

Open [`exercises/14_observers/observers5.rs`](../../../exercises/14_observers/observers5.rs), and check it with:

```console
$ bevy-rustling run observers5
```

<details>
<summary>Hint</summary>

Go through the table in the header row by row. For rules 1 and 2, ask which events
do not run when a value is merely replaced. For rule 3, check two things: which
event is only about despawning, and which component every torch has, even a cold one.

</details>

Further reading: [`lifecycle` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/index.html).

## observers6: Spilled Gold

The dungeon taxes treasure, so it always knows how much gold is being carried
through the corridor. And when a pouch is lost, its gold spills on the floor.
The bookkeeping is wrong as soon as anybody swaps a pouch for a bigger one.

`Discard<T>` and `Remove<T>` run just *before* the value goes away. Inside the
observer an ordinary query can still read it, one last time:

```rust
fn last_words(gone: On<Remove<Ghost>>, ghosts: Query<&Ghost>) {
    let ghost = ghosts.get(gone.entity).unwrap();   // still there!
}
```

What happens when `Pouch(5)` is replaced by inserting `Pouch(8)`?

1. `Discard` runs. Queries see the old value, 5.
2. `Insert` runs. Queries see the new value, 8.

`Add` and `Remove` do not run at all: the entity had a pouch all along. So
`Insert` + `Discard` follow the *value*, `Add` + `Remove` follow the *presence*.

> **Your task.** Keep `CarriedGold` equal to the sum of all pouches, and spill the
> gold of a pouch that is really lost (not of one that is merely swapped).

Open [`exercises/14_observers/observers6.rs`](../../../exercises/14_observers/observers6.rs), and check it with:

```console
$ bevy-rustling run observers6
```

<details>
<summary>Hint</summary>

`count_in` and `count_out` have the right bodies but follow the presence of a
pouch, while the sum depends on its value. Which pair of events follows the value?
The third observer looks almost like `count_out`, with `ResMut<FloorGold>`; it
must not run for a swap, so it needs the event that follows the presence.

</details>

Further reading: [`examples/ecs/removal_detection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/removal_detection.rs).

## observers7: Layers of Armour

A knight stumbles into a swinging blade. The blade hits whatever is outermost:
first the cloak, then the breastplate under it, and only then the knight. Each
layer absorbs some of the damage. Right now, the blow lands on the cloak and is
never heard of again: our knight is immortal.

The layers are linked with `ChildOf(parent)`, a component that makes an entity
the child of another. (Chapter 16 is all about it.) Here: cloak -> plate -> knight.

An `EntityEvent` can *propagate*: after the observers of its target have run, it
is triggered again on the target's parent, then on the parent's parent, and so
on. You switch this on with an attribute:

```rust
#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
struct Shout { entity: Entity, volume: u32 }
```

While it travels, `shout.entity` is always the *current* stop. All stops share
one event value, so with `mut shout: On<Shout>` an observer can change a field
for those further up, or end the journey with `shout.propagate(false)`.

> **Your task.** 1. Let `Strike` travel from child to parent.
> 2. In `absorb`, lower the damage by the layer's `Armour`. If nothing is left,
>    stop the strike: the knight should not feel it at all.

Open [`exercises/14_observers/observers7.rs`](../../../exercises/14_observers/observers7.rs), and check it with:

```console
$ bevy-rustling run observers7
```

<details>
<summary>Hint</summary>

The attribute goes between the derive and the struct, exactly as in the header.
To change the event, the parameter has to be `mut strike: On<Strike>`; then you can
assign to `strike.damage`. `saturating_sub` avoids going below zero. Call
`strike.propagate(false)` only when the damage has dropped to zero.

</details>

Further reading: [`examples/ecs/observer_propagation.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observer_propagation.rs).

## observers8: Chain Reaction

The end of the corridor is blocked by a vault door. Between you and it stand
some powder kegs, each with a fuse. You have one match.

This puzzle needs the whole chapter: events, targets, lifecycle events and
propagation. The new trick is that observers can trigger further events. The
rules of the powder room:

1. A fuse is a child of its keg. Lighting the fuse (`Ignite`) ignites the keg.
2. An ignited keg is despawned, and causes a `Blast` with the keg's `at` and
   `power`. Igniting anything that is not a keg causes nothing.
3. A blast reaches everything at a distance of `power` or less. Every keg in
   reach is ignited, every door in reach gets the `Broken` component.
4. `KegsLost` counts the kegs that are gone, however they went (even if a rat
   drags one away without a bang).

Beware: a blast also reaches the spot it came from. If a keg is still standing
there when its own blast goes off, it ignites again, and again, and... Commands
are applied in the order you queue them, together with everything they trigger.
And two blasts may reach the same keg: the second finds it already gone, so do
not `unwrap` your queries.

> **Your task.** Write the observers and register them in `powder_room`.

Open [`exercises/14_observers/observers8.rs`](../../../exercises/14_observers/observers8.rs), and check it with:

```console
$ bevy-rustling run observers8
```

<details>
<summary>Hint</summary>

Work rule by rule. `Ignite` needs the same attribute as in the last puzzle. The
observer for `Ignite` looks up the keg with `kegs.get(..)` and returns early on
`Err`; it queues the despawn first and the `Blast` second. The observer for `Blast`
loops over kegs and doors and compares `(a - b).abs()` with the power. For rule 4,
one lifecycle event covers both a despawn and a removed component.

</details>

Further reading: [`examples/ecs/observers.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs).

---

Next: [Change Detection](15-change-detection.md)
