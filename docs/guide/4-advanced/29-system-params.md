<!-- Written by tools/gen_guide.py from exercises/29_system_params. Change the exercises, not this file. -->

# Custom System Params and Query Data

Bundle system parameters and query data into types of your own, and write generic systems.

This is Pip, who fixes things for the whole village and wants a toolbelt like a
Swiss-army knife: many tools that fold into one handle.

You will fold parameters into your own `SystemParam`, give names to query tuples
and filters, write generic systems, and pipe systems together. You also decide
what happens when a parameter cannot be fetched. The last puzzle uses it all.
Everything here runs without a window.

![A query and two resources are folded into the struct Toolbelt, which two systems take as their parameter. Below, three systems are piped together and count as one.](../../images/guide/29_system_params.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## system_params1: Everything on One Belt

Meet Pip, who fixes things for the whole village. Every job needs the same
gear: a look at the wobbly furniture, the jar of screws, the tally of finished
jobs. Pip is tired of carrying these separately, and buys a toolbelt.

When several systems want the same group of parameters, put them in a struct
and derive `SystemParam`. The struct is then a parameter itself, and it can
have methods, so the rules for using the gear live in one place:

```rust
#[derive(SystemParam)]
struct Lunchbox<'w, 's> {
    apples: Query<'w, 's, &'static Apple>,
    thermos: ResMut<'w, Thermos>,
}

fn lunch_break(mut lunchbox: Lunchbox) { .. }
```

The lifetimes look scary but follow a fixed recipe. `'w` is data borrowed from
the *world*, `'s` is data borrowed from the system's own *state*. A `Query`
needs both, `Res` and `ResMut` need `'w`. References inside a query are written
`&'static T`; that is only notation, nothing really has to live forever.

> **Your task.** Turn `Toolbelt` into a system parameter and add the job tally.
>
> (A parameter that is not made of existing ones needs a hand-written
> `unsafe impl SystemParam`. That is rare, and this course leaves it out.)

Open [`exercises/29_system_params/system_params1.rs`](../../../exercises/29_system_params/system_params1.rs), and check it with:

```console
$ bevy-rustling run system_params1
```

<details>
<summary>Hint</summary>

"Does not describe a valid system configuration" often means that one parameter of the
system is not a `SystemParam`. Put `#[derive(SystemParam)]` on the struct. The new field looks just like the one
for `Screws`: a `ResMut` with the lifetime `'w`. A field is reached through `self`
inside `fix`.

</details>

Further reading: [`examples/ecs/system_param.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_param.rs).

## system_params2: A Place for Everything

Pip's knives need honing. A query like `Query<(&mut Edge, &Limit, Option<&Oil>)>`
works, but every system must repeat the tuple and remember what `.0` and `.2`
were. With `#[derive(QueryData)]` the pieces get names:

```rust
#[derive(QueryData)]
#[query_data(mutable)]              // needed as soon as a field is `&mut`
struct Snack {
    bites: &'static mut Bites,
    sauce: Option<&'static Sauce>,  // optional, as in any query
}

fn eat(mut snacks: Query<Snack>) {
    for mut snack in &mut snacks { snack.bites.0 -= 1; }
}
```

The loop variable is not a `Snack`. The derive generates a type for it, named
`SnackItem<'w, 's>`, where `bites` is a `Mut<Bites>`. You can write methods on
it. A `mutable` struct also gets a `SnackReadOnlyItem`: that is what you see when
you loop over `&snacks`, and there all fields are read-only.

> **Your task.** Complete `KnifeView` so that `hone` can do its job. The rules:
> * honing adds 1 to the edge, or 3 if the knife is oiled;
> * the edge never goes above the knife's `Limit`.

Open [`exercises/29_system_params/system_params2.rs`](../../../exercises/29_system_params/system_params2.rs), and check it with:

```console
$ bevy-rustling run system_params2
```

<details>
<summary>Hint</summary>

Three changes to the struct: `&'static mut` for the edge, the `mutable` option in a
`#[query_data(..)]` attribute, and an `Option<&'static ..>` field. In `hone`,
`self.edge.0` is an ordinary number: `.min(..)` keeps it below the limit.

</details>

Further reading: [`examples/ecs/custom_query_param.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_query_param.rs).

## system_params3: The To-Do Pouch

One pouch on the belt is for tools that need care. Three systems must agree on
what belongs in there. If each repeats the filter, sooner or later one of them
gets it wrong, so the rule deserves a name. That is `#[derive(QueryFilter)]`:

```rust
#[derive(QueryFilter)]
struct Edible {
    _food: With<Food>,
    _fresh: Without<Mould>,
}

fn cook(ingredients: Query<&Name, Edible>) { .. }
```

An entity has to pass *all* fields, exactly like a filter tuple. For "at least
one of these" a field can be an `Or<(..)>`. Nobody ever reads the fields, so it
is customary to start their names with an underscore.

> **Your task.** Write the rule once, in `NeedsCare`. A tool needs care if it is
> rusty or loose (or both), but not while it is lent to a neighbour.

Open [`exercises/29_system_params/system_params3.rs`](../../../exercises/29_system_params/system_params3.rs), and check it with:

```console
$ bevy-rustling run system_params3
```

<details>
<summary>Hint</summary>

Add two fields. One is a plain `Without<..>`. "Rusty or loose" is a single field
of type `Or<(.., ..)>`: two separate `With` fields would demand both problems.

</details>

Further reading: [`QueryFilter` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/query/trait.QueryFilter.html).

## system_params4: One Spring Fits All Blades

A pocketknife has one spring design that works for every blade. Pip takes stock
of each kind of tool, and so far has a system that counts knives. Copying it for
saws, and again for corkscrews, would be silly.

A system is a function, and functions can be generic:

```rust
fn bury<T: Component>(things: Query<Entity, With<T>>, mut commands: Commands) { .. }

app.add_systems(Update, (bury::<Bone>, bury::<Treasure>));
```

Bevy cannot guess `T`, so you name it when you register the system. Every choice
of `T` makes a separate system, with its own queries and its own `Local`s.

Resources can be generic too. `Stock<Knife>` and `Stock<Saw>` below are two
different types, so they are two different resources. (`PhantomData` is there
because Rust wants every type parameter to be used by some field.)

> **Your task.** Make `take_stock` generic, and let `track` set it up for any kind.

Open [`exercises/29_system_params/system_params4.rs`](../../../exercises/29_system_params/system_params4.rs), and check it with:

```console
$ bevy-rustling run system_params4
```

<details>
<summary>Hint</summary>

Add `<T: Component>` after the function name and replace `Knife` by `T` in the
parameters. Do the same inside `track`. When you pass a generic system to
`add_systems`, say which one you mean with the turbofish: `system::<T>`.

</details>

Further reading: [`examples/ecs/generic_system.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/generic_system.rs).

## system_params5: Pass Me the Planks

Pip's helpers form a line. The first reads the customer's note, the second saws
that many planks, the third stacks them. Each hands the result to the next.

Systems can return values, and `pipe` feeds one system's output to the next. The
receiver takes it as `In<T>`, which must be its *first* parameter:

```rust
fn pick(tree: Res<Tree>) -> u32 { tree.ripe }
fn bake(In(apples): In<u32>, mut pies: ResMut<Pies>) { pies.0 += apples / 4; }

app.add_systems(Update, pick.pipe(bake));
```

The types must match. If they don't, `system.map(|out| ..)` converts the output
with a plain closure, and the result can be piped on:
`count.map(|n| n * 2).pipe(bake)`. A piped line counts as *one* system, so
there is nothing to order: it always runs from left to right.

(A schedule takes systems that return `()` or Bevy's `Result<()>`. If the last
system in a line returns something else, end with `.map(drop)`.)

> **Your task.** Write `saw_planks`, then connect the line in `workshop`. A note
> that nobody can read counts as an order for 0 planks.

Open [`exercises/29_system_params/system_params5.rs`](../../../exercises/29_system_params/system_params5.rs), and check it with:

```console
$ bevy-rustling run system_params5
```

<details>
<summary>Hint</summary>

`saw_planks`: the smaller of the order and the wood is what you can saw. The line:
`read_note` returns a `Result`, but `saw_planks` wants a `u32`, so put a `.map(..)`
between them that replaces an error by 0 (see `Result::unwrap_or`). Then `.pipe(..)`
twice.

</details>

Further reading: [`examples/ecs/system_piping.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_piping.rs).

## system_params6: Lamp Out, Vise Empty

To repair something, Pip needs a lit lamp *and* one item clamped in the vise.
`Workbench` bundles the two. A derived parameter is only as good as its fields:
if one of them cannot be fetched, neither can the whole. What happens then
depends on the field:

* a missing `Res` is an *error*, and by default the app panics;
* a `Single` without its one match *skips* the system, silently.

You can overrule that by wrapping any parameter, including your own `P`:

| parameter                               | if `P` cannot be fetched      |
|-----------------------------------------|-------------------------------|
| `If<P>`                                 | always skips, never panics    |
| `Option<P>`                             | the system runs, with `None`  |
| `Result<P, SystemParamValidationError>` | the system runs, with the why |

`If` is a tuple struct, so you can unpack it on the spot: `If(x): If<P>`. The
error in the last row has a `message`. You can choose its text per field, with
`#[system_param(validation_message = "..")]` on that field.

(`Option<P>` with an early `return` also skips the work. That is fine, but `If<P>`
says so right in the signature.)

> **Your task.** Give every system below the wrapper that fits its description.

Open [`exercises/29_system_params/system_params6.rs`](../../../exercises/29_system_params/system_params6.rs), and check it with:

```console
$ bevy-rustling run system_params6
```

<details>
<summary>Hint</summary>

`repair` should be skipped: `If<Workbench>`. `write_diary` must run anyway but does
not care why: `Option<Workbench>`. `update_sign` wants the reason: take a `Result`
and `match` on it; the message becomes a `String` with `.to_string()`. For the lamp,
copy the attribute that the `item` field has.

</details>

Further reading: [`examples/ecs/fallible_params.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fallible_params.rs).

## system_params7: The Grindstone

Market day is coming and all blades must shine. Pip builds a grindstone from
everything on the toolbelt: a named view, a named filter, a bundled parameter,
a generic system and a pipe.

Two more kinds of parameter fit inside a derived one:

```rust
#[derive(SystemParam)]
struct Oven<'w, 's, T: Component> {
    trays: ParamSet<'w, 's, (
        Query<'w, 's, &'static Heat>,
        Query<'w, 's, &'static mut Heat, With<T>>,
    )>,
    batches: Local<'s, u32>,
}
```

The `ParamSet` is for queries that would conflict, used through `self.trays.p0()`
and `self.trays.p1()` as you know it. The `Local` still belongs to the *system*
that uses the parameter: `bake::<Bread>` and `bake::<Cake>` count separately.

The rules of the grindstone. In every round, `grind::<T>`:
1. looks up the sharpest `Edge` of *all* blades, whatever their kind, and even
   if they are lent: that is the goal;
2. adds 2 to the edge of each blade of kind `T` that is not `Lent`, or 5 if the
   blade is `Oiled`, but never goes above the goal;
3. returns a `Report` with the round (1, 2, 3.. for each kind) and the number of
   blades that got sharper.

> **Your task.** The five TODOs. Expect a panic about conflicting queries at first.

Open [`exercises/29_system_params/system_params7.rs`](../../../exercises/29_system_params/system_params7.rs), and check it with:

```console
$ bevy-rustling run system_params7
```

<details>
<summary>Hint</summary>

1. `Has<Oiled>` or `Option<&'static Oiled>`. 2: one more `Without` field.
3. move both queries, unchanged, into the tuple of one `ParamSet<'w, 's, (..)>`
field, and add a `Local<'s, u32>`. 4: read the goal through `p0()` into a plain
number first; then loop over `&mut self.<field>.p1()`. Count only blades that are
below the goal. The local is changed with `*self.<field> += 1`. 5: `pipe`.

</details>

Further reading: [`SystemParam` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.SystemParam.html).

---

Next: [One-shot Systems, Callbacks, Errors](30-one-shot.md)
