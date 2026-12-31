<!-- Written by tools/gen_guide.py from exercises/32_dynamic. Change the exercises, not this file. -->

# Dynamic Components and Queries

Handle components and queries that are only known while the program runs.

Welcome to the shapeshifter's lab, where nobody knows at compile time what will
have wings by teatime. So far the Rust compiler knew every component and every
query. Here you decide while the program runs: you will handle components by
number, X-ray unknown entities, build queries from a customer's wish list, and
grow components that have no Rust type at all. This is the machinery behind
editors, mods and scripting. The few lines of `unsafe` it needs are written for
you and locked in a small module; everything you write is safe Rust.

![A QueryBuilder is given component ids: scales required, fur excluded, wings or fins required. In a table of four specimens, newt and dragon match, bat and otter do not. Below, a component with no Rust type is registered.](../../images/guide/32_dynamic.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## dynamic1: The Lab Catalogue

Welcome to the shapeshifter's lab. Your subjects grow wings before breakfast and
drop them by noon, so the notes here never say "the Wings type". They say
"trait number 7". Your first job is the catalogue that maps labels to numbers.

Inside a `World`, every component type has a `ComponentId`: a small number that is
handed out when the type is *registered*. It is a plain value, so you can put it in
a map, pass it to a function, or pick it while the game runs. No generics needed:

```rust
let id: ComponentId = world.register_component::<Tail>(); // needs `&mut World`
world.entity(cat).contains_id(id);                        // same as contains::<Tail>()
```

* `world.register_component::<T>()` registers `T` if necessary, then returns its id.
  Calling it again returns the same id.
* `world.component_id::<T>()` only looks. It returns `None` if this world has not
  met `T` yet, for example because nobody has spawned one.

An id belongs to the world that handed it out. Never use it in another world.

Two bugs: on a quiet morning the catalogue comes out empty, and `has_trait` claims
that every specimen has every trait in the book.

> **Your task.** List all four traits, always, and answer `has_trait` by id.

Open [`exercises/32_dynamic/dynamic1.rs`](../../../exercises/32_dynamic/dynamic1.rs), and check it with:

```console
$ bevy-rustling run dynamic1
```

<details>
<summary>Hint</summary>

The header lists two ways to get an id. One only looks, the other registers the type
if needed, and always has an answer: no `Option`, so the `filter_map` can go. In
`has_trait`, get the id out of the map first, then ask `world.entity(specimen)`.

</details>

Further reading: [`ComponentId` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/component/struct.ComponentId.html).

## dynamic2: The X-Ray Machine

A crate arrives with no label. Something inside is purring, or possibly bubbling.
The old X-ray machine has a checklist of three traits and is blind to all others.

A query can only ask about components you name. To ask "what do you have?", look at
the entity's `Archetype`: the exact set of components it has right now. Entities
with the same set share one archetype, whatever the *values* of the components are.

```rust
for (id, info) in world.inspect_entity(crate_17)? {  // `Err` if it was despawned
    println!("{id:?} is {}", info.name());           // e.g. `my_game::zoo::Tail`
}
let archetype = world.entity(crate_17).archetype();
archetype.id();          // which set of components this is
archetype.components();  // the `ComponentId`s in the set
```

`info` is a `ComponentInfo`: name, memory layout, storage type and more. Its
`name()` is a `DebugName`, whose `shortname()` leaves out the module path.
Names are for people, though: two types in different modules can share a short
name. When code has to compare, compare ids.

(Do you want the *values* too? That is a job for reflection, from chapter 26.)

> **Your task.** Make `x_ray` see everything, and fix `same_shape`.

Open [`exercises/32_dynamic/dynamic2.rs`](../../../exercises/32_dynamic/dynamic2.rs), and check it with:

```console
$ bevy-rustling run dynamic2
```

<details>
<summary>Hint</summary>

`world.inspect_entity(specimen)` returns a `Result` with an iterator of `(id, info)`
pairs. Turn each `info.name().shortname()` into a `String` with `to_string()`. For
`same_shape`, remember that entities with the same set of components share one
archetype, and that an archetype has an id.

</details>

Further reading: [`World::inspect_entity` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.inspect_entity).

## dynamic3: Wanted: Scales, No Fur

Customers walk in with the strangest wishes. "Something with scales, please. No
fur, I am allergic. And it should fly *or* swim." You cannot write a
`Query<Entity, (With<Scales>, Without<Fur>)>` for a wish you hear at noon, because
that type is fixed when the lab is compiled.

A `QueryBuilder` puts a query together while the program runs:

```rust
let mut builder = QueryBuilder::<Entity, With<Pet>>::new(world);
builder.with_id(tail);              // like With<Tail>
builder.without_id(bark);           // like Without<Bark>
builder.or(|any| {                  // like Or<(With<Meow>, With<Purr>)>
    any.with_id(meow);
    any.with_id(purr);
});
let mut query = builder.build();    // a normal `QueryState`
for pet in query.iter(world) { .. }
```

The types in `<..>` are the part you do know in advance: what the loop gives you
and which filter always applies. Every call after that narrows the query further.
(`With<Specimen>` matters: resources live on entities too, and "has no fur" is true
for every one of them!)

> **Your task.** The clerk treats every rule as "must have". Teach him the others. He
> hands over the finished query, so the query itself has to know all the rules.

Open [`exercises/32_dynamic/dynamic3.rs`](../../../exercises/32_dynamic/dynamic3.rs), and check it with:

```console
$ bevy-rustling run dynamic3
```

<details>
<summary>Hint</summary>

Next to `with_id` there is `without_id`. For "any of", call `builder.or(..)` once per
rule and put the loop *inside* the closure: everything you add to the inner builder
becomes one alternative.

</details>

Further reading: [`QueryBuilder` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/prelude/struct.QueryBuilder.html).

## dynamic4: Traits Nobody Has Heard Of

Tonight's potions grow traits that exist in no source file: "Moonglow",
"Third Elbow". There is no Rust struct for them, and there never will be.

A component does not need a Rust type. `world.register_component_with_descriptor`
takes a `ComponentDescriptor` (a name, a memory layout, a storage type) and returns
a fresh `ComponentId`. This is how scripting languages and mods add components.

The price: Bevy can no longer check that your bytes match the layout, so writing a
value by id is `unsafe`. The usual answer is to lock the `unsafe` in a small module
with a safe front door. That is `mod vat` below: read it, but leave it alone. All
its traits hold one `u64`, and only `vat` can make a `TraitId`. Removing needs no
value, so it is safe: `world.entity_mut(e).remove_by_id(component_id)`.

(If a Rust type does exist, prefer reflection: `ReflectComponent::insert` is safe.)

The trap: a Rust type is registered once, but a descriptor has no type to recognise.
Registering "Moonglow" twice gives you two unrelated components of the same name!

> **Your task.** Keep one id per name in the `TraitBook`, and make "shed" work.

Open [`exercises/32_dynamic/dynamic4.rs`](../../../exercises/32_dynamic/dynamic4.rs), and check it with:

```console
$ bevy-rustling run dynamic4
```

<details>
<summary>Hint</summary>

`world.resource::<TraitBook>().0.get(name)` tells you whether a name is known. `TraitId`
is `Copy`, so copy it out of the map and return early. For "shed", do the same lookup
(not `discover`, which would register the name), then call `remove_by_id` on
`world.entity_mut(specimen)` with `id.component_id()`.

</details>

Further reading: [`examples/ecs/dynamic.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/dynamic.rs).

## dynamic5: The Mutation Ray

The grand finale. You type a formula, pull the lever, and the ray changes every
specimen that fits. `^Wings, Feathers, !Frozen, ?Moonglow` means: grow the wings of
everything that has feathers and is not frozen, more so if it glows.

In the last query you only wanted to know *which* entities match. Now you want
their data, but no Rust type can say what the query fetches. Ask for a
`FilteredEntityMut` (or `FilteredEntityRef` to only read): an entity that lets you
touch exactly the components that the builder was given access to.

```rust
let mut builder = QueryBuilder::<FilteredEntityMut>::new(world);
builder.with_id(a);                      // must have it, but NO access to the value
builder.ref_id(b);                       // must have it, may read it
builder.mut_id(c);                       // must have it, may read and write it
builder.optional(|b| { b.ref_id(d); });  // may read it, if it is there
```

The trap: without access, `get_by_id` returns `None`, just as if the entity did
not have the component. That promise is what lets Bevy run queries in parallel.

`mod vat` holds the `unsafe` code again. New in there: `peek` and `peek_mut`, which
read and write a trait of a `FilteredEntityMut`. Both return an `Option`.

> **Your task.** Write `aim`, which builds the query, and `fire_ray`, which uses it. The
> rules are in the comment of `fire_ray`.

Open [`exercises/32_dynamic/dynamic5.rs`](../../../exercises/32_dynamic/dynamic5.rs), and check it with:

```console
$ bevy-rustling run dynamic5
```

<details>
<summary>Hint</summary>

First collect a `Vec<(Term, TraitId)>`, returning `Err` for an unknown name; do it
before you create the builder, which borrows the world. Then one builder call per term:
`with_id`, `without_id`, `mut_id`, and for a catalyst `optional` with a `ref_id` inside.
In the loop, finish the sum of all catalysts before you change the first trait.

</details>

Further reading: [`FilteredEntityMut` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.FilteredEntityMut.html).

---

Next: [Storage, Archetypes, Parallelism](33-performance.md)
