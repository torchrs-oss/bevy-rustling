<!-- Written by tools/gen_guide.py from exercises/01_components. Change the exercises, not this file. -->

# Entities and Components

Define components, spawn entities with them, read and change them, and see what happens to an ID after a despawn.

Welcome to the beehive! An entity is just an ID; components are the data that
make it a queen, a worker or a drone. Here you will define components, spawn
bees, read them back from the `World`, change them, bundle them, and learn what
happens to an ID when its bee is gone.

![A table with one row per bee and one column per component type. Spawning a tuple of components fills a row. Below, an entity ID stops matching after its bee is despawned and the slot is reused.](../../images/guide/01_components.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## components1: Labels for the Hive

Welcome to the beehive! Every bee is an *entity*: nothing but an ID. What a
bee is and what it carries are *components* stuck onto that ID. A component
is an ordinary Rust type that derives `Component`, and it can take any shape:

```rust
#[derive(Component)] struct Drone;                  // marker: no data
#[derive(Component)] struct Age(u32);               // tuple struct
#[derive(Component)] struct Home { x: i32, y: i32 } // named fields
```

`world.spawn((A, B, C))` creates one entity holding all three, and `.id()`
tells you which entity that was. (`World` is the box holding all the data.)

> **Your task.** The queen's three labels are plain Rust types, and Bevy will not
> accept them yet. Turn each of them into a component.

Open [`exercises/01_components/components1.rs`](../../../exercises/01_components/components1.rs), and check it with:

```console
$ bevy-rustling run components1
```

<details>
<summary>Hint</summary>

The compiler says a type is not a `Component` or `Bundle`. Rust can write that
implementation for you: look at how the header's examples are annotated.

</details>

Further reading: [`Component` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html).

## components2: One Bee, One Job

An enum makes a fine component when something is exactly one of several
things:

```rust
#[derive(Component)]
enum Mood { Calm, Angry }
```

An entity holds at most ONE component of each type. `Mood::Calm` and
`Mood::Angry` are two values of the same type, `Mood`, so no single entity
can have both. If you want two moods at once, you want two entities.

An eager apprentice tried to register the whole colony in one `spawn` call.
Bevy stopped the program with a complaint about "duplicate components".

> **Your task.** Give the colony three bees, one for each role, and return
> their IDs in the order the function promises.

Open [`exercises/01_components/components2.rs`](../../../exercises/01_components/components2.rs), and check it with:

```console
$ bevy-rustling run components2
```

<details>
<summary>Hint</summary>

Call `world.spawn` three times, each with the `Bee` marker and one `Role`, and
keep each `.id()`.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## components3: Roll Call

The beekeeper wants to know who is who. Bevy ships a component for that:
`Name`, made with `Name::new("Maya")` and read with `name.as_str()`.

To read data back from the `World`, look up the entity and ask it for a
component type:

```rust
let age: Option<&Age> = world.entity(id).get::<Age>();
```

You get an `Option`, because an entity may simply not have that component.
Calling `unwrap` on it is a bet that it does.

> **Your task.** Give every new bee its name, and make the roll call cope with
> bees that carry no nectar at all (drones never do).

Open [`exercises/01_components/components3.rs`](../../../exercises/01_components/components3.rs), and check it with:

```console
$ bevy-rustling run components3
```

<details>
<summary>Hint</summary>

`spawn` accepts `Name::new(..)` like any other component. In `roll_call`,
`bee.get::<Nectar>()` is an `Option`: use `match` or `if let` for both cases.

</details>

Further reading: [`Name` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/name/struct.Name.html).

## components4: Rise and Shine

An entity is not stuck with the components it was born with. Borrow it
mutably with `world.entity_mut(id)` and change its outfit at any time:

```rust
world.entity_mut(id)
    .insert(Hat)         // adds `Hat`, or replaces the old one
    .remove::<Scarf>();  // takes `Scarf` off
```

Morning in the hive: a sleeping nurse bee is promoted to forager. She
should wake up, take the new job and pick up an empty pollen basket. The
current code "promotes" her by hiring a brand new bee, while the original
snores on.

> **Your task.** Change the bee you were given. Do not create any new ones.

Open [`exercises/01_components/components4.rs`](../../../exercises/01_components/components4.rs), and check it with:

```console
$ bevy-rustling run components4
```

<details>
<summary>Hint</summary>

Start from `world.entity_mut(bee)`. `insert` takes one component or a tuple of
them, and `remove::<T>()` takes a component off.

</details>

Further reading: [`EntityWorldMut` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.EntityWorldMut.html).

## components5: The Worker Kit

Spawning a worker means listing the same components over and over, and one
day somebody forgets one. A `Bundle` is a named set of components that
travel together:

```rust
#[derive(Bundle)]
struct PictureBundle { frame: Frame, canvas: Canvas }

world.spawn(PictureBundle { frame, canvas }); // same as spawn((frame, canvas))
```

A bundle is only packaging. The entity ends up with the separate components
(`Frame`, `Canvas`); there is no `PictureBundle` on it to look up later.

> **Your task.** Make `WorkerBundle` something Bevy can spawn. Then finish the
> kit, because workers are leaving the hive without a `Stinger`.

Open [`exercises/01_components/components5.rs`](../../../exercises/01_components/components5.rs), and check it with:

```console
$ bevy-rustling run components5
```

<details>
<summary>Hint</summary>

Add a derive for `Bundle` above the struct, then give it one more field and
fill that field in `worker`.

</details>

Further reading: [`Bundle` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/bundle/trait.Bundle.html).

## components6: Dusk at the Hive

An `Entity` is only an ID, like a ticket number. You may copy it, keep it in
a list and use it much later, but the bee behind it may be gone by then.
Despawning frees the entity's slot. A later spawn may reuse the slot under a
new *generation*, so an old ID never points at the newcomer.

`world.entity(id)` panics when the entity is gone. When that can happen, use
the forms that return a `Result` instead:

```rust
if let Ok(bee) = world.get_entity(id) { /* read it */ }
if let Ok(mut bee) = world.get_entity_mut(id) { /* change or despawn it */ }
```

> **Your task.** Write the evening routine. The roster was taken this morning,
> and not every bee on it survived the day. For each ID on the roster:
>
> 1. A bee that no longer exists is skipped.
> 2. A bee with worn out wings (`Wings(0)`) is despawned. Her nectar is lost.
> 3. Any other bee empties her belly into the hive: add her `Nectar` to the
>    hive's `Honey`, and remove the `Nectar` component from her. Some bees
>    carry none. All of these bees go into the returned list, in roster order.

Open [`exercises/01_components/components6.rs`](../../../exercises/01_components/components6.rs), and check it with:

```console
$ bevy-rustling run components6
```

<details>
<summary>Hint</summary>

Loop over the roster and start with `world.get_entity_mut(id)`; on `Err`,
`continue`. An entity you hold can `get`, `remove` and `despawn`. Add up the
nectar as you go and update the hive's `Honey` once the loop is done
(`world.get_mut::<Honey>(hive)` or `insert` a new value).

</details>

Further reading: [`entity` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/entity/index.html).

---

Next: [Systems and the App](02-systems.md)
