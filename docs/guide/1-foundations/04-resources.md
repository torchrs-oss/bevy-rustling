<!-- Written by tools/gen_guide.py from exercises/04_resources. Change the exercises, not this file. -->

# Resources and Locals

Keep data that belongs to no entity of yours in resources, and give a system private memory with `Local`.

Welcome to the First Bank of Bevy. Not all data belongs to an entity of your
own making: there is one vault, one time lock, one alarm. These are Resources.
You will insert, initialise and remove them, build them from other data with
FromWorld, give systems private memory with Local, and discover where
resources really live (a surprise for anyone counting entities).

![A World holds entities with components and one Vault resource. deposit writes the Vault through ResMut and two other systems read it through Res. Each registered system also has a private Local.](../../images/guide/04_resources.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## resources1: Opening the Vault

Welcome to the First Bank of Bevy. Some data belongs to no particular
entity: there is exactly one vault. Bevy calls such data a `Resource`:

* `#[derive(Resource)]` turns a type into a resource.
* `app.insert_resource(value)` puts it in the world.
* `Res<T>` is a system parameter that reads it, `ResMut<T>` changes it:

```rust
fn heist(mut vault: ResMut<Vault>) { vault.gold = 0; }
```

A system asking for a resource that was never inserted is an error, and by
default that error stops the program.

> **Your task.** Open the bank with 100 gold, and make every frame's deposit
> add 50 gold to the vault.

Open [`exercises/04_resources/resources1.rs`](../../../exercises/04_resources/resources1.rs), and check it with:

```console
$ bevy-rustling run resources1
```

<details>
<summary>Hint</summary>

Register the value on the app with `insert_resource`. To change a resource the system needs
`mut vault: ResMut<Vault>` instead of `Res<Vault>`.

</details>

Further reading: [`examples/ecs/ecs_guide.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs).

## resources2: The Manager's Time Lock

The vault door has a time lock. Head office says 30 minutes is standard,
but a branch manager may set her own delay before the bank opens. Lately
her setting keeps vanishing.

There are two ways to add a resource:

* `app.insert_resource(value)` stores `value`, replacing any old one.
* `app.init_resource::<T>()` creates a `T` only if there is none yet.
  It builds it with `T::default()`.

`#[derive(Default)]` gives numbers the value 0. When 0 is the wrong
default, write `impl Default for T` yourself.

> **Your task.** A new bank gets a 30 minute lock, and a delay chosen by the
> manager survives `open_bank`.

Open [`exercises/04_resources/resources2.rs`](../../../exercises/04_resources/resources2.rs), and check it with:

```console
$ bevy-rustling run resources2
```

<details>
<summary>Hint</summary>

Replace `derive(Default)` with your own `impl Default for TimeLock`. Then look for the
`App` method that only creates a resource when it is missing: `init_resource`.

</details>

Further reading: [`World::init_resource` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.init_resource).

## resources3: A Key for Every Box

The bank needs one numbered key per safe deposit box. How many boxes there
are is written in the `Charter`, which differs from branch to branch.

`Default::default()` takes no arguments, so it cannot look anything up.
`init_resource` actually asks for the `FromWorld` trait, which receives
the whole `World`:

```rust
impl FromWorld for Sign {
    fn from_world(world: &mut World) -> Self {
        let name = world.resource::<BankName>().0.clone();
        Sign(format!("Welcome to {name}"))
    }
}
```

Every `Default` type gets `FromWorld` for free, so a type has one or the
other, never both.

> **Your task.** Make `init_resource` cut the keys `1, 2, ..., boxes`.

Open [`exercises/04_resources/resources3.rs`](../../../exercises/04_resources/resources3.rs), and check it with:

```console
$ bevy-rustling run resources3
```

<details>
<summary>Hint</summary>

Remove `Default` from the derive and write `impl FromWorld for KeyRack`. Inside
`from_world`, `world.resource::<Charter>()` reads the charter; a range can be `collect`ed.

</details>

Further reading: [`FromWorld` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/world/trait.FromWorld.html).

## resources4: The Night Guard

An `Alarm` resource exists only while an alarm is ringing. Most nights
there is none, and the guard's system crashes the whole bank.

A resource that may be missing is requested as `Option<Res<T>>`:

```rust
fn peek(secret: Option<Res<Secret>>) {
    if let Some(secret) = secret { /* it exists */ }
}
```

A system can also take a resource away again, using `Commands`:
`commands.remove_resource::<T>()`. It happens shortly after the system
has run.

> **Your task.** On each round the guard writes one line in the `Logbook`:
> `"all quiet"`, or `"intruder at the <door>"` if the alarm is ringing.
> After reporting an alarm, she switches it off by removing the resource.

Open [`exercises/04_resources/resources4.rs`](../../../exercises/04_resources/resources4.rs), and check it with:

```console
$ bevy-rustling run resources4
```

<details>
<summary>Hint</summary>

Make the parameter `Option<Res<Alarm>>` and `match` on it. Add a `mut commands: Commands`
parameter and call `remove_resource::<Alarm>()` after logging the intruder.

</details>

Further reading: [`Res` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/struct.Res.html).

## resources5: Tickets and Patrols

The bank has two teller windows and two guards. Each pair is one system,
added to two schedules (`Update` runs before `PostUpdate` every frame).
Customers are getting duplicate ticket numbers, and the guards forget how
many rounds they have walked.

A `Local<T>` parameter is private memory for a system. It starts at
`T::default()` and keeps its value from one run to the next:

```rust
fn blink(mut times: Local<u32>) { *times += 1; }
```

It belongs to the *registration*, not to the function: add the same system
twice and you get two separate locals. State that must be shared belongs
in a resource.

> **Your task.** * ticket numbers are 1, 2, 3, 4, ... across both windows;
> * each guard rings the bell on every third round of their own, writing
>   their round number in the `BellLog`.

Open [`exercises/04_resources/resources5.rs`](../../../exercises/04_resources/resources5.rs), and check it with:

```console
$ bevy-rustling run resources5
```

<details>
<summary>Hint</summary>

The two tellers each own a `Local`, so keep their count in the shared `Tickets` resource
(what it has issued already tells you the next number). The guards are the opposite case:
a plain `let` is forgotten after each run, a `Local<u32>` parameter is not.

</details>

Further reading: [`Local` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Local.html).

## resources6: The Midnight Head Count

The auditor counts everyone in the vault by counting entities. She keeps
finding far more "people" than there are, though nobody else is there.

The secret: in Bevy, resources live on entities too. Each resource is a
component on an entity of its own, which also carries the marker
`IsResource` (`bevy::ecs::resource::IsResource`). A broad query such as
`Query<Entity>` matches those entities like any others, including the
ones Bevy creates for its own resources. A query filter can leave them
out.

Your mission (the whole chapter at once):
* count only the real occupants, whatever components they have (or lack);
* audit only while an `AuditOrder` resource exists;
* number the audits 1, 2, 3, ... skipping frames without an order;
* record `(audit number, head count)` in the `AuditBook`;
* the book's `title` is `"Audit book of <bank name>"`, taken from the
  `Charter` when the book is created;
* `open_audit` must not overwrite a book that already exists.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/04_resources/resources6.rs`](../../../exercises/04_resources/resources6.rs), and check it with:

```console
$ bevy-rustling run resources6
```

<details>
<summary>Hint</summary>

Filter the query with `Without<IsResource>` and import
`bevy::ecs::resource::IsResource`. Then use `Option<Res<AuditOrder>>`, a `Local<u32>` for
the audit number, `impl FromWorld for AuditBook` (drop the `Default` derive) and
`init_resource`.

</details>

Further reading: [`IsResource` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/resource/struct.IsResource.html).

---

Next: [Commands](05-commands.md)
