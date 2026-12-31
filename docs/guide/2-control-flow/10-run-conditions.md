<!-- Written by tools/gen_guide.py from exercises/10_run_conditions. Change the exercises, not this file. -->

# Run Conditions

Decide whether a system runs at all, with conditions of your own and the ones Bevy provides.

You keep the lighthouse at Gull Rock, where almost nothing should happen all the
time. Run conditions decide whether a system runs at all: write your own, use the
built-in ones, combine them, guard a whole system set, and learn when a condition
is actually asked.

![Six frames. When the sky is dark the condition is_dark returns true, the gate opens and turn_lens runs. In the other frames the gate stays shut and the system is skipped.](../../images/guide/10_run_conditions.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## run_conditions1: Not in Broad Daylight

You are the new keeper of the Gull Rock lighthouse. The old keeper left the
lens turning all day long, and the oil bill has arrived.

A system added with `add_systems` runs every time its schedule runs. A
*run condition* lets you say "only if ...". It is a system of its own that
returns `bool`, and it may only READ the world (`Res`, not `ResMut`):

```rust
fn is_hungry(belly: Res<Belly>) -> bool { belly.food == 0 }

app.add_systems(Update, eat.run_if(is_hungry));
```

Bevy asks the condition first, and skips the system when the answer is
`false`. The system itself stays simple and knows nothing about the rule.

> **Your task.** Turn the lens only when it is dark outside.

Open [`exercises/10_run_conditions/run_conditions1.rs`](../../../exercises/10_run_conditions/run_conditions1.rs), and check it with:

```console
$ bevy-rustling run run_conditions1
```

<details>
<summary>Hint</summary>

A run condition looks like any other system: it takes `Res<Sky>` and returns
`bool`. Attach it with `.run_if(...)` on the system inside `add_systems`.

</details>

Further reading: [`examples/ecs/run_conditions.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/run_conditions.rs).

## run_conditions2: The Foghorn and the Empty Sea

The lighthouse now has a foghorn and a speaking trumpet. The horn needs to
know how thick the `Fog` is, but on clear days there is no `Fog` resource at
all, and a system that asks for a missing `Res` is an error. The keeper also
keeps shouting "Ahoy!" at an ocean with no ships on it.

You do not have to write every condition yourself. The prelude has a set of
ready-made ones (Bevy calls them `common_conditions`), for example:

* `resource_exists::<R>`: the resource `R` is in the world
* `resource_equals(value)`: the resource equals `value`
* `any_with_component::<C>`: at least one entity has a `C`
* `run_once`: true the first time only

They go inside `run_if` just like your own:
`open_shop.run_if(resource_exists::<Shopkeeper>)`

> **Your task.** Sound the horn only when there is fog, and hail only when
> there is a ship to hear it.

Open [`exercises/10_run_conditions/run_conditions2.rs`](../../../exercises/10_run_conditions/run_conditions2.rs), and check it with:

```console
$ bevy-rustling run run_conditions2
```

<details>
<summary>Hint</summary>

One condition asks whether a resource exists, the other whether any entity has
a component. Both take the type as `::<T>`. Each system needs its own `run_if`,
so call it on each system separately rather than on the whole tuple.

</details>

Further reading: [`common_conditions` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/common_conditions/index.html).

## run_conditions3: The Keeper's Rulebook

The harbour master has sent the official rulebook:

1. The lamp burns when it is dark OR foggy.
2. The bell rings when there is fog AND that fog is thick.
3. The keeper paints the tower when it is NOT dark and NOT foggy.

Run conditions can be combined into bigger ones:

* `a.and_then(b)`: both (`b` is only asked if `a` said yes, like `&&`)
* `a.or_else(b)` : either (`b` is only asked if `a` said no, like `||`)
* `not(a)`: the opposite

A condition can also be a closure, which is handy for tiny questions:
`sleep.run_if(|bed: Res<Bed>| bed.is_warm)`

> **Your task.** Make all three systems obey the rulebook.

Open [`exercises/10_run_conditions/run_conditions3.rs`](../../../exercises/10_run_conditions/run_conditions3.rs), and check it with:

```console
$ bevy-rustling run run_conditions3
```

<details>
<summary>Hint</summary>

Join conditions with `.or_else(..)` and `.and_then(..)`, and flip one with
`not(..)`. "Not dark and not foggy" is the same as "not (dark or foggy)".
`resource_exists::<Fog>` answers "is it foggy?".

</details>

Further reading: [`SystemCondition` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.SystemCondition.html).

## run_conditions4: The Last Drop of Oil

The night watch has three jobs, in order: burn a measure of oil, turn the
lens, and sign the logbook. They only happen if there is oil in the tank.
But on the night the LAST measure is burned, the lens never turns and
nobody signs the log.

`distributive_run_if` hands every system its own copy of the condition, and
each one asks again just before its system runs. After `burn_oil` has emptied
the tank, the others get a "no".

A run condition can instead guard a whole `SystemSet`. It is then asked
only ONCE per schedule run, before the first system of the set, and the
answer counts for every member:

```rust
app.configure_sets(Update, Picnic.run_if(is_sunny))
    .add_systems(Update, (unpack, eat).in_set(Picnic));
```

> **Your task.** Decide once per night whether the watch happens, for every
> member of `NightWatch`, including any apprentice who joins it later.

Open [`exercises/10_run_conditions/run_conditions4.rs`](../../../exercises/10_run_conditions/run_conditions4.rs), and check it with:

```console
$ bevy-rustling run run_conditions4
```

<details>
<summary>Hint</summary>

Replace `distributive_run_if` with a condition on the set itself:
`app.configure_sets(Update, NightWatch.run_if(...))`. The systems stay in the
set with `.in_set(NightWatch)`.

</details>

Further reading: [`IntoScheduleConfigs::run_if` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.IntoScheduleConfigs.html#method.run_if).

## run_conditions5: Storm Season

Time to run the whole lighthouse. The rules:

1. `NightWatch` (the lamp and the lens) works when it is dark OR foggy.
2. The foghorn sounds when there is fog, day or night.
3. The keeper hails ships only during the watch, and only if there is one.
4. New harbour `Orders` are flashed to the fleet, but only after dark. An
   order that arrives by day must wait for nightfall, not get lost.

One more built-in condition helps with rule 4: `resource_changed::<R>` is
true if `R` was added or modified since this condition last LOOKED.

That word matters. When you stack conditions, as in `.run_if(a).run_if(b)`,
Bevy asks every one of them each time, even if `a` already said no. So `b`
looks, and remembers that it looked. With `a.and_then(b)`, `b` is not asked
at all while `a` says no, so it has not looked yet.

> **Your task.** Wire up the lighthouse so that all four rules hold, using
> run conditions on the five given systems (no stand-ins).

Open [`exercises/10_run_conditions/run_conditions5.rs`](../../../exercises/10_run_conditions/run_conditions5.rs), and check it with:

```console
$ bevy-rustling run run_conditions5
```

<details>
<summary>Hint</summary>

Guard the set with `configure_sets`, and add `.in_set(NightWatch)` to the lamp,
the lens and the hail. The hail can have its own `run_if` on top. The horn is
not part of the watch. For the orders, replace the two stacked `run_if`s with a
single combined condition, so `resource_changed` only looks when it is dark.

</details>

Further reading: [`examples/ecs/run_conditions.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/run_conditions.rs).

---

Next: [States](11-states.md)
