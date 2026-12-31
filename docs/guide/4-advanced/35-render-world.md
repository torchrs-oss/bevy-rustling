<!-- Written by tools/gen_guide.py from exercises/35_render_world. Change the exercises, not this file. -->

# Sub-apps and Extraction

Copy data from the main world into a second one each frame, as Bevy's renderer does.

Welcome to the shadow-puppet theatre: puppets move on a stage, the audience sees
only a screen. Bevy's renderer works like that. It lives in a second world, and
each frame is EXTRACTED from the main world into it. You will build such a screen
by hand: a sub-app, an extract function, partner entities, extraction plugins.
Our screen paints with text. The real one (`RenderApp`, in `bevy::render`) adds the
GPU: pipelines, bind groups, draw calls, often on a thread of its own. This course
has no GPU, so continue with `examples/ecs/extraction.rs`, `examples/shader/` and
`examples/shader_advanced/` at <https://github.com/bevyengine/bevy/tree/v0.20.1/examples>

![The main world on the left and a sub-app's world on the right. Two puppets have partner entities over there, linked by SubEntity and MainEntity, and their Pose is copied in ExtractSchedule. A third entity stays behind.](../../images/guide/35_render_world.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## render_world1: The Other Side of the Screen

A shadow-puppet theatre is really two places. On the STAGE the puppeteers move
their puppets about. On the SCREEN there are only shadows. The audience never
sees the stage, and the screen knows nothing about strings and glue.

Bevy's renderer is built the same way. An `App` can own extra `SubApp`s, and
each one has its own `World`: its own entities, resources and schedules. The
world you have used so far is called the MAIN world.

```rust
let mut sub = SubApp::new();
sub.init_resource::<Dust>().add_systems(Sweep, sweep_floor);
app.insert_sub_app(Backstage, sub);     // `Backstage` is an `AppLabel`
```

A fresh sub-app is very passive. It belongs to no app until somebody inserts it
under a label (an `AppLabel`). And it has no `Main` schedule to call all the
others: on each `app.update()` it runs exactly ONE schedule, the one named in
its `update_schedule` field. By default that is `None`, so nothing runs at all.

> **Your task.** Install the screen in the theatre, and make it flicker once per
> frame.

Open [`exercises/35_render_world/render_world1.rs`](../../../exercises/35_render_world/render_world1.rs), and check it with:

```console
$ bevy-rustling run render_world1
```

<details>
<summary>Hint</summary>

`update_schedule` is a public field holding an `Option`: wrap the interned label
of the schedule that `flicker` was added to. `App` has a method for adopting a
finished sub-app: look for `insert_sub_app`.

</details>

Further reading: [`SubApp` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/app/struct.SubApp.html).

## render_world2: Let There Be Light

The screen flickers nicely, but it stays blank: the two worlds cannot see each
other. Something has to carry the puppets' outlines across. In the theatre that
is the lamp. In Bevy it is EXTRACTION.

A sub-app may have one extract function. It is the only moment when both worlds
are in the same room:

```rust
sub_app.set_extract(|main_world, sub_world| { /* copy things across */ });
```

`app.update()` then does this: 1. run the main world's schedules, 2. call the
extract function, 3. run the sub-app's schedule. Afterwards the worlds are strangers
again, so a renderer can draw frame 1 while the game already simulates frame 2.

Beware: the sub world is an ordinary world. It KEEPS everything you put into it.
An extract function that only ever spawns leaves yesterday's shadows hanging next
to today's. The simplest cure is to wipe the shadows first and redraw them all.
(Wipe only the shadows. The screen has furniture of its own, and resources are
stored on entities too, so `World::clear_entities` would sweep those out as well.)

> **Your task.** Write `cast_light` and install it. Each frame the screen shows one
> `Shadow` per `Puppet`, as tall as the puppet times the lamp's `zoom`.

Open [`exercises/35_render_world/render_world2.rs`](../../../exercises/35_render_world/render_world2.rs), and check it with:

```console
$ bevy-rustling run render_world2
```

<details>
<summary>Hint</summary>

You hold both worlds as `&mut World`, so ordinary `World` methods are enough:
`stage.query::<..>().iter(stage)`, `stage.resource::<..>()` and `screen.spawn(..)`.
Read the zoom into a variable before you loop. To get rid of the old shadows,
`World::despawn_all` takes a query filter as its type parameter.

</details>

Further reading: [`SubApp::set_extract` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/app/struct.SubApp.html#method.set_extract).

## render_world3: Whose Shadow Is This?

Wiping the screen every frame works, but the screen can never remember anything
about a shadow. So the theatre now KEEPS its shadows, as Bevy's renderer does:
each puppet gets one partner entity in the screen world, for life.

`bevy::extract` does the matchmaking. `ExtractPlugin` creates the sub-app, and
before each extraction it "syncs": every main entity with `SyncToSubWorld<L>`
gets a partner, and the partner of a despawned entity is despawned. (`L` is the
label of the sub-app.) The partners know each other:

```text
main world:  12v0  SubEntity<ScreenApp>(70v0)  ---.
sub world:   70v0  MainEntity(12v0)            <--'
```

An `Entity` is only meaningful in its own world. 12v0 may exist on the screen
too, but there it is somebody else!

Next, the plugin runs `ExtractSchedule`. Its systems live in the SUB world, so
`Commands` and `Res` mean the sub world. Wrap a read-only param in `Extract<..>`
to read the main world. A query for `SubEntity<L>` (no `&`) yields the partner's id:

```rust
fn extract_hats(mut commands: Commands, hats: Extract<Query<(SubEntity<L>, &Hat)>>) { .. }
```

> **Your task.** The lanterns behind the screen are wearing the puppets' shadows.
> Give each shadow to the right entity.

Open [`exercises/35_render_world/render_world3.rs`](../../../exercises/35_render_world/render_world3.rs), and check it with:

```console
$ bevy-rustling run render_world3
```

<details>
<summary>Hint</summary>

Two changes. The puppet must require `SyncToSubWorld<ScreenApp>`, or it gets no
partner. And the query must ask for the partner's id, `SubEntity<ScreenApp>`,
instead of the puppet's own `Entity`. The loop can stay as it is.

</details>

Further reading: [`examples/ecs/extraction.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/extraction.rs).

## render_world4: The Self-Tracing Lamp

Most extraction is dull: "copy this component to my partner, every frame". Bevy
writes such systems for you. Derive the trait, name the target sub-app, and add
the matching plugin to the main app:

```rust
#[derive(Component, Clone, ExtractComponent)]
#[extract_app(MyApp)]
struct Hat(u32);

app.add_plugins(ExtractComponentPlugin::<Hat, MyApp>::default());
```

That also makes `Hat` require `SyncToSubWorld<MyApp>`, and takes the copy off the
partner when the original is removed. `ExtractResource` and
`ExtractResourcePlugin` do the same for a resource, copying it when it changed.
(But a resource removed from the main world stays behind in the sub world.)

One trap: these plugins add a system to the sub-app while they are being built.
If there is no such sub-app yet, they carry on without it, and a component plugin
does not even complain. That is deliberate: a game without a GPU has no render
world, and its plugins should still load.

> **Your task.** The puppets' `Pose` is set up for extraction, yet never arrives.
> Find out why. Then get the `LampColor` across too.

Open [`exercises/35_render_world/render_world4.rs`](../../../exercises/35_render_world/render_world4.rs), and check it with:

```console
$ bevy-rustling run render_world4
```

<details>
<summary>Hint</summary>

Plugins in a tuple are built from first to last. Which one creates the sub-app,
and which one needs it? For the lamp, copy what `Pose` does, with the `Resource`
flavours of the derive and the plugin (the `#[extract_app(..)]` line is the same).

</details>

Further reading: [`ExtractComponentPlugin` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/extract/extract_component/struct.ExtractComponentPlugin.html).

## render_world5: Opening Night

Tonight the screen gets a painter. After each extraction it paints the
silhouettes onto a `Canvas`, one character per column: `..###...*..`
The dress rehearsal shows two problems.

1. A puppet behind the curtain still casts a shadow.
2. Sparks fly on the stage (as messages) and never show up on the screen.

For the first: a hand-written `ExtractComponent` decides for itself what crosses over.

* `QueryData` is what it reads on the main entity (like `Query`'s first parameter,
  with `&'static`), `Out` is what it inserts on the partner.
* Returning `None` REMOVES `SyncComponent::Target` from the partner. `Target` is
  also what goes when the main component is removed. What is not in there, stays.
* An entity that fails `QueryFilter` is not looked at, so its partner simply
  keeps whatever it got last time!

For the second: a spark lasts one frame. It has no main entity, so extraction
just spawns one in the sub world. Kept worlds need a broom for such things: an
entity with `TemporaryEntity<L>` is despawned at the end of the sub-app's frame.
`Extract<MessageReader<..>>` reads the main world's messages, each one once.

So: keep what lasts (and what the sub world wants to remember), and let what is
momentary be swept away. That is how Bevy's real render world works, too.

> **Your task.** Finish both extractions.

Open [`exercises/35_render_world/render_world5.rs`](../../../exercises/35_render_world/render_world5.rs), and check it with:

```console
$ bevy-rustling run render_world5
```

<details>
<summary>Hint</summary>

Curtain: let `QueryData` be a tuple that also asks `Has<BehindCurtain>`, and return
`None` when it is true. That removes `Target`, so `Target` must name the component
to take away. Leave `QueryFilter` alone: filtered-out puppets keep their old shadow.
Sparks: in `ExtractSchedule`, read `mut sparks: Extract<MessageReader<Spark>>` and
spawn the glow together with `TemporaryEntity::<ScreenApp>::default()`.

</details>

Further reading: [`ExtractComponent` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/extract/extract_component/trait.ExtractComponent.html).

---

Next: [Final Puzzle: The Dungeon Tick](36-puzzle-dungeon.md)
