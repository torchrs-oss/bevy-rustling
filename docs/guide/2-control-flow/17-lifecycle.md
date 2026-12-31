<!-- Written by tools/gen_guide.py from exercises/17_lifecycle. Change the exercises, not this file. -->

# Required Components, Hooks, Immutability

Build rules into components: what they require, what runs when they come and go, and what cannot change.

The Grand Library has thousands of books and very forgetful clerks. Instead of
reminding the clerks, you will build the house rules into the components:
components that bring their own paperwork, hooks that run whenever a component
comes or goes, values that nobody can change in secret, and books that hide from
queries. The centrepiece is a card catalogue that is never out of date.

![Replacing ShelfMark X with Y on a book runs on_discard, which pulls card X from the catalogue while the old value is still readable, then on_insert, which files card Y. Below, which hooks run for an insert, a replacement and a removal.](../../images/guide/17_lifecycle.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## lifecycle1: No Book Without a Loan Slip

Welcome to the Grand Library, where the rules are older than the roof. The
first rule: every book has a loan slip. But the clerks spawn books in a
hundred different places, and somebody always forgets the slip.

So do not ask the clerks: let the component ask. A component can *require*
others. Whenever it is inserted, any required component the entity does not
have yet is added along with it:

```rust
#[derive(Component)]
#[require(Ink, Pages(100))]   // Ink::default() and Pages(100)
struct Scroll;
```

A bare name uses the type's `Default`; otherwise you write the value you want.

Requirements are recursive: requiring `Scroll` also brings `Ink` and `Pages`.
When several sources disagree about a value, the most specific one wins:
a value given at spawn, then the component's own `#[require]`, then
requirements inherited from further down.

> **Your task.** Edit only the `#[require]` attributes, so that ordinary books may
> be borrowed for 21 days, and rare books are books that may not leave at all.

Open [`exercises/17_lifecycle/lifecycle1.rs`](../../../exercises/17_lifecycle/lifecycle1.rs), and check it with:

```console
$ bevy-rustling run lifecycle1
```

<details>
<summary>Hint</summary>

`#[require(..)]` takes a comma-separated list, and each entry may carry a value,
written just as you would construct it. If `RareBook` requires `Book`, it inherits
the 21 days: what does a requirement placed directly on `RareBook` do to that?

</details>

Further reading: [`Component` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html#required-components).

## lifecycle2: The Counter at the Loan Desk

A brass counter on the loan desk shows how many books are out. It has to be
right whoever lends the book, and also when a book meets its end in a bathtub.

A component *hook* is a function that belongs to a component type and runs at a
moment in that component's life, at once, whoever caused it:

```rust
#[derive(Component)]
#[component(on_add = light_up, on_remove = go_dark)]
struct Lamp;

fn light_up(mut world: DeferredWorld, context: HookContext) { /* .. */ }
```

* `on_add`: the entity did not have the component, and now it does.
* `on_insert`: a value was put in place, *even if it replaced an old one*.
* `on_remove`: the component is about to leave: removed, or entity despawned.

`context.entity` says which entity it is about. `DeferredWorld` is a `&mut World`
that can read and change data, but not spawn, insert or remove directly (for
that it has `commands()`).
You have met observers for these moments. A type has at most one hook of each
kind: it is part of what the component *is*, not something others subscribe to.

> **Your task.** The counter goes up when a loan is renewed, and never comes down.
> Attach the right hooks to `Borrowed`, and write the missing one.

Open [`exercises/17_lifecycle/lifecycle2.rs`](../../../exercises/17_lifecycle/lifecycle2.rs), and check it with:

```console
$ bevy-rustling run lifecycle2
```

<details>
<summary>Hint</summary>

Renewing inserts over an existing value. Which hook runs only when the component
was *not* there before? The attribute takes several hooks, separated by commas.
`take_back` is the mirror image of `lend_out`.

</details>

Further reading: [`examples/ecs/component_hooks.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/component_hooks.rs).

## lifecycle3: The Groaning Shelf

The oak shelf in the reading room holds a limited weight, so a dial shows its
load. Counting loans was easy: a loan exists or it does not. But a weight has a
*value*, and when a book is rebound the new value replaces the old one.

Hooks come in two matching pairs:

| pair                       | follows                                          |
|----------------------------|--------------------------------------------------|
| `on_add` / `on_remove`     | is the component there at all?                   |
| `on_insert` / `on_discard` | which *value* is there? (also runs on overwrite) |

`on_discard` runs just *before* a value is dropped, whether it is being replaced,
removed or despawned. The old value can still be read inside the hook, so this
is the last chance to undo whatever `on_insert` did with it:

```text
insert Weight(3)              on_add, on_insert (sees 3)
insert Weight(5) over it      on_discard (sees 3), on_insert (sees 5)
remove it                     on_discard (sees 5), on_remove (sees 5)
```

> **Your task.** The dial only ever goes up. Write `unload` and attach it to the
> right moment.

Open [`exercises/17_lifecycle/lifecycle3.rs`](../../../exercises/17_lifecycle/lifecycle3.rs), and check it with:

```console
$ bevy-rustling run lifecycle3
```

<details>
<summary>Hint</summary>

The partner of `on_insert` is `on_discard`. The hook body looks almost like `load`:
inside it, `world.get::<Weight>(..)` still returns the old value. If only the
rebinding test fails, you attached it to `on_remove`, which skips overwrites.

</details>

Further reading: [`lifecycle` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/index.html).

## lifecycle4: Written in Ink

The dial was right for a week. Then the bookbinder came, put heavy leather
covers on the worn books, and the dial never moved. The shelf did.

The binder's system changes weights through `&mut Weight`. That writes straight
into memory: nothing is inserted and nothing discarded, so *no hook runs*.

You could ask everyone to please never do that. Or you can make it impossible:

```rust
#[derive(Component)]
#[component(immutable)]
struct Fingerprint(u64);
```

An immutable component can be read, inserted, replaced and removed, but
`Query<&mut Fingerprint>` does not even compile. The only way to change it is to
put a new value in place of the old one, and that runs `on_discard` and `on_insert`.

> **Your task.** Make `Weight` immutable. The compiler will then point at the
> culprit: rewrite `bind_in_leather` so that it *replaces* the weight. (The error,
> `type mismatch resolving <Weight as Component>::Mutability == Mutable`, means
> "you asked for `&mut` on an immutable component".)

Open [`exercises/17_lifecycle/lifecycle4.rs`](../../../exercises/17_lifecycle/lifecycle4.rs), and check it with:

```console
$ bevy-rustling run lifecycle4
```

<details>
<summary>Hint</summary>

Add `immutable` to the list inside `#[component(..)]`. The error about
`Mutability` then points at the query asking for `&mut Weight`. Ask for `&Weight`
instead, and let `commands.entity(book)` insert a freshly computed `Weight`.

</details>

Further reading: [`examples/ecs/immutable_components.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/immutable_components.rs).

## lifecycle5: The Catalogue That Cannot Lie

"Do you have QA76.7?" To answer, the librarian used to walk past every shelf.
Now there is a card catalogue: look up a shelf mark, get the book. But a
catalogue is a second copy of the truth, and second copies go stale.

In ECS terms: looking through a `Query` for one value costs a visit to every
entity, so you keep an *index*, a resource holding a `HashMap<value, Entity>`.
A system that refreshes the index leaves it wrong until that system runs. You now
have the pieces for an index that is right at *every* moment:

* the key is an **immutable** component: it only changes by being replaced;
* `on_insert` files a card, with the new value;
* `on_discard` pulls the card, while the old value can still be read.

One trap is left. When books A and B swap shelf marks, for a moment both have
the same mark:

```text
A: "X" -> "Y"    pull card X, file card Y -> A   (B's card is overwritten)
B: "Y" -> "X"    pull card Y ...                 but that is A's card now!
```

So a book may only pull a card that still points at *itself*.

> **Your task.** Write both hooks, and attach them to `ShelfMark`.

Open [`exercises/17_lifecycle/lifecycle5.rs`](../../../exercises/17_lifecycle/lifecycle5.rs), and check it with:

```console
$ bevy-rustling run lifecycle5
```

<details>
<summary>Hint</summary>

Both hooks start alike: `world.get::<ShelfMark>(context.entity)` and clone the
string, so that the borrow of `world` ends before you call
`world.resource_mut::<Catalogue>()`. In `pull_card`, compare `catalogue.find(..)`
with this entity before removing anything. Attach them as `on_insert` and
`on_discard`.

</details>

Further reading: [`examples/ecs/immutable_components.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/immutable_components.rs).

## lifecycle6: The Restoration Room

Damaged books go down to the restoration room. Readers must not find them on the
open shelves, but they still exist: despawning them would lose their data, and
the insurance company wants *every* book counted.

Insert the built-in `Disabled` component, and an entity becomes invisible to
every query that does not mention `Disabled`. All its data stays put, and
removing `Disabled` brings it back:

```text
Query<&Book>                     only the enabled books
Query<&Book, With<Disabled>>     only the disabled books
Query<&Book, Allow<Disabled>>    all books, disabled or not
```

The classic trap: a system meant to *wake* a disabled entity cannot see it either,
unless its query says so. (Going straight to an entity by its ID, as in
`commands.entity(id)`, always works: only queries are filtered.)

> **Your task.** Send damaged books to restoration, get the restorer to see her own
> patients, and give the insurance company an honest number.

Open [`exercises/17_lifecycle/lifecycle6.rs`](../../../exercises/17_lifecycle/lifecycle6.rs), and check it with:

```console
$ bevy-rustling run lifecycle6
```

<details>
<summary>Hint</summary>

`Disabled` is an ordinary component: insert it to hide, remove it to show.
The restorer wants only hidden books (`With`), the insurance wants both kinds
(`Allow`). `remove` accepts a tuple if two components have to go.

</details>

Further reading: [`examples/ecs/entity_disabling.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/entity_disabling.rs).

## lifecycle7: Opening Day

The Grand Library reopens, and this time the rules live in the components.
Readers ask by subject, so one subject now leads to *many* books. The index is a
map from subject to a *set* of entities.

One new tool. Every component type has a storage:

```rust
#[derive(Component)]
#[component(storage = "SparseSet")]
struct Blinking;
```

The default, `"Table"`, is fastest to iterate. `"SparseSet"` is faster to insert
and remove, which suits a marker that comes and goes all day. It is purely a
performance choice: queries, hooks and everything else behave the same.

Your mission, the house rules:
1. Spawning just `Book` brings `TimesBorrowed(0)` and `Subject("unsorted")`.
2. `Subject` cannot be mutated, and `SubjectIndex` always agrees with it. A
   subject that has no books left has no entry in the index.
3. `OnLoan` is stored in a sparse set. Each new loan adds 1 to the `TimesBorrowed`
   of that book; inserting `OnLoan` on a book already on loan does not.
4. `retire_unread` disables every book that has never been borrowed.
5. `answer_reader` lists the books of the requested subject that are available:
   not on loan and not retired. It should start from the index.

Hooks run for required components too, so rule 1 will even index lazy clerks' books.
Retiring a book does *not* touch the index: `Subject` is still there.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/17_lifecycle/lifecycle7.rs`](../../../exercises/17_lifecycle/lifecycle7.rs), and check it with:

```console
$ bevy-rustling run lifecycle7
```

<details>
<summary>Hint</summary>

Take the rules one at a time; each has its own test.
Rule 2 is lifecycle5 with a set per subject: `entry(..).or_default()` helps when
filing, and remember to drop a set once it is empty. Rule 3: which hook ignores
overwrites? A `DeferredWorld` has `get_mut::<T>(entity)`. Rule 5: a query
`Without<OnLoan>` already skips disabled books, and `query.contains(entity)` tells
you whether a book from the index passes.

</details>

Further reading: [`Component` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html).

---

Next: [Puzzle: Sokoban](18-puzzle-sokoban.md)
