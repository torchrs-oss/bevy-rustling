<!-- Written by tools/gen_guide.py from exercises/36_puzzle_dungeon. Change the exercises, not this file. -->

# Final Puzzle: The Dungeon Tick

Build a small roguelike in five stages from everything in the course.

The last chapter. In five stages you will build a complete, tiny roguelike: packs
and armour, blows and loot, turns, monsters that walk, and a save game. In the
end the tests play a whole run from the first step to victory.

Nothing here is new, but everything meets: custom relationships, propagating
events, a schedule of your own, a custom system parameter, reflection. The files are
long, but your part is at the top: the current stage comes first, with all the TODOs,
and the finished stages follow below it. (So each file holds the answers to the one
before. No peeking!) There is no window: the dungeon is drawn as text.

![A small dungeon with a hero, a goblin, a bat and an amulet. An order from the queue runs the schedule Turn: Phase::Hero, Phase::Monsters, Phase::End. Below, an attack hits the armour first, then its wearer.](../../images/guide/36_puzzle_dungeon.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## dungeon1: What to Pack for a Dungeon

Welcome to the last chapter! Over five exercises you will build a complete, very
small roguelike: a hero (`@`), goblins, bats, loot, and an amulet to carry back to
the stairs. Each file contains the finished code of the stages before it, and leaves
more to you than the usual exercise. Today: things, and who has them.

What a thing *is* comes from required components. A `Sword` is one word to spawn, and
arrives as an `Item` with a `Name` and a `Blade`.

Who *has* a thing is a relationship, and we need two of them:

```text
HeldBy(hero)  on the item   <->   Backpack(vec![..])  on the hero
WornBy(hero)  on the item   <->   Wears(item)         on the hero
```

They differ in two ways. A pack holds many items, but a body has room for one piece of
armour: if the target side holds a plain `Entity` instead of a `Vec`, the relationship
is one-to-one, and a newcomer pushes the old one out. And only the pack *owns* things:
with `linked_spawn` on the target side, despawning an actor despawns the contents.

An item lies on the floor when it has a `Pos`. In a pack it has none.

> **Your task.** TODOs 1 to 4. To see your dungeon drawn as text, run
> `cargo run -p ch36_puzzle_dungeon --bin dungeon1`. (Works for all five stages.)

Open [`exercises/36_puzzle_dungeon/dungeon1.rs`](../../../exercises/36_puzzle_dungeon/dungeon1.rs), and check it with:

```console
$ bevy-rustling run dungeon1
```

<details>
<summary>Hint</summary>

1. `#[require(..)]` takes a list, and values are written like calls: see `Sword`.
2. `#[relationship(relationship_target = ..)]` goes on `HeldBy` and `WornBy`,
   `#[relationship_target(relationship = ..)]` on the other two. Add
   `linked_spawn` for the pack, and only there.
3. The pack is an `Option`, and not every item is a blade: `filter_map` over
   `pack.0` with `blades.get(..).ok()`, then `max()`.
4. You need `Commands`, a `Single` for the hero (entity, position, and
   `Option<&Wears>`), the items on the floor, and a `Query<&Armour>`. Remember
   the best armour so far in a variable and compare with that one, not with what
   the hero wore at the start: there may be two pieces in one pile. Inserting
   `WornBy` is enough, the old armour comes off by itself.

</details>

Further reading: [`examples/ecs/relationships.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs), [`Relationship` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/relationship/trait.Relationship.html).

## dungeon2: It Hit My Armour First

The dungeon is furnished, but everybody in it is immortal. Time for some violence,
as a chain of events:

```text
Attack { by, on } --> Hit on the armour --(travels on)--> Hit on the wearer --> Died
                      the armour absorbs a part           hit points go down    loot!
```

In the chapter on observers a strike travelled from child to parent. An entity event
can follow *any* relationship, if you name the component that points onwards:

```rust
#[derive(EntityEvent)]
#[entity_event(propagate = &'static ChildOf, auto_propagate)]
```

Our armour is not a child of the hero, it is `WornBy` the hero. The observers here are
global: each one runs at every stop of the journey, so each first has to look whether
this stop is any of its business.

Then there is the loot. A pack is despawned together with its owner. Very tidy, but
the hero would like to *have* the amulet that the goblin chief carries around.

> **Your task.** TODOs 1 to 5. The observers are already registered.

Open [`exercises/36_puzzle_dungeon/dungeon2.rs`](../../../exercises/36_puzzle_dungeon/dungeon2.rs), and check it with:

```console
$ bevy-rustling run dungeon2
```

<details>
<summary>Hint</summary>

1. `#[entity_event(propagate = &'static .., auto_propagate)]`.
2. `attack_power` from stage 1 does the maths. `wearers.get(victim)` tells you
   what the victim wears, and `commands.trigger(Hit { .. })` does the rest.
3. The event has to be changed, so the parameter becomes `mut hit: On<Hit>`.
   Every hit passes by here: if `hit.entity` has no `Armour`, just return.
   `hit.propagate(false)` ends the journey.
4. Same pattern with `bodies.get_mut`.
5. Query the `Pos` and the `Option<&Backpack>` of `died.entity`. Commands are
   carried out in order: take the items out of the pack first, despawn last.

</details>

Further reading: [`examples/ecs/observer_propagation.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observer_propagation.rs).

## dungeon3: One Turn at a Time

In a turn-based dungeon nothing moves until the hero does. That is a different clock
from the frames of `Update`: while the player thinks, a thousand frames go by without
a turn, and when a replay runs at full speed, one frame holds many turns.

So a turn gets a schedule of its own, and an exclusive system in `Update` decides
when to run it, and how often:

```text
Update:  run_turns --> Turn --> Turn --> Turn      (one per order, up to a limit)
                        |
                        Phase::Hero -> Phase::Monsters -> Phase::End
```

The order inside a turn is a rule of the game. Attacks are commands, and they are
carried out between the phases: a goblin that dies in `Phase::Hero` no longer bites in
`Phase::Monsters`. If the order were left to luck, so would be the hero's life.

You can have Bevy watch over that. With `ambiguity_detection: LogLevel::Error` in its
`ScheduleBuildSettings`, a schedule refuses to run as soon as two of its systems touch
the same data without a fixed order. The next person who adds a system to `Turn` and
forgets the phase will hear about it at once.

> **Your task.** TODOs 1 to 3. `hero_acts` and `monsters_act` are given.

Open [`exercises/36_puzzle_dungeon/dungeon3.rs`](../../../exercises/36_puzzle_dungeon/dungeon3.rs), and check it with:

```console
$ bevy-rustling run dungeon3
```

<details>
<summary>Hint</summary>

1. A `for` loop with two reasons to `return` early. Each access to a resource
   (`world.resource_mut::<Orders>()`) has to be over before `run_schedule`.
   Check the outcome in every round: the game may end in the middle of a frame.
2. `Option<Single<..>>` is `None` when there is no hero; a bare `Single` would
   skip the whole system then. The amulet knows its holder: `Query<&HeldBy,
   With<Amulet>>`.
3. `configure_sets(Turn, (..).chain())`, then `add_systems(Turn, .. .in_set(..))`.
   The settings go in with `edit_schedule` and `set_build_settings`. If Bevy now
   reports an ambiguity between `hero_acts` and `pick_up`: well, that's its job.

</details>

Further reading: [`examples/ecs/custom_schedule.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_schedule.rs), [`examples/ecs/nondeterministic_system_order.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs).

## dungeon4: The Floor Plan

The monsters have been standing around long enough. But to walk, they need answers.
Is there a wall? Who is standing there? Where is the hero? Each answer costs a query,
those queries conflict with each other, and hero and monsters need the same ones.

This is what a parameter of your own is for. `Dungeon` bundles the queries and
answers the questions, and any system can simply ask for a `dungeon: Dungeon`. Look
at `hero_acts`, which uses it already: it hardly mentions the ECS any more.

The query inside returns a type of your own as well, `Body`, so that the methods can
say `body.is_hero` instead of counting tuple fields. A `QueryData` that wants to write
has to say so with an extra attribute, `#[query_data(mutable)]`.

One rule needs care. Monsters act one after the other, and the first one may block the
way for the next. So the order matters, but the order of a query is no order at all:
it depends on how the entities are stored. Ours is *reading order*: from top to
bottom, and from left to right in each row. `Pos` sorts that way.

Bats are unpredictable, but the game is not: `Dice` always rolls the same numbers in
the same order, as long as everybody rolls in turn.

> **Your task.** TODOs 1 to 4.

Open [`exercises/36_puzzle_dungeon/dungeon4.rs`](../../../exercises/36_puzzle_dungeon/dungeon4.rs), and check it with:

```console
$ bevy-rustling run dungeon4
```

<details>
<summary>Hint</summary>

1. `&'static mut Pos`, `Has<Hero>`, and the `mutable` attribute from the header.
2. `Query<'w, 's, Body, With<Actor>>`. It writes `Pos` and `walls` reads `Pos`,
   so Bevy wants proof that no wall is an actor: `Without<Actor>` on the walls.
3. `iter()` with `find` or `filter` gets you through most of them. Collect the
   monsters into a `Vec` and `sort_by_key` on the position. `step` can be built
   from the other methods, plus one `get_mut`.
4. Work out the list of tiles that a monster would like to go to (one for a bat,
   `here.steps_towards(..)` for the others), then try them in a loop. `match` on
   the `Step`, and `break` after a step or an attack.

</details>

Further reading: [`examples/ecs/system_param.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_param.rs), [`examples/ecs/custom_query_param.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_query_param.rs).

## dungeon5: The Way Out

It is late, the hero is in the middle of a fight, and you have to catch a train. The
dungeon needs a save game. And then somebody has to win it.

A `DynamicWorld` is a snapshot of chosen entities and resources, taken by reflection.
It can be written into another world, where every entity gets a *new* id:

```rust
let registry = world.resource::<AppTypeRegistry>().read();
let snapshot = DynamicWorldBuilder::from_world(world, &registry)
    .extract_entities(ids)      // an iterator of `Entity`
    .extract_resources()
    .build();
snapshot.write_to_world(&mut other_world, &mut EntityHashMap::default())?;
```

Four things to know before you trust it with your hero:

* A type without `Reflect` and `#[reflect(Component)]` (or `#[reflect(Resource)]`) is
  left out *silently*.
* Relationship hooks do not run while a snapshot is written. Both halves of a
  relationship have to be in it: `HeldBy` alone would give you an empty backpack. The
  entity ids inside them are translated to the new ones for you.
* Systems and observers are not data. They come from `dungeon_plugin`, as always.
* New ids mean a new query order. Our monsters act in reading order, not in query
  order, and so a restored game really continues in exactly the same way.

The snapshot must hold everything the future depends on, and that includes the dice.
`Orders` stays out: it belongs to the player, not to the dungeon.

> **Your task.** TODOs 1 to 3. The last test then plays a whole run to victory, twice:
> once in one go, and once saved halfway and finished in a brand new app.

Open [`exercises/36_puzzle_dungeon/dungeon5.rs`](../../../exercises/36_puzzle_dungeon/dungeon5.rs), and check it with:

```console
$ bevy-rustling run dungeon5
```

<details>
<summary>Hint</summary>

1. Look at the other types: `Reflect` in the derive, and `#[reflect(Component)]`
   or `#[reflect(Resource)]` below it. If a pack is empty after restoring, one of
   the two halves of the relationship is still missing.
2. Create the query first (`world.query_filtered::<Entity, With<Piece>>()`),
   because that needs `&mut World`, and only then borrow the registry. The builder
   takes `pieces.iter(world)`. To be strict about resources, call
   `deny_all_resources()` and `allow_resource::<T>()` before extracting.
3. `world.despawn_all::<With<Piece>>()`, then `snapshot.write_to_world(..)` with
   an empty `EntityHashMap`, and `unwrap` the result.

</details>

Further reading: [`examples/scene/world_serialization.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/world_serialization.rs).

---

Next: [Beyond the terminal](../0-course/04-beyond-the-terminal.md)
