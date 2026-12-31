<!-- Written by tools/gen_guide.py from exercises/26_reflection. Change the exercises, not this file. -->

# Reflection

Inspect and change values whose types you do not know, by the names of their fields.

A country house, a stormy night, and a detective with a very unusual magnifying
glass: it can look at any value and tell you the names, types and contents of its
fields, even if it has never seen that sort of thing before. That is reflection.
You will read and change fields by name, follow paths deep into nested data, attach
components knowing only what they are called, patch them with half a description,
turn them into text and back, and finally build a small entity inspector.
All of it runs without a window; game editors and scene files are made of this.

![A Suspect seen only as dyn Reflect is opened into a table of field names, types and values. Below, the path rooms(1).items(0).1 is followed step by step from a case file to a number.](../../images/guide/26_reflection.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## reflection1: The Magnifying Glass

The detective kneels in the flowerbed and holds a glass over a footprint. It is
a curious glass: it works on any piece of evidence, and all it needs is the
*name* of the thing you want to see. "Length," she mutters, and there it is.

Rust normally forgets the names of fields when it compiles your program.
`#[derive(Reflect)]` keeps them, so that code can look at a value whose type it
does not know. Editors, save games and scene files are all built on this.

Every struct with named fields that derives `Reflect` implements the trait
`Struct`. Through a `&dyn Struct` you ask for a field by name *and* type:

```rust
let glass: &dyn Struct = &teacup;
glass.get_field::<u32>("cracks")   // Some(&3)
glass.get_field::<u32>("handle")   // None: no such field
glass.get_field::<f32>("cracks")   // None: the field is not an f32
```

`measure` below already does this. But a glass that only looks is half a tool:
the constable's numbers are often wrong, and somebody has to correct them.

> **Your task.** Finish `correct`, which changes a field through the glass.

Open [`exercises/26_reflection/reflection1.rs`](../../../exercises/26_reflection/reflection1.rs), and check it with:

```console
$ bevy-rustling run reflection1
```

<details>
<summary>Hint</summary>

`measure` uses `get_field`. There is a sibling of that method which gives you a
`&mut` to the field instead. It also returns an `Option`: `None` is your `false`.

</details>

Further reading: [`examples/reflection/reflection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/reflection.rs).

## reflection2: Follow the Thread

The case file is a mess: rooms inside the file, items inside the rooms, labels
inside the items. The detective pins one end of a red thread to the cover and
follows it inwards. "Second room. First item. Its weight."

Such a thread is a *reflection path*: a string that leads from a reflected value
to something deep inside it. It looks like the Rust you would write:

```rust
.owner          a field of a struct
.0              a field of a tuple struct, by position
[2]             an element of a list or an array
house.path::<String>("floors[2].owner.name")   // Result<&String, _>
house.path_mut::<String>("floors[2].owner.name")  // Result<&mut String, _>
```

For an enum, you write the field straight after the enum: the thread only holds
if the value is a variant that has this field. A wrong path, or the wrong type at
the end of it, is an `Err` and never a panic. The methods come from the trait
`GetPath`, which every reflected type has.

> **Your task.** Write down three threads, and finish `amend`, which follows one.

Open [`exercises/26_reflection/reflection2.rs`](../../../exercises/26_reflection/reflection2.rs), and check it with:

```console
$ bevy-rustling run reflection2
```

<details>
<summary>Hint</summary>

Lists count from 0, so the second room is number 1. An `Item` is a tuple struct: its
weight is the second field, at position 1. The variant name `Debt` does not appear in
the path. In `amend`, use `path_mut::<String>`, and turn the error into text with
`map_err(|error| error.to_string())`.

</details>

Further reading: [`GetPath` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/reflect/trait.GetPath.html).

## reflection3: The Card Index

In the cellar of the Yard stands an oak cabinet with one card for every *type*
of evidence. Give the clerk a name, and he pulls out the card. Some cards also
carry stamps, which say what you can do with that sort of thing.

The cabinet is the `TypeRegistry`, which an app keeps in the resource
`AppTypeRegistry`. A card is a `TypeRegistration`; a stamp is called *type data*.

* Types that derive `Reflect` are filed by themselves when you call `App::new()`.
* Except generic ones: `Crate<Tea>` and `Crate<Gin>` are different types, and
  nobody can guess which ones you need. Register each: `app.register_type::<..>()`.
* A stamp is only there if you ask for it. `#[reflect(Component)]` puts the stamp
  `ReflectComponent` on the card: "this can be attached to an entity". Deriving
  both `Component` and `Reflect` is *not* enough, as the two do not know each other.

```rust
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Teapot;

let card = registry.get_with_short_type_path("Teapot")?;   // Option
card.data::<ReflectComponent>()                            // Option: the stamp
```

> **Your task.** Get all the cards in order, and teach the clerk to check the stamp.

Open [`exercises/26_reflection/reflection3.rs`](../../../exercises/26_reflection/reflection3.rs), and check it with:

```console
$ bevy-rustling run reflection3
```

<details>
<summary>Hint</summary>

There are three gaps. `Fingerprint` needs the attribute that `Sample` already has.
`look_up` needs to ask the registration for `data::<ReflectComponent>()`, for example
in a match guard. And `card_index` needs one `register_type` call per sample type.

</details>

Further reading: [`examples/reflection/generic_reflection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/generic_reflection.rs).

## reflection4: The Evidence Planter

A crooked inspector whispers a single word to his man in the storeroom: "Glove."
A moment later there is a glove on the suspect. The storeroom man never asks what
a glove *is*. He looks it up, takes a fresh one off the shelf, and plants it.

A level editor has the same job: you pick a component from a menu, and it has to
attach something it knows only by name. No generics can help, as there is no `T`.
Instead, the type data on the registration does the work:

```rust
// from #[reflect(Default)]: makes a new value
let made: Box<dyn Reflect> = registration.data::<ReflectDefault>()?.default();

// from #[reflect(Component)]: attaches a value to an entity
let stamp = registration.data::<ReflectComponent>()?;
stamp.insert(&mut world.entity_mut(entity), made.as_partial_reflect(), &registry);
```

`PartialReflect` is the part of `Reflect` that even incomplete values have. We will
meet one of those in the next puzzle.

> **Your task.** Finish `plant`, for every component that anyone will ever name.

Open [`exercises/26_reflection/reflection4.rs`](../../../exercises/26_reflection/reflection4.rs), and check it with:

```console
$ bevy-rustling run reflection4
```

<details>
<summary>Hint</summary>

Start with `registry.get_with_short_type_path(..)`, as in the last puzzle. Fetch both
`ReflectDefault` and `ReflectComponent` with `data` before you touch the world, and
return `false` if either is missing (`let .. else` is handy). The rest is in the header.

</details>

Further reading: [`ReflectComponent` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/reflect/struct.ReflectComponent.html).

## reflection5: The Partial Witness

"He was tall, sir. With a hat. That is all I saw." A cabman never sees everything,
and that is fine: you add what he knows to the description you have. But the new
sergeant takes a clean sheet for every witness, and what we knew before is gone.

A statement like that is no `Suspect`: most of the fields are missing. It is a
*dynamic* value, built at runtime, field by field:

```rust
let mut patch = DynamicStruct::default();
patch.insert("cracks", 4u32);         // field names and types, as you like
teacup.try_apply(&patch)              // Err if a type does not fit
```

`try_apply` changes only the fields that the patch mentions. (`apply` does the
same, but panics if a type does not fit.) `ReflectComponent::insert`, on the other
hand, builds a whole new component: fields the patch lacks get default values.
To reach the existing component, use `ReflectComponent::reflect_mut`:

```rust
stamp.reflect_mut(world.entity_mut(entity))   // Option<Mut<dyn Reflect>>
```

Types are strict here: a plain `4` is an `i32`, and does not fit a `u32` field.

> **Your task.** Write down what the cabman saw, and keep what others saw before him.

Open [`exercises/26_reflection/reflection5.rs`](../../../exercises/26_reflection/reflection5.rs), and check it with:

```console
$ bevy-rustling run reflection5
```

<details>
<summary>Hint</summary>

In the statement, give the number a suffix so that it is a `u32`, and add a `bool`
field. In `record`, replace `insert` by `reflect_mut`: `None` means the entity has no
such component. On the value inside, call `try_apply` and check if the result is ok.

</details>

Further reading: [`examples/reflection/dynamic_types.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/dynamic_types.rs).

## reflection6: The Sealed Envelope

Evidence goes to the archive in envelopes, as plain text, and may be opened years
later by somebody who never saw the case. So the text has to say *what* it
describes. The new clerk wrote "(weapon: "rope", ..)", and now nobody knows whether
that is a crime, a shopping list or a ship's inventory.

Bevy writes such text in RON, "Rusty Object Notation". For a reflected value there
are two serializers, which need nothing but `Reflect` and the type registry:

```rust
TypedReflectSerializer::new(&cup, &registry)   // (cracks: 3)
ReflectSerializer::new(&cup, &registry)        // {"my_game::Teacup": (cracks: 3)}
```

With the second one, the reader can find the type in the registry. What comes back
is a *dynamic* value: it has the right fields, but it is not a `Teacup`, so
downcasting it fails. The trait `FromReflect` builds the real thing:

```rust
Teacup::from_reflect(&*dynamic)   // Option<Teacup>
```

> **Your task.** Seal envelopes that can be opened again, and open them.

Open [`exercises/26_reflection/reflection6.rs`](../../../exercises/26_reflection/reflection6.rs), and check it with:

```console
$ bevy-rustling run reflection6
```

<details>
<summary>Hint</summary>

Both fixes are one line. Compare the two serializers in the header: which of them
writes the name of the type? And in `open`, do not take the value out of the box, but
build a new `T` from it with `FromReflect`; `&*contents` turns the box into a reference.

</details>

Further reading: [`examples/reflection/serialization.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/serialization.rs).

## reflection7: The Great Inspection

The last night of the case. Every suspect stands in the drawing room, and the
detective walks along the row with her glass. She wants *everything* about each
of them, on one list. She does not know beforehand what she will find.

You are going to build a small entity inspector, like those in game editors.

* Which components? `registry.iter()` gives you every registration. Those with a
  `ReflectComponent` can be asked about an entity:
  `stamp.reflect(world.entity(e))` is `None` if the entity lacks that component.
* What is it called? `registration.type_info().type_path_table().short_path()`
* What is inside? `reflect_ref()` tells you which kind of value you have:

```rust
match value.reflect_ref() {
    ReflectRef::Struct(s) => {}       // s.field_len(), s.name_at(i), s.field_at(i)
    ReflectRef::TupleStruct(t) => {}  // t.field_len(), t.field(i)
    _ => {}                           // numbers, text, lists, enums, ...
}
```

The rules of the list (`tests` has examples):
1. There are lines for every component on the entity that has a `ReflectComponent`.
   Other components are skipped.
2. A struct or a tuple struct is opened, and so are the ones inside it, however
   deep. The line starts with the short name of the component, then the path:
   `Coat.pocket.coins`, or `Height.0` for a tuple struct.
3. Anything else is not opened. Its line is the path, ` = `, and the value
   formatted with `{:?}`: `Coat.pocket.coins = 3`.
4. A component without any fields gets a line with only its name: `Butler`.
5. The lines are sorted alphabetically (the registry has no useful order).

> **Your task.** Write `inspect`. A recursive helper function is a good idea.

Open [`exercises/26_reflection/reflection7.rs`](../../../exercises/26_reflection/reflection7.rs), and check it with:

```console
$ bevy-rustling run reflection7
```

<details>
<summary>Hint</summary>

Write `fn describe(path: String, value: &dyn PartialReflect, lines: &mut Vec<String>)`.
It matches on `value.reflect_ref()`: for the two struct kinds it calls itself for each
field with a longer path (or pushes only the path if there are no fields), for all
others it pushes a line with the value. `inspect` calls it once per component, with the
short name as path. `component.as_partial_reflect()` turns a `&dyn Reflect` into what
`describe` needs. Sort at the end.

</details>

Further reading: [`examples/reflection/reflection_types.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/reflection_types.rs).

---

Next: [Scenes: BSN and World Serialization](27-scenes.md)
