<!-- Written by tools/gen_guide.py from exercises/27_scenes. Change the exercises, not this file. -->

# Scenes: BSN and World Serialization

Describe entities with `bsn!`, combine such scenes, and save a world to text and load it again.

You are the new architect in town. First you draw blueprints: `bsn!` describes an
entity with its components and children, and you can stamp out, combine and vary such
scenes like ordinary functions. Then you keep an archive: a `DynamicWorld` copies what
has been built into a text file, and builds it again after the fire.
There is no window here. To see `bsn!` draw a real user interface, run Bevy's own
example `scene/bsn` (cargo run --example bsn, in the Bevy repository).

![A bsn! blueprint of a cottage becomes three entities. A DynamicWorld writes them to a RON file, and write_to_world builds them again.](../../images/guide/27_scenes.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## scenes1: The Room That Ate the House

You have inherited an architect's office, and a drawer full of blueprints. The
first client is upset: the cottage was ordered with three rooms, and the builders
delivered a single room with all the names scratched out but one.

A `Scene` is a blueprint: it describes an entity, its components and its children,
but spawns nothing by itself. You draw one with the `bsn!` macro (Bevy Scene
Notation) and build it with `spawn_scene`, on `World` or on `Commands`:

```rust
world.spawn_scene(bsn! {
    #Barn                            // adds `Name::new("Barn")`
    Barn { doors: 2 }                // other fields keep their default values
    Painted                          // a component with only default values
    Children [
        #Stable Horse { legs: 4 }    // first child: a Name and a Horse
        --
        #Loft Children [ Owl ]       // second child, with a child of its own
    ]
})?;
```

Whitespace (a newline is no different from a space) separates *components of the
same entity*. Two dashes `--` separate *entities*. Components used in `bsn!` like
this need `Default` and `Clone`.

> **Your task.** Correct the cottage's blueprint.

Open [`exercises/27_scenes/scenes1.rs`](../../../exercises/27_scenes/scenes1.rs), and check it with:

```console
$ bevy-rustling run scenes1
```

<details>
<summary>Hint</summary>

All three names and rooms sit in the same list item, so they are patched onto one single
child, and the last one wins. What tells `bsn!` that a new entity begins?
The fireplace needs a `Children [ .. ]` of its own, in the kitchen's list item.

</details>

Further reading: [`bsn` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/prelude/macro.bsn.html).

## scenes2: Rubber Stamps

Drawing every room by hand takes all day. A real architect owns rubber stamps:
one stamp says "room", and you fill in the name and the number of windows. Yours
seem to have dried out: every room comes out the same, whatever you fill in.

A stamp is a plain Rust function that returns `impl Scene`. Its parameters can be
used as field values. A plain variable or literal goes in as it is, any bigger
expression goes in braces. `@` includes one scene in another:

```rust
fn horse(name: String, age: u32) -> impl Scene {
    bsn! {
        Name(name)                   // `#Bella` only works for fixed names
        Horse { age, teeth: {age * 2} }
    }
}

fn stable(foals: u32) -> impl Scene {
    let foals: Vec<_> = (0..foals).map(|n| horse(format!("Foal {n}"), 0)).collect();
    bsn! {
        Children [
            @horse("Bella".to_string(), 9)
            --
            {foals}                  // a whole list of scenes, one child each
        ]
    }
}
```

(Why `String` and not `&str`? The blueprint is used later, after the function has
returned, so it has to own its values.)

> **Your task.** Refill the `room` stamp, then use it to draw a guesthouse of any size.

Open [`exercises/27_scenes/scenes2.rs`](../../../exercises/27_scenes/scenes2.rs), and check it with:

```console
$ bevy-rustling run scenes2
```

<details>
<summary>Hint</summary>

`#Room` is always the literal name "Room". For a name that is computed, patch the `Name`
component: `Name(..)` accepts a variable. The number of curtains is an expression, too.
For the guest rooms, build a `Vec` of scenes with an iterator (`map` and `collect`)
before the `bsn!`, and put the variable in braces as an item of the `Children` list.

</details>

