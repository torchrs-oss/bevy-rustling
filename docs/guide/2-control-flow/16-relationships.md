<!-- Written by tools/gen_guide.py from exercises/16_relationships. Change the exercises, not this file. -->

# Hierarchies and Relationships

Link entities into trees with `ChildOf`, walk those trees, and define relationships of your own.

Welcome to a feudal kingdom, where everybody belongs to somebody. Castles contain
rooms, knights serve lords, and entities point at other entities.

You will build trees with `ChildOf` and `Children`, walk up and down them, and then
define relationships of your own. This chapter is only about who is linked to whom.
Moving things around together comes later, with transforms. To see a hierarchy on
screen (needs a window), run Bevy's official example:
<https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/hierarchy.rs>

![A castle with two children. Each child holds ChildOf(castle), and the castle's Children list is filled in to match. Despawning a target takes its sources along only with linked_spawn.](../../images/guide/16_relationships.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## relationships1: A Castle Is More Than a Pile of Rooms

The royal architect has delivered Highkeep: a castle, a keep, a throne, some
stables and four guards. They were all dropped in the same field, and nothing
knows that it is *inside* anything else.

Entities can form a tree. A parent lists its children in a `Children`
component, and each child points back with `ChildOf(parent)`. You rarely write
either one by hand when spawning, because there are two helpers:

```rust
// 1. `children![...]` goes in the spawn tuple. Each item is one child: a
//    component or a tuple of them. A child can have `children![...]` too.
commands.spawn((Name::new("Chest"), children![Name::new("Coin"), Name::new("Ruby")]));

// 2. `with_children` takes a closure, so you can use loops and `if`s.
commands.spawn(Name::new("Quiver")).with_children(|quiver| {
    for _ in 0..12 {
        quiver.spawn(Name::new("Arrow"));
    }
});
```

> **Your task.** Put everything in its place.
>
> ```text
> Highkeep
> |-- Keep
> |   `-- Throne
> |-- Stables
> `-- Guard 1, Guard 2, Guard 3, Guard 4
> ```

Open [`exercises/16_relationships/relationships1.rs`](../../../exercises/16_relationships/relationships1.rs), and check it with:

```console
$ bevy-rustling run relationships1
```

<details>
<summary>Hint</summary>

Nest what belongs together: put `children![..]` in the castle's spawn tuple, and
another `children![..]` in the tuple of the keep. For the guards, chain
`.with_children(|castle| { .. })` onto the castle's `spawn` call and spawn them
through the closure's parameter instead of through `commands`.

</details>

Further reading: [`examples/ecs/hierarchy.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/hierarchy.rs).

## relationships2: A Knight Changes Households

Sir Osric is leaving Highkeep for Lowmoor. The scribe did the paperwork, and
now Lowmoor castle is standing inside Sir Osric. Meanwhile Sir Vane was merely
banished, yet nobody can find any trace that he ever existed.

The two halves of a hierarchy are not equals:

* `ChildOf(parent)` lives on the *child*. It is the source of truth.
* `Children` lives on the *parent*. Bevy keeps it in sync for you.

So you only ever edit the child's side, with ordinary component commands:

```rust
commands.entity(child).insert(ChildOf(parent)); // join, or move to a new parent
commands.entity(child).remove::<ChildOf>();     // leave, and have no parent
```

An entity has at most one `ChildOf`, so inserting a new one replaces the old
one, and *both* parents get their `Children` updated. When the last child
leaves, the parent's `Children` component is removed altogether.
(`commands.entity(parent).add_child(child)` does the same from the other end.)

> **Your task.** Fix both scribes.

Open [`exercises/16_relationships/relationships2.rs`](../../../exercises/16_relationships/relationships2.rs), and check it with:

```console
$ bevy-rustling run relationships2
```

<details>
<summary>Hint</summary>

`ChildOf` always goes on the child and names the parent. Which of the two entities
in `move_households` is the child? For the banished knight, think about which single
component ties him to the castle, and remove only that.

</details>

Further reading: [`ChildOf` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/hierarchy/struct.ChildOf.html).

## relationships3: The Fall of Highkeep

The siege is lost and Highkeep is about to burn. The royal family has a secret
tunnel for exactly this occasion. Sadly, nobody told them when to use it.

Despawning a parent despawns its children too, and *their* children, all the
way down. That is usually what you want: remove a tank and its turret and
barrel go with it, with no cleanup code.

When something should outlive its parent, cut the link first. Only entities
that are still in the tree at the moment of the despawn are taken along:

```text
Highkeep  <- despawned             Queen   <- detached first, so she lives...
|-- Guard      <- goes too         `-- Crown   <- ...and so does what she carries
|   `-- Sword  <- goes too
```

Commands are applied in the order you queue them.

> **Your task.** When a `Doomed` castle falls, every `Royal` who is a direct child
> of the castle escapes, with no parent. Everything else is lost.

Open [`exercises/16_relationships/relationships3.rs`](../../../exercises/16_relationships/relationships3.rs), and check it with:

```console
$ bevy-rustling run relationships3
```

<details>
<summary>Hint</summary>

Loop over `children` before the castle is despawned. For each child that is a
royal, use `commands.entity(..)` to remove the component that links it to its
parent, as in the previous puzzle.

</details>

Further reading: [`Children` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/hierarchy/struct.Children.html).

## relationships4: Petitions Go Up, Orders Go Down

The kingdom contains duchies, which contain counties, which contain villages.
A villager's petition should reach the very top, but it always gets stuck on
the first desk. And when the crown calls for soldiers, only the ones sitting
right next to the throne are counted.

`ChildOf` and `Children` each cover *one* step. To go the whole way, use the
traversal methods that `Query` has for relationships:

```rust
fn explore(parents: Query<&ChildOf>, children: Query<&Children>) {
    parents.iter_ancestors(entity);    // parent, grandparent, ... up to the root
    parents.root_ancestor(entity);     // just the root (or `entity` itself)
    children.iter_descendants(entity); // children, grandchildren, ... all of them
}
```

None of them include the starting entity, except that the root of a root is
itself. The query must fetch exactly the component being followed: `&ChildOf`
to climb, `&Children` to descend. (They trust you to have a tree. In a loop,
where A is a child of B and B of A, they would walk in circles forever.)

> **Your task.** Deliver the petitions to the top and count the whole army.

Open [`exercises/16_relationships/relationships4.rs`](../../../exercises/16_relationships/relationships4.rs), and check it with:

```console
$ bevy-rustling run relationships4
```

<details>
<summary>Hint</summary>

Climbing: `parents.iter_ancestors(sender)` is an iterator with one item per desk,
and `parents.root_ancestor(sender)` returns the last one directly. Descending:
`children.iter_descendants(lord)` visits everyone below, so filter for soldiers and
count.

</details>

Further reading: [`Query` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html).

## relationships5: The Oath of Fealty

Where a knight *lives* and whom he *serves* are different questions. Sir Osric
sleeps in Lowmoor but is sworn to the Duke. `ChildOf` is already busy with the
first question, so the oath needs a relationship of its own.

A relationship is a pair of components that name each other:

```rust
#[derive(Component)]
#[relationship(relationship_target = Passengers)]
struct Aboard(Entity);         // on the source: the truth, which you edit

#[derive(Component)]
#[relationship_target(relationship = Aboard)]
struct Passengers(Vec<Entity>); // on the target: Bevy maintains it
```

With those attributes in place, inserting `Aboard(ship)` on a sailor makes
`Passengers` appear on the ship at once. `ChildOf` and `Children` are defined in
just this way, and everything you know about them carries over: replace the
source to change target, remove it to leave. The `Vec` field must be private,
so that other modules cannot tamper with the list.

Below, `SwornTo` and `Vassals` are two ordinary components that have never
heard of each other.

> **Your task.** Turn them into a relationship. No systems needed!

Open [`exercises/16_relationships/relationships5.rs`](../../../exercises/16_relationships/relationships5.rs), and check it with:

```console
$ bevy-rustling run relationships5
```

<details>
<summary>Hint</summary>

Each struct needs one extra attribute below its derive. `SwornTo` plays the role of
`Aboard` in the header, and `Vassals` plays `Passengers`. The two attributes have
different names, and each one mentions the *other* component.

</details>

Further reading: [`examples/ecs/relationships.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs).

## relationships6: Not My Children!

The Baroness has raised a warband, and the herald proudly announced all of
them as her *children*. She is not amused: they are her sworn vassals.

`children![...]` always builds `ChildOf` links. For any other relationship,
`related!` does the same job. It takes the *target* component (the one that
holds the list) and then the entities to spawn:

```rust
commands.spawn((
    Name::new("Black Pearl"),
    related!(Passengers[
        Name::new("Jack"),
        (Name::new("Polly"), Parrot),
    ]),
));
```

Each listed entity is spawned with the matching source component, here
`Aboard(pearl)`. It nests, just like `children!`. In fact `children![..]` is
short for `related!(Children[..])`. When you already have an entity and want to
add to it, there is `commands.entity(e).with_related::<Aboard>(bundle)`, which
names the *source* component instead.

> **Your task.** Correct the herald. The Baroness has two knights sworn to her,
> and Dame Isolde in turn has a squire. The Baroness's falcon really does belong
> to her household, so it stays a child.

Open [`exercises/16_relationships/relationships6.rs`](../../../exercises/16_relationships/relationships6.rs), and check it with:

```console
$ bevy-rustling run relationships6
```

<details>
<summary>Hint</summary>

`related!(Vassals[ .. ])` goes where a `children![ .. ]` would go. The Baroness needs
both macros in the same spawn tuple: one for the falcon, one for her knights. Do not
forget the macro nested inside Dame Isolde's tuple.

</details>

Further reading: [`related` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/prelude/macro.related.html).

## relationships7: The King Is Dead

Long live the... wait, where did everybody go? When the old king died, all of
his vassals dropped dead on the spot. His decrees, on the other hand, are
still pinned to every door, signed by nobody.

What happens to the *sources* when their *target* is despawned? You decide,
per relationship:

* By default the sources survive. Bevy removes their relationship component,
  so nothing is left pointing at an entity that is gone.
* With `linked_spawn` the sources are despawned along with the target:

```rust
#[relationship_target(relationship = PartOf, linked_spawn)]
struct Parts(Vec<Entity>);
```

`Children` uses `linked_spawn`, and that is the whole secret behind the fall of
Highkeep. A good question to ask: does the source make sense *without* its
target? It only works in one direction. Despawning a source never harms the
target, which just has one entry less in its list.

> **Your task.** When a ruler dies, the vassals live on without a liege, and the
> ruler's decrees disappear.

Open [`exercises/16_relationships/relationships7.rs`](../../../exercises/16_relationships/relationships7.rs), and check it with:

```console
$ bevy-rustling run relationships7
```

<details>
<summary>Hint</summary>

`linked_spawn` means "despawn my sources together with me", and it goes on the target
component. Which list should take its members to the grave: `Vassals` or `Decrees`?

</details>

Further reading: [`RelationshipTarget` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/relationship/trait.RelationshipTarget.html).

## relationships8: The Royal Tax Office

Congratulations, you have been appointed Royal Tax Collector! The realm is
held together by oaths, and money flows along them, from the smallest knight
up to the crown. All you need is everything you learned in this chapter.

The realm to found (harvests in brackets):

```text
King [100]
|-- Duke [40]
|   `-- Baron [20]
|       `-- Knight [11]
`-- Duchess [30]
```

The rules of the tax office:

1. Every noble starts with their own harvest.
2. A noble with a liege first receives the tribute of all their vassals, and
   then passes on *half of the total* (`total / 2`, rounded down) to the liege.
3. A noble without a liege is a sovereign, and keeps everything.
4. What a noble has left at the end is their `Treasury`. It is computed anew
   each time: last year's treasury does not count.

So the Knight sends 5 of his 11 coins, the Baron sends 12 of his 20 + 5, ...
Rule 2 means that order matters: no noble may pay before all of their vassals
have paid. `iter_descendants` visits lieges *before* their vassals. If only you
could turn that around...

> **Your task.** Found the realm, record everyone's chain of lieges, and collect
> the taxes. It must work for any realm, not just this one.

Open [`exercises/16_relationships/relationships8.rs`](../../../exercises/16_relationships/relationships8.rs), and check it with:

```console
$ bevy-rustling run relationships8
```

<details>
<summary>Hint</summary>

Realm: nest `related!(Vassals[..])`, with tuples like `(noble(..), related!(..))`.
Chains: `lieges.iter_ancestors(noble)` already has the right order; look up each name.
Taxes: first reset every treasury to the harvest. Then, for each sovereign (a noble
`Without<SwornTo>`), collect `iter_descendants` of a `Query<&Vassals>` into a `Vec` and
go through it with `.iter().rev()`. Each noble you meet has already been paid by
their vassals, so move half of their treasury to their liege with two `get_mut` calls.

</details>

Further reading: [`examples/ecs/relationships.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs).

---

Next: [Required Components, Hooks, Immutability](17-lifecycle.md)
