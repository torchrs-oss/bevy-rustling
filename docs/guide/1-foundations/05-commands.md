<!-- Written by tools/gen_guide.py from exercises/05_commands. Change the exercises, not this file. -->

# Commands

Order entities to be created, changed and despawned, and know when those orders are carried out.

You are apprenticed to a wizard with a summoning circle. Systems don't create
or destroy things on the spot: they write orders called `Commands`. Learn to
spawn, change and banish entities, what "deferred" really means, how to survive
orders that fail, and how to write your own commands, even delayed ones.

![A system queues three commands: spawn a Spirit, insert Bound on the imp, despawn the owl. The world does not change while the system runs. At the sync point the three are applied one after another.](../../images/guide/05_commands.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## commands1: Drawing the Circle

Every good summoning starts with a circle: five candles, and a familiar who
keeps the wizard company.

A system does not poke the `World` directly to create things. It asks for
`Commands` and writes down orders, which Bevy carries out shortly after:

```rust
let cat = commands.spawn(Cat).id(); // an order: "make a cat"
commands.insert_resource(Pet(cat)); // another: "remember which one"
```

`spawn` hands back an `EntityCommands` for the new entity, and `.id()` gives
you its `Entity` right away, ready to be stored for later.

> **Your task.** Light the candles, call the familiar, and write down who it is.

Open [`exercises/05_commands/commands1.rs`](../../../exercises/05_commands/commands1.rs), and check it with:

```console
$ bevy-rustling run commands1
```

<details>
<summary>Hint</summary>

A `for place in 0..5` loop with `commands.spawn(..)` handles the candles.
For the familiar, keep what `spawn(..).id()` returns and hand it to
`commands.insert_resource(..)`.

</details>

Further reading: [`Commands` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html).

## commands2: The Spirit That Got Away

The rule of the circle: every spirit must be bound the moment it appears.
The wizard summons one, then binds every unbound spirit in sight. Yet each
night, the newest spirit is loose and rattling the teacups.

Commands are DEFERRED. `commands.spawn(..)` only writes an order into a
queue. The order is carried out later (at the latest when the schedule
finishes), so for the rest of THIS system the new entity is not in any query:

```rust
commands.spawn(Ghost);
ghosts.iter().count(); // does not include that ghost!
```

You can still give further orders about it, because `spawn` hands you its
`EntityCommands` (and its `.id()`) immediately. Orders run in the sequence
you gave them.

> **Your task.** No spirit may be unbound when the night is over, neither the
> new one nor any stray that was already wandering about.
>
> One law of the circle: the summoning is sacred. A spirit always appears as a
> `Spirit` and nothing else; binding it is a second order.

Open [`exercises/05_commands/commands2.rs`](../../../exercises/05_commands/commands2.rs), and check it with:

```console
$ bevy-rustling run commands2
```

<details>
<summary>Hint</summary>

You don't need a query to reach something you just spawned. `spawn` returns
its `EntityCommands`, so you can chain another order onto it (don't add `Bound`
to the `spawn` itself). Keep the loop:
it still deals with the strays.

</details>

Further reading: [`Commands` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html).

## commands3: Ribbit

A cursed apprentice should BECOME a frog. Instead the tower is filling up
with strange new frogs while the apprentices stand around, still cursed.

`commands.spawn` always makes a brand new entity. To change one that already
exists, ask for its `EntityCommands` with `commands.entity(id)`:

```rust
commands
    .entity(prince)
    .remove::<Crown>()      // take a component off
    .insert(Warts);         // put one on (or overwrite it)
```

Everything you don't touch (the name, say) stays on the entity.

> **Your task.** Turn every `Cursed` apprentice into a frog. The same entity
> gains `Frog` and loses both `Human` and `Cursed`. Everyone else is left alone.

Open [`exercises/05_commands/commands3.rs`](../../../exercises/05_commands/commands3.rs), and check it with:

```console
$ bevy-rustling run commands3
```

<details>
<summary>Hint</summary>

Replace the `spawn` with `commands.entity(apprentice)` and chain `.remove::<..>()`
and `.insert(..)`. `remove` accepts a tuple of component types.

</details>

Further reading: [`EntityCommands` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html).

## commands4: Closing Time

Summoned creatures are only on loan. Each turn the hourglass of every guest
runs down by one, and when it reaches zero the guest must be banished,
entirely. No empty husks may be left lying on the floor.

`commands.entity(id).despawn()` removes an entity and all its components.
It is perfectly safe to order this while looping over a query: the order is
deferred, so nothing disappears from under your feet mid-loop.

A query can fetch the entity ID next to the components:
`Query<(Entity, &mut Hourglass)>`.

> **Your task.** Banish every guest whose hourglass has run out.

Open [`exercises/05_commands/commands4.rs`](../../../exercises/05_commands/commands4.rs), and check it with:

```console
$ bevy-rustling run commands4
```

<details>
<summary>Hint</summary>

The system needs two new things: a `Commands` parameter, and `Entity` in the
query so you know whom to banish. Then `commands.entity(..).despawn()`.

</details>

Further reading: [`EntityCommands::despawn` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html#method.despawn).

## commands5: Names in the Grimoire

At midnight the wizard banishes every spirit marked for exile, then blesses
every name written in the grimoire. But the grimoire is old: some of those
names belong to spirits that are long gone, or are leaving this very moment.
Blessing thin air makes the whole tower explode.

A command can fail when it is finally carried out. Calling `insert` on an
entity that no longer exists is an error, and by default a command error
panics. Some commands have a forgiving twin that shrugs and does nothing:
`try_insert`, `try_remove`, `try_despawn`.

(`commands.get_entity(id)` returns an `Err` for an entity that is already
gone. It cannot foresee a despawn that is still waiting in the queue.)

> **Your task.** Bless every spirit that is still around after midnight, and
> survive the names of those that are not.

Open [`exercises/05_commands/commands5.rs`](../../../exercises/05_commands/commands5.rs), and check it with:

```console
$ bevy-rustling run commands5
```

<details>
<summary>Hint</summary>

Checking `get_entity` first is not enough: the exiled spirit still exists while
the system runs. Use the forgiving version of `insert`.

</details>

Further reading: [`examples/ecs/error_handling.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/error_handling.rs).

## commands6: No Credit for Golems

A golem costs mana. The wizard has 25, three orders for golems costing 10
each, and somehow ends up with all three golems. The guild is furious.

The culprit: `Res<Mana>` still shows the old amount after you have ordered a
change, because the order has not run yet. So the check must happen when the
order runs. You can write your own command for that: any type implementing
`Command`. Its `apply` gets the whole `&mut World`, up to date:

```rust
struct Ring(u32);
impl Command for Ring {
    type Out = ();                        // nothing to report back
    fn apply(self, world: &mut World) {
        world.resource_mut::<Bell>().0 += self.0;
    }
}
commands.queue(Ring(3));
```

Queued commands run one at a time, so each sees what the previous one did.
(For one-offs, `commands.queue(|world: &mut World| { .. })` works too.)

> **Your task.** Finish the `SummonGolem` command and have the ritual queue one
> for every order. Only the command may judge the purse: mana can still change
> between the ritual giving its orders and the orders being carried out.

Open [`exercises/05_commands/commands6.rs`](../../../exercises/05_commands/commands6.rs), and check it with:

```console
$ bevy-rustling run commands6
```

<details>
<summary>Hint</summary>

Inside `apply`, use `world.resource_mut::<Mana>()` to check and pay, then
`world.spawn(..)`. In the ritual, `commands.queue(SummonGolem { cost })` for
every order, without looking at the mana there.

</details>

Further reading: [`Command` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.Command.html).

## commands7: The Grand Summoning

Tonight's ritual has a strict timetable:

```text
now          the `Portal` opens
after 1 s    a `Demon` steps out
after 2 s    that demon is `Bound`
after 3 s    portal and demon vanish, and the chronicle records "sealed"
```

One system can order all of it at once with delayed commands:

```rust
let mut delayed = commands.delayed();
let owl = delayed.secs(5.0).spawn(Owl).id();  // usable right away
delayed.secs(8.0).entity(owl).despawn();
```

`delayed.secs(t)` behaves like `Commands` whose orders wait `t` seconds,
counted from now (not from the previous step). It needs Bevy's time plugin,
which is part of `MinimalPlugins`. While `delayed` is alive it borrows
`commands`, so give your immediate orders first.

> **Your task.** Write the whole timetable into `grand_ritual`. Writing in the
> chronicle is not a built-in command, so queue a closure for it.

Open [`exercises/05_commands/commands7.rs`](../../../exercises/05_commands/commands7.rs), and check it with:

```console
$ bevy-rustling run commands7
```

<details>
<summary>Hint</summary>

Spawn the portal with plain `commands` and keep its id, then call
`commands.delayed()`. Keep the demon's id from the delayed spawn. For the
chronicle: `delayed.secs(3.0).queue(|world: &mut World| { .. })` with
`world.resource_mut::<Chronicle>()`.

</details>

Further reading: [`examples/ecs/delayed_commands.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/delayed_commands.rs).

---

Next: [Ordering and System Sets](06-scheduling.md)