Further reading: [`examples/scene/bsn.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/bsn.rs).

## scenes3: Tracing Paper

Nobody designs a house from scratch. You take the drawing of the family home, lay
a sheet of tracing paper on top, and draw only what is different. But the sheets on
your desk are out of order, and the builders follow them to the letter.

The entries of a scene are applied from top to bottom, and `Horse { age: 3 }` does
not replace the whole component. It is a *patch*: it changes `age`, and leaves the
other fields as the earlier entries made them (or at their defaults, if there were
none). That is how one scene inherits from another:

```rust
fn horse() -> impl Scene { bsn! { Horse { age: 9, name: "Bella" } } }

bsn! { @horse() Horse { age: 3 } }    // age 3, still called Bella
bsn! { Horse { age: 3 } @horse() }    // age 9: the include had the last word
bsn! { @horse() Horse::foal() }       // a ready-made value replaces ALL fields
```

`Children [..]` entries add up: an included scene's children are kept, and yours
come after them. A scene can also be a parameter, `base: impl Scene`. As it is a
variable and not a function call, include it with `@base` or `@{base}`.

> **Your task.** Every variation should differ from its base *only* where it says so.

Open [`exercises/27_scenes/scenes3.rs`](../../../exercises/27_scenes/scenes3.rs), and check it with:

```console
$ bevy-rustling run scenes3
```

<details>
<summary>Hint</summary>

Read each blueprint from top to bottom, as the builders do. Who has the last word on
`chimneys` in the bakery? In the manor, `House::with_floors(4)` is a complete `House`
with a value for every field; a patch names just the field that changes.
The porch needs to include its `base` first; the new roof and the child come after it.

</details>

Further reading: [`scene` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/scene/index.html#patching).

## scenes4: The Impatient Inspector

A house may only be lived in once the inspector has counted its rooms and nailed
a certificate to the door. This inspector turns up the moment a site is reserved,
sees an empty field, certifies "a house with 0 rooms", and goes for lunch.

`spawn_scene` builds at once, but it fails if the blueprint needs assets that are
still loading. `queue_spawn_scene` is the patient version: it hands you the
(still empty) root entity right away, and fills it in when all is ready. That is
in the `SpawnScene` schedule, between `Update` and `PostUpdate`: this very frame if
there is nothing to wait for, or many frames later if there is.

So do not guess when it will be done, let the scene tell you. When an entity and
all of its descendants are finished, Bevy triggers the entity event `Ready` on it
(children first, the root last). `on(..)` puts an observer in the blueprint, and it
will watch the entity it is written on:

```rust
bsn! {
    Stable
    on(ring_the_bell)
    Children [ Horse -- Horse ]
}

fn ring_the_bell(ready: On<Ready>, stables: Query<&Children>) {
    // `ready.entity` is the stable, and both horses are inside.
}
```

> **Your task.** Make the inspection part of every house's blueprint, so that it
> happens when that house is finished. Rooms may be added to a blueprint later, so the
> certificate has to state what was counted, not what was ordered.

Open [`exercises/27_scenes/scenes4.rs`](../../../exercises/27_scenes/scenes4.rs), and check it with:

```console
$ bevy-rustling run scenes4
```

<details>
<summary>Hint</summary>

The first parameter of an observer is `On<Ready>`, and `.entity` is the house that is
finished; look up its `Children` with `query.get(..)`. Attach the observer with
`on(inspect)` next to `House` in the blueprint, not with `add_observer`: `Ready` is also
triggered for every room. The system registration and `BuildingSite` can then go.

</details>

Further reading: [`Ready` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/scene/struct.Ready.html).

## scenes5: The Fireproof Archive

The city wants every finished house on file, in case of fire. `bsn!` describes
what to build; now you need the reverse: look at what has been built, and write it
down. Your first attempt filed the pigeons on the roof, the love letter you wrote
on the back of a drawing, and somehow lost the owner's name.

A `DynamicWorld` is a reflected copy of some entities and resources.
`DynamicWorld::from_world` copies everything it can, which is rarely what you want
(an app's clock is in there too, and cannot even be written as text). Pick what to
copy with a `DynamicWorldBuilder`:

```rust
let registry = world.resource::<AppTypeRegistry>().read();
let copy = DynamicWorldBuilder::from_world(world, &registry)
    .deny_component::<Fleas>()               // filters come first..
    .extract_entities(horses.into_iter())    // ..then the entities to copy
    .build();
let text: String = copy.serialize(&registry)?;    // RON, as in chapter 26
```

It works through reflection, so it can only see components that have both
`#[derive(Reflect)]` and `#[reflect(Component)]`. Any other component is skipped
*without a word*: if something is missing from a save file, look there first.

> **Your task.** File every house with its floors and owner, and nothing else.

Open [`exercises/27_scenes/scenes5.rs`](../../../exercises/27_scenes/scenes5.rs), and check it with:

```console
$ bevy-rustling run scenes5
```

<details>
<summary>Hint</summary>

Compare the attributes of `Owner` with those of `House`: deriving `Reflect` makes a type
inspectable, but the builder also has to know that it is a component.
In `archive`, collect the houses into a `Vec<Entity>` with `world.query_filtered`, then
use `DynamicWorldBuilder` with `deny_component` before `extract_entities`.

</details>

Further reading: [`DynamicWorldBuilder` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/world_serialization/struct.DynamicWorldBuilder.html).

## scenes6: Out of the Ashes

There was a fire. The house is gone, but its save file survived, so you rebuild it
room by room. Then a guest opens the kitchen door and falls into the void: the
door still leads to the *old* hall, which burned down.

An `Entity` is only an ID, and it means nothing in another world. When a
`DynamicWorld` is written into a world, its entities get new IDs. An `EntityHashMap`
keeps the books, from old ID to new ID:

```rust
let mut map = EntityHashMap::default();
saved.write_to_world(world, &mut map)?;      // spawns, inserts, fills in `map`
let new_horse = map[&old_horse];             // `map.values()`: all new entities
```

IDs *inside* components need the same translation. Bevy does it for `ChildOf` and
`Children`, and for every field of yours that you mark with `#[entities]`:

```rust
#[derive(Component, Reflect)]
#[reflect(Component)]
struct RiddenBy { #[entities] rider: Entity }
```

Loading only ever *adds* to a world. Clearing away what is still standing is your
job, or the player ends up with two houses. And resources are saved only if
you ask: `.allow_resource::<R>()`, then `.extract_resources()`.

Your mission, a complete save game:
1. `save` should also save the `StandingIn` resource.
2. `Door` and `StandingIn` should lead to the new rooms after loading.
3. `load` should replace the current house by the saved one, and mark every entity
   it brought back as `Restored`.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/27_scenes/scenes6.rs`](../../../exercises/27_scenes/scenes6.rs), and check it with:

```console
$ bevy-rustling run scenes6
```

<details>
<summary>Hint</summary>

Take it in this order. (1) `load`: collect the entities with a `House` and `despawn` them,
then call `saved.write_to_world` with a fresh `EntityHashMap`, then loop over the map's
values. (2) If doors lead to the void or to a stranger, an `Entity` field was not
translated: mark it with `#[entities]`. (3) In `save`, `allow_resource` must come before
`extract_resources`.

</details>

Further reading: [`examples/scene/world_serialization.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/world_serialization.rs).

---

Next: [Tasks, Diagnostics, Logging](28-tasks.md)
