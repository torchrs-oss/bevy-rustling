<!-- Written by tools/gen_guide.py from exercises/13_messages. Change the exercises, not this file. -->

# Messages

Let systems talk through messages, and know when a message arrives late or is lost.

The post office is open! Systems rarely call each other in Bevy. Instead they
leave messages: one system writes, any number of others read, when their turn
comes. You will learn to write, read, edit and drain messages, and why a letter
can arrive late or get lost altogether.

![A queue of five letters in frame 3. Letter A was written in frame 1 and has been dropped. count_mail has read to the end. file_mail did not run for a while: it missed A and will read B, C, D and E next.](../../images/guide/13_messages.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## messages1: The First Delivery

The village post office opens today. One clerk drops letters into the
pneumatic tube, another one pulls them out at the far end and delivers them.

In Bevy that tube is a *message*: data that one system writes and other
systems read, without the two knowing about each other. You need three things:

```rust
#[derive(Message)]                     // 1. a message type
struct Ping;
app.add_message::<Ping>();             // 2. register it with the App
fn send(mut w: MessageWriter<Ping>) { w.write(Ping); }          // 3. write...
fn receive(mut r: MessageReader<Ping>) { for _ping in r.read() {} }  // ...and read
```

`read()` hands you a `&Ping` for every message this reader has not seen yet.

> **Your task.** Make `Letter` a message, register it, and deliver the mail.

Open [`exercises/13_messages/messages1.rs`](../../../exercises/13_messages/messages1.rs), and check it with:

```console
$ bevy-rustling run messages1
```

<details>
<summary>Hint</summary>

Three small jobs: add `Message` to the derive, call `app.add_message::<Letter>()`
in the plugin, and loop over `tube.read()` in `deliver_letters`.

</details>

Further reading: [`examples/ecs/message.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs).

## messages2: Everybody Keeps Their Own Bookmark

The accountant counts the letters and adds up their stamps. The archivist
files the name of every sender. Both need to see *all* the mail.

A message is not used up when somebody reads it. Instead, every
`MessageReader` parameter of every system keeps a private bookmark (a
"cursor"): the position up to which *it* has read.

* `read()` gives the messages after the bookmark and moves the bookmark along.
* Other readers have their own bookmarks, so they are not affected.
* The bookmark survives from frame to frame, so nothing is read twice.

The accountant's books are wrong: the letters are counted, but the stamps
always add up to zero. And the archivist has not started work at all.

> **Your task.** Repair `count_mail` and give `file_mail` its own reader.

Open [`exercises/13_messages/messages2.rs`](../../../exercises/13_messages/messages2.rs), and check it with:

```console
$ bevy-rustling run messages2
```

<details>
<summary>Hint</summary>

The first `read()` moves the bookmark past everything, so go through the
letters only once and update both ledger fields in that pass. `file_mail` just
needs a `MessageReader<Letter>` parameter of its own.

</details>

Further reading: [`MessageReader` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.MessageReader.html).

## messages3: Closed for Lunch

Letters drop through the slot all day, but the postman only makes his round
while the post office is open. Somehow mail keeps vanishing over lunch.

Messages are not stored forever. Once per frame, at the start of the frame
(in the `First` schedule), Bevy throws the old ones away: a message can be
read during the frame it was written in and during the next one. Then it is
gone, whether anybody read it or not.

A reader that runs every frame never misses anything. A reader whose system
is switched off by `run_if` does: a bookmark cannot bring back a message
that has already been thrown away.

(With `TimePlugin`, part of `MinimalPlugins`, Bevy also waits for a
`FixedUpdate` step before it throws messages away. This app has no clock.)

> **Your task.** The postman still delivers only while the office is open, but
> not a single letter may get lost. Somebody must take the mail in all day.

Open [`exercises/13_messages/messages3.rs`](../../../exercises/13_messages/messages3.rs), and check it with:

```console
$ bevy-rustling run messages3
```

<details>
<summary>Hint</summary>

Gate the delivery, not the reading. One system (no `run_if`) pushes from the
`MessageReader` into `Sack`; a second one, with `.run_if(office_is_open)`, moves
the `Sack` into `Delivered` (`Vec::append` does that). Chain them.

</details>

Further reading: [`Messages` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.Messages.html).

## messages4: Next Day Delivery

The post office promises same-day delivery: a parcel handed in at the counter
is stamped, sorted and on a doorstep within one frame. Customers complain that
it takes days.

A reader only sees what has been written *so far*. If it runs before the
writer, it finds nothing now and picks the message up next frame. Nothing is
lost (see messages3), but each badly ordered hop costs one frame of delay.

```text
writer, then reader  ->  delivered in the same frame
reader, then writer  ->  delivered one frame late
```

And if you declare no order at all, Bevy may pick either one. The tests are
strict about that: two systems that share messages without a declared order
are reported as an error.

> **Your task.** Order the three stations so a parcel makes it in one frame.

Open [`exercises/13_messages/messages4.rs`](../../../exercises/13_messages/messages4.rs), and check it with:

```console
$ bevy-rustling run messages4
```

<details>
<summary>Hint</summary>

Writers must run before their readers: counter, then sorter, then courier.
Put all three in one tuple and `.chain()` them.

</details>

Further reading: [`examples/ecs/message.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs).

## messages5: Surcharge and Shipment

Parcels ride down the conveyor belt. First the cashier adds a 5 coin fuel
surcharge to each one, then the van driver loads them up and drives off.

The cashier wants to *change* messages in flight. A `MessageReader` plus a
`MessageWriter` of the same type cannot share a system (one borrows the
messages, the other borrows them mutably). `MessageMutator<M>` is made for
this: its `read()` hands out `&mut M`, and later readers see the changes.

The driver wants to *take* the parcels, not just look at them. Behind every
reader and writer is an ordinary resource, `Messages<M>`, and you may ask for
it directly. `drain()` removes all messages and gives them to you by value:

```rust
fn take_all(mut pings: ResMut<Messages<Ping>>) {
    for ping in pings.drain() { /* `ping` is a `Ping`, not a `&Ping` */ }
}
```

Use it with care: what you drain is gone for every other reader too.

> **Your task.** Fix the cashier, then help the driver load the van.

Open [`exercises/13_messages/messages5.rs`](../../../exercises/13_messages/messages5.rs), and check it with:

```console
$ bevy-rustling run messages5
```

<details>
<summary>Hint</summary>

`add_surcharge` needs only one parameter, a `MessageMutator<Parcel>`; its
`read()` yields `&mut Parcel`. `load_van` can take `ResMut<Messages<Parcel>>`
and move whatever `drain()` returns into the van.

</details>

Further reading: [`MessageMutator` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.MessageMutator.html).

## messages6: The Sorting Hall

The big city branch! Every parcel passes three stations, and the stations
only talk to each other through messages:

```text
              +-- no address ------------------> Returned --+
Incoming -> inspect                                          \
              +-- Accepted -> weigh -+-- up to 20 kg -> AirMail --> dispatch
                                     +-- over 20 kg --> Freight -/    |
                                                                      v
                                                                   Manifest
```

A system may hold any number of readers and writers. Only a writer (or
mutator) may not share it with another reader or writer of the same type.

> **Your task.** Register the messages, write the three stations and schedule
> them in `PostOfficePlugin`, so that every parcel is in the `Manifest` by the
> end of the frame in which it came in.

Open [`exercises/13_messages/messages6.rs`](../../../exercises/13_messages/messages6.rs), and check it with:

```console
$ bevy-rustling run messages6
```

<details>
<summary>Hint</summary>

Each station loops over `read()` and writes to the next with a
`MessageWriter`. A station with two outcomes has two writers; `dispatch` has
three readers. Register with `add_message` and `.chain()` the systems in the
order parcels travel.

</details>

Further reading: [`examples/ecs/message.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs).

---

Next: [Events and Observers](14-observers.md)
