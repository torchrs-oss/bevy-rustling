<!-- Written by tools/gen_guide.py from exercises/30_one_shot. Change the exercises, not this file. -->

# One-shot Systems, Callbacks, Errors

Run a system on demand, store one on an entity as a callback, and decide who handles its errors.

Welcome to the vending machine business. A vending machine does nothing for hours
and then has to do exactly the right thing, once, because somebody pressed a
button. That calls for one-shot systems: you register them, keep a ticket, and run
them on demand, with input, output, or as a callback stored on an entity. And since
cards get scratched and slots run empty, you will also learn how systems report
errors, how severe an error is, and who gets to hear about it.

![A button entity holds a SystemId in its OnPress component. Pressing it runs the system vend with the button as input. Ok fills the tray. Err becomes a BevyError whose severity decides what the handler does.](../../images/guide/30_one_shot.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## one_shot1: One Coin, One Can

The new vending machine works a little too well. The motor that drops a can
was put into `Update`, so it drops one every frame, paid for or not. The street
is full of cola and the owner is in tears.

A system does not have to live in a schedule. You can hand it to the world and
get back a `SystemId`, a small ticket you can copy and keep anywhere:

```rust
let id: SystemId = app.register_system(ring_bell);   // stored, not run
commands.run_system(id);                             // runs once, please
```

This is called a *one-shot system*. It has queries, resources and commands like
any other, but runs only when somebody asks. `world.run_system(id)` runs it on
the spot; `commands.run_system(id)` queues the run like any other command.

> **Your task.** Take the motor out of the schedule, register it, and run it once
> for every coin.

Open [`exercises/30_one_shot/one_shot1.rs`](../../../exercises/30_one_shot/one_shot1.rs), and check it with:

```console
$ bevy-rustling run one_shot1
```

<details>
<summary>Hint</summary>

`app.register_system(..)` takes the function and returns the `SystemId` for the
`Motor` resource. In `accept_coins`, ask for `Res<Motor>` and `Commands`, and queue
one `run_system` per coin. Do not forget to remove `drop_can` from `Update`.

</details>

Further reading: [`examples/ecs/one_shot_systems.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/one_shot_systems.rs).

## one_shot2: Receipt No. 1, Again

The tax office is not amused. Receipts must be numbered 1, 2, 3 and so on, but
this machine prints "No. 1" for everybody. It is also getting slower by the
day, as if something inside were piling up.

Every call to `register_system` stores a *new* copy of the system on a new
entity. Each copy has its own state: its own `Local`s, its own memory of what
has changed. Nothing cleans the copies up until you call `unregister_system`.
So register once and keep the id, as you did in the last puzzle.

Or let Bevy keep the id for you:

```rust
commands.run_system_cached(ring_bell);   // no id needed
```

The first call registers the function, and every later call, from anywhere, finds
that same copy again. The function itself is the key, so this works for plain
functions and for closures that capture nothing.

> **Your task.** Number all receipts in one sequence, for sales and refunds alike,
> and stop the pile from growing. Now and then the owner also prints a receipt by
> hand, with `world.run_system_cached(print_receipt)`. It belongs in the sequence too,
> so all of you must use the same copy.

Open [`exercises/30_one_shot/one_shot2.rs`](../../../exercises/30_one_shot/one_shot2.rs), and check it with:

```console
$ bevy-rustling run one_shot2
```

<details>
<summary>Hint</summary>

You do not need an id at all. `run_system_cached` on `Commands` takes the function
itself, and replaces both lines in each of the two systems.

</details>

Further reading: [`Commands::run_system_cached` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html#method.run_system_cached).

## one_shot3: Exact Change

A customer wants two chocolate bars from slot C. The machine charges for one
bottle from slot A, keeps the change, and hums innocently.

One-shot systems can work like functions: they take an input and give back an
output. The input is the first parameter, `In<T>`, as with piping. The output
is whatever the system returns.

```rust
fn weigh(In(item): In<Entity>, items: Query<&Weight>) -> u32 { .. }

let grams = world.run_system_cached_with(weigh, item).unwrap();
```

With an id, the call is `world.run_system_with(id, input)`, and the types show
up in the id: `SystemId<In<Entity>, u32>`. You get a `Result`, because the run
itself can fail, for example if the id is stale.

The answer comes back at once, and that takes `&mut World`. The `Commands`
versions run later, so they accept an input but have no output to give you.

> **Your task.** Let `quote` answer for any order, then finish `checkout`.

Open [`exercises/30_one_shot/one_shot3.rs`](../../../exercises/30_one_shot/one_shot3.rs), and check it with:

```console
$ bevy-rustling run one_shot3
```

<details>
<summary>Hint</summary>

`quote` needs a new first parameter, `In(order): In<Order>`, in place of the
`let order` line. A system with an input is run by the method that ends in `_with`.
Use that one for both systems. The change is `paid - price`, and what `give_change`
returns is already what `checkout` should return.

</details>

Further reading: [`World::run_system_with` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.run_system_with).

## one_shot4: Buttons with a Mind of Their Own

The machine has one big function that knows every button by name. The owner has
just glued on a new "Lucky Dip" button. Nothing happens when you press it, of
course: nobody told the big function.

A `SystemId` is plain data, so it can be stored in a component. Then every entity
carries its own behaviour, and the code that runs it needs to know nothing about
it. That is a *callback*:

```rust
#[derive(Component)]
struct OnPress(SystemId<In<Entity>>);   // our own component, not Bevy's
```

The input here is the button that was pressed. That way one registered system can
serve many buttons and look up on each what it needs, like `Sells` below.

> **Your task.** Give each button an `OnPress`, and turn `press_button` into three
> lines that work for any button, even those that have not been invented yet.

Open [`exercises/30_one_shot/one_shot4.rs`](../../../exercises/30_one_shot/one_shot4.rs), and check it with:

```console
$ bevy-rustling run one_shot4
```

<details>
<summary>Hint</summary>

`commands.register_system(sell)` returns the id at once, even though the
registration itself is deferred, so you can put it in an `OnPress` right away.
`OnPress` is `Copy`: use the same one for Cola and Water. `press_button` needs only
a `Query<&OnPress>` and `Commands`, and the method that runs an id with an input.

</details>

Further reading: [`examples/ecs/callbacks.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/callbacks.rs).

## one_shot5: Card Declined

The machine takes cards now. A swipe arrives as text, `"card:cents"`. If the
strip is scratched, or the card is unknown, the whole machine crashes and has to
be rebooted by a man with a van.

A system may return `Result` (from Bevy's prelude, short for
`Result<(), BevyError>`). Then `?` works in it, on any normal error type.
`.context("..")` adds a note about what you were trying to do. It also works on an
`Option`, turning `None` into an error:

```rust
fn read_dial(dials: Query<&Dial>) -> Result {
    let dial = dials.iter().next().context("no dial installed")?;
    let volts: u32 = dial.text.parse().context("cannot read the dial")?;
    Ok(())
}
```

Who gets the error? If you run the system yourself, it is in the `Result` of that
call, as `RegisteredSystemError::Failed`. If a schedule runs it, Bevy's error
handler gets it, and that one panics unless told otherwise (see the next puzzle).

> **Your task.** Replace every `unwrap` by an error that explains itself.

Open [`exercises/30_one_shot/one_shot5.rs`](../../../exercises/30_one_shot/one_shot5.rs), and check it with:

```console
$ bevy-rustling run one_shot5
```

<details>
<summary>Hint</summary>

Add `-> Result` to the signature and `Ok(())` at the end. Then each `.unwrap()`
becomes `.context("the message")?`. That works for the `Option`s and for the
`parse` results, and the latter keep the original error inside.

</details>

Further reading: [`examples/ecs/error_handling.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/error_handling.rs).

## one_shot6: The Service Log

Grand opening tomorrow, one machine for the whole railway station. If a slot is
sold out, someone should refill it *some time*. If the fridge is warm, someone
should come *today*. If the wiring is on fire, the machine must stop *now*. At
the moment it is the other way round: a warm fridge blows up the whole machine,
while a fire behind a button is politely ignored.

Every `BevyError` has a `Severity`: `Ignore`, `Trace`, `Debug`, `Info`, `Warning`,
`Error` or `Panic`, in ascending order. An error is `Panic` unless you say so:

```rust
let fuse = fuses.get(id).with_severity(Severity::Warning)?;
```

Errors that nobody handles, from systems, observers and commands alike, end up in
the app's *fallback error handler*. The normal one logs an error or panics,
depending on the severity. You can install your own, once per app, with
`app.set_error_handler(f)`, where `f` is a plain function (not a system):

```rust
fn f(error: BevyError, context: ErrorContext) { .. }   // context: who failed?
```

A callback that returns a `Result` can keep it as output: `SystemId<In<Entity>,
Result>`. Running it gives a result inside a result: could it run, and if so, did it
succeed? A custom command that returns `Result` can pass both on. The convenient
`commands.run_system(..)` cannot: it writes any error to the console as a warning,
and your handler never hears of it.

> **Your task.** Work through the four TODOs.

Open [`exercises/30_one_shot/one_shot6.rs`](../../../exercises/30_one_shot/one_shot6.rs), and check it with:

```console
$ bevy-rustling run one_shot6
```

<details>
<summary>Hint</summary>

1. `.with_severity(..)` goes between `.context(..)` and the `?`. An error that you
build yourself can start out right: see `BevyError::new` or `BevyError::error`.
2. give the closure `-> Result`. The outer result says whether the callback could
run, the inner one is the callback's own; each of them needs its own `?`.
3. `match` on `error.severity()`. Severities can be compared with `>=`.
4. `set_error_handler` takes the function itself.

</details>

Further reading: [`error` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/error/index.html).

---

Next: [Exclusive Systems and Direct World Access](31-world-access.md)
