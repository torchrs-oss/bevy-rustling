<!-- Written by tools/gen_guide.py from exercises/15_change_detection. Change the exercises, not this file. -->

# Change Detection

React only to what was added, changed or removed since a system last ran.

The museum closes at six, and you are the night guard. Nobody can watch every
painting all the time, so Bevy keeps track of what was added, changed or
removed. Learn to react to exactly that: `Added`, `Changed`, `Ref`,
`set_if_neq`, `RemovedComponents` and changed resources.

![Three paintings over four frames. In frame 1 all are new, so all count as changed. In frame 2 one is written and inspect sees one. In frame 3 nothing matches. In frame 4 a write with the same value matches.](../../images/guide/15_change_detection.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## change_detection1: Who Touched the Paintings?

Your first night as a museum guard. The job is to report every painting that
somebody has touched. So far you report *every painting, every frame*, and
the day manager has stopped reading your notes.

Bevy records when each component was last written. The `Changed<T>` query
filter keeps only the entities whose `T` was written since *this system last
ran*:

```rust
fn react(query: Query<&Health, Changed<Health>>) { /* only the news */ }
```

A newly added component counts as changed too, so on your first round every
painting is news. After that, only the ones that somebody moved.

> **Your task.** Make `inspect` report only the paintings whose `Tilt` changed.

Open [`exercises/15_change_detection/change_detection1.rs`](../../../exercises/15_change_detection/change_detection1.rs), and check it with:

```console
$ bevy-rustling run change_detection1
```

<details>
<summary>Hint</summary>

A second type parameter of `Query` is a filter. `Changed<Tilt>` can filter
on a component that the query does not fetch.

</details>

Further reading: [`examples/ecs/change_detection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs).

## change_detection2: The Visitor Counter

The museum counts its visitors at the door. Tonight the counter says that
3000 people came in. There are two of them, and they keep wandering from room
to room.

`Changed<T>` answers "was `T` written since I last looked?". Every write
counts, including the very first one. `Added<T>` is narrower: it matches only
when `T` has *arrived* on the entity since this system last ran.

So everything `Added` is also `Changed`, but not the other way round. Writing
to a component, or inserting a new value over an old one, changes it without
adding it.

> **Your task.** Count every arrival exactly once. Somebody who goes home and
> comes back has arrived again.

Open [`exercises/15_change_detection/change_detection2.rs`](../../../exercises/15_change_detection/change_detection2.rs), and check it with:

```console
$ bevy-rustling run change_detection2
```

<details>
<summary>Hint</summary>

`Changed<Visitor>` matches every write, and `wander` writes all the time.
There is a narrower filter that only matches newly arrived components.

</details>

Further reading: [`Added` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Added.html).

## change_detection3: New, Moved, or Quiet?

The curator wants a better report. For each exhibit: is it a NEW one, was it
MOVED, or did nothing happen? And she wants to know how many were quiet, so
she knows you actually looked at them.

A filter such as `Changed<T>` hides the entities that don't match. To visit
*everything* and still ask what happened, fetch `Ref<T>` instead of `&T`. It
reads like `&T` and also answers questions:

```rust
fn look(query: Query<Ref<Health>>) {
    for health in &query {
        health.is_added();   // did it arrive since this system last ran?
        health.is_changed(); // was it written? (also true if just added)
    }
}
```

> **Your task.** In `patrol`, write "NEW \<name>" for an exhibit that has just
> arrived, "MOVED \<name>" for one whose `Room` was otherwise written, and add 1
> to `Report::quiet` for each of the rest.

Open [`exercises/15_change_detection/change_detection3.rs`](../../../exercises/15_change_detection/change_detection3.rs), and check it with:

```console
$ bevy-rustling run change_detection3
```

<details>
<summary>Hint</summary>

Fetch `Ref<Room>` and call `is_added()` and `is_changed()` on it. A new
component is both added and changed, so think about which you ask first.

</details>

Further reading: [`examples/ecs/change_detection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs).

## change_detection4: The Clicking Lamps

Every display case has a lamp that lights up while someone is near it. An
electrician logs each time a lamp is switched. According to the log, every
lamp is switched every single frame, even in an empty museum.

Change detection does not compare values. It flags a component as changed as
soon as you reach it *mutably*, which is what happens here:

```rust
*lamp = Lamp::Off; // flagged as changed, even if it was already `Off`
```

(Merely looping over `&mut Lamp` without writing flags nothing.) When a type
implements `PartialEq`, components and resources offer `set_if_neq`, which
writes and flags only if the new value is different.

> **Your task.** Make `control_lamps` flag a lamp only when it really switches.

Open [`exercises/15_change_detection/change_detection4.rs`](../../../exercises/15_change_detection/change_detection4.rs), and check it with:

```console
$ bevy-rustling run change_detection4
```

<details>
<summary>Hint</summary>

Writing through `*lamp = ...` always flags the component. `Lamp` derives
`PartialEq`, so `set_if_neq` is available on `lamp`.

</details>

Further reading: [`DetectChangesMut` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/trait.DetectChangesMut.html).

## change_detection5: The Slow Alarm

A thief lifted the Star Diamond off its cushion. The alarm did go off, one
frame later, which is exactly how long a good thief needs.

"Changed" always means "changed since *this system* last ran". Each system
keeps its own bookmark. A change is never lost just because the detector ran
first: the detector finds it on its *next* run.

```rust
frame 3:  detector (sees nothing yet)  ->  writer (changes it)
frame 4:  detector (sees it now)       ->  writer
```

When the reaction has to happen in the same frame, order the writer before
the detector.

> **Your task.** Make the alarm ring in the very frame of the theft.

Open [`exercises/15_change_detection/change_detection5.rs`](../../../exercises/15_change_detection/change_detection5.rs), and check it with:

```console
$ bevy-rustling run change_detection5
```

<details>
<summary>Hint</summary>

`.chain()` runs systems in the order you list them. Which one has to go
first so that the other can see its work in the same frame?

</details>

Further reading: [`examples/ecs/change_detection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs).

## change_detection6: The Empty Pedestals

Things are vanishing. Some exhibits are taken off display (their `OnDisplay`
component is removed), others disappear altogether (the entity is despawned).
`Changed` cannot help: there is nothing left to query.

The `RemovedComponents<T>` system parameter lists the entities that lost a
`T`, whether by removal or by despawn:

```rust
fn mourn(mut removed: RemovedComponents<Ghost>) {
    for entity in removed.read() { /* each removal shows up once */ }
}
```

You only get the `Entity`: the component's value is gone, and the entity may
be gone too. Like a message reader, each system reads at its own pace, but
removals are only kept for about two frames.

> **Your task.** Make `report_missing` note every entity that stops being on
> display, once.

Open [`exercises/15_change_detection/change_detection6.rs`](../../../exercises/15_change_detection/change_detection6.rs), and check it with:

```console
$ bevy-rustling run change_detection6
```

<details>
<summary>Hint</summary>

Add a `mut removed: RemovedComponents<OnDisplay>` parameter and loop over
`removed.read()`. Despawned entities show up there too.

</details>

Further reading: [`RemovedComponents` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/struct.RemovedComponents.html).

## change_detection7: The Night Shift

Final exam: run the security desk. Each frame the desk decides on a `Status`,
and the radio announces it *only when it is different from before*. A guard
who says "all calm" sixty times a second gets reassigned to the car park.

Resources have change detection too: `ResMut` has `set_if_neq`, `Res` has
`is_changed()`, and the run condition `resource_changed::<R>` does that check
for a whole system:

```rust
app.add_systems(Update, redraw.run_if(resource_changed::<Score>));
```

> **Your task.** * `assess`: set `Status::Alert` if, since its last run, an exhibit was moved
>   (its `Position` was written; hanging up a new one does not count) or an
>   `Exhibit` was removed or despawned. Otherwise set `Status::Calm`.
> * `announce` must only report when the `Status` really changes (the opening
>   "Calm" of the night included).

Open [`exercises/15_change_detection/change_detection7.rs`](../../../exercises/15_change_detection/change_detection7.rs), and check it with:

```console
$ bevy-rustling run change_detection7
```

<details>
<summary>Hint</summary>

`assess` needs `Ref<Position>` (moved means changed but not added) and
`RemovedComponents<Exhibit>`. Read all removals every run, even if you already
know there is an alert (beware of `||` skipping the read), or they linger.
Finish with `set_if_neq`, and give `announce` a `run_if`.

</details>

Further reading: [`examples/ecs/removal_detection.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/removal_detection.rs).

---

Next: [Hierarchies and Relationships](16-relationships.md)
