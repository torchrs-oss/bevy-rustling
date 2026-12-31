<!-- Written by tools/gen_guide.py from exercises/20_transforms. Change the exercises, not this file. -->

# Transforms

Place, turn and scale entities, nest them, and convert between local space and world space.

A clockmaker needs help with her orrery, a brass model of the solar system. You
will place, turn and resize things with `Transform`, mount moons on planets, learn
when the world-space `GlobalTransform` is up to date, and convert between world and
local space. Nothing is drawn here; to watch transforms move, see the official
example (needs a window):
<https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/transform.rs>

![A sun, a planet that is its child and a moon that is the planet's child. Each GlobalTransform is the parent's combined with the entity's own Transform. In Update it still holds last frame's result; after TransformSystems::Propagate it is current.](../../images/guide/20_transforms.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## transforms1: Winding Up the Orrery

A clockmaker has asked you to restore her orrery, a brass model of the solar
system. The sun and the planet are still lying in a heap in the middle of the
table, and the sun's spring is broken: it clicks, but never gets any further.

Where a thing is, which way it is turned and how big it is all live in one
component, `Transform`, with three public fields:

```rust
Transform {
    translation: Vec3, // position
    rotation: Quat,    // orientation
    scale: Vec3,       // size factor on each axis (1.0 = normal)
}
```

Start from `Transform::from_xyz(x, y, z)` or `Transform::default()` and adjust
with builders such as `.with_scale(Vec3::splat(2.0))`. To change one later,
assign a field, or call a method such as `rotate_y(radians)`, which turns it
a bit further from wherever it already is.

> **Your task.** Set up the two bodies and get the sun spinning.

Open [`exercises/20_transforms/transforms1.rs`](../../../exercises/20_transforms/transforms1.rs), and check it with:

```console
$ bevy-rustling run transforms1
```

<details>
<summary>Hint</summary>

`Transform::from_xyz(..)` or `Transform::default()`, followed by
`.with_scale(Vec3::splat(..))`, covers both bodies. The sun's spring: assigning
`rotation` replaces the old rotation every frame. `Transform` has a `rotate_y`
method that adds to it instead.

</details>

Further reading: [`examples/transforms/transform.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/transform.rs).

## transforms2: Nose First

The orrery has two new toys: a little brass comet that should fly in a tidy
square, and a tiny telescope that should keep watching the planet. The comet
ignores its own steering, and the telescope stares at the wall.

A rotation gives an entity its own idea of "ahead". In Bevy the nose of a
`Transform` points along its local -Z axis, and `transform.forward()` tells you
where that is in the surrounding space. It returns a `Dir3` (a vector of length
1), so `transform.forward() * 3.0` is a step of length 3. There are also
`back()`, `right()`, `left()`, `up()` and `down()`.

The opposite question, "which rotation makes me face that point?", is answered
by `looking_at`, which builds a turned copy, and `look_at`, which turns an
existing transform. Both want the target point and a rough "up" direction,
usually `Vec3::Y`.

> **Your task.** Make the comet follow its nose, and aim the telescope.

Open [`exercises/20_transforms/transforms2.rs`](../../../exercises/20_transforms/transforms2.rs), and check it with:

```console
$ bevy-rustling run transforms2
```

<details>
<summary>Hint</summary>

`comet.forward()` is the direction of the nose: multiply it by `SPEED` and add it
to `comet.translation` (compute the step first, then add it). For the telescope,
call `look_at` on it with the planet's `translation` and `Vec3::Y` as up.

</details>

Further reading: [`examples/transforms/3d_rotation.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/3d_rotation.rs).

## transforms3: The Moon Comes Along

Time for gears. Each brass arm of the orrery turns around its own pivot, and
should carry everything mounted on it. Right now every part is loose on the
table: the arms spin, and nothing goes anywhere.

`Transform` is *local*: it is measured from the entity's parent (or from the
world origin if it has none). The result in world space is a second component,
`GlobalTransform`, which Bevy adds together with `Transform` and computes for
you by walking down the `ChildOf` tree. Move, turn or scale a parent and every
descendant follows, without its own `Transform` changing at all.

That computation is done by `TransformPlugin`. It is part of `DefaultPlugins`,
but not of `MinimalPlugins`: without it, `GlobalTransform` is never updated.

A turning arm is just an invisible entity sitting at the pivot: rotate it, and
a child placed at some distance from it travels in a circle.

> **Your task.** Assemble the orrery, each part mounted on the one before:
>
> ```text
> Sun -> EarthArm -> Earth -> MoonArm -> Moon
> ```

Open [`exercises/20_transforms/transforms3.rs`](../../../exercises/20_transforms/transforms3.rs), and check it with:

```console
$ bevy-rustling run transforms3
```

<details>
<summary>Hint</summary>

Nest the parts with `children![..]`, one level inside the other, so that there is
a single `commands.spawn` call for the sun. Keep every component and number each
part already has.

</details>

Further reading: [`examples/transforms/transform.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/transform.rs).

## transforms4: Yesterday's Starlight

The clockmaker keeps a logbook of where the moon is after every frame. The
entries are all perfectly accurate... for the frame before.

`GlobalTransform` is not updated the moment you write a `Transform`. The
propagation systems recompute it once per frame, in `PostUpdate`, in the system
set `TransformSystems::Propagate`. Anything that reads a `GlobalTransform`
before that set, for instance in `Update`, sees the result of the previous
frame.

So: move things in `Update`, and read world positions after propagation. You
order against a set just like against a system:

```rust
app.add_systems(SomeSchedule, my_system.after(SomeSet));
```

(`TransformSystems` is in the prelude.)

> **Your task.** Make the logbook record where the moon is now.

Open [`exercises/20_transforms/transforms4.rs`](../../../exercises/20_transforms/transforms4.rs), and check it with:

```console
$ bevy-rustling run transforms4
```

<details>
<summary>Hint</summary>

Register `record_moon` on its own in `PostUpdate`, and order it
`.after(TransformSystems::Propagate)`. Being in `PostUpdate` is not enough: without
the ordering it may still run before propagation.

</details>

Further reading: [`TransformSystems` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/transform/enum.TransformSystems.html).

## transforms5: The Impatient Astronomer

The clockmaker's apprentice wants to know where the moon is *immediately*
after the arm has turned, still in `Update`, because other gears depend on the
answer. Waiting for `PostUpdate` is not an option, and the stored
`GlobalTransform` is one turn behind.

`TransformHelper` is a system parameter that computes a fresh
`GlobalTransform` on demand, from the current `Transform`s of an entity and
all its ancestors:

```rust
use bevy::transform::helper::TransformHelper;

fn system(helper: TransformHelper, /* .. */) {
    // A `Result`: the entity may not exist, or lack a `Transform`.
    let fresh: Result<GlobalTransform, _> = helper.compute_global_transform(entity);
}
```

It walks up the whole tree on every call, so use it where you really need the
answer now, and the stored component everywhere else. It reads `Transform`, so
the same system cannot also write `Transform` through another query.

> **Your task.** Give the apprentice an answer that is not out of date.

Open [`exercises/20_transforms/transforms5.rs`](../../../exercises/20_transforms/transforms5.rs), and check it with:

```console
$ bevy-rustling run transforms5
```

<details>
<summary>Hint</summary>

Ask for the moon's `Entity` (`Single<Entity, With<Moon>>`) and a `TransformHelper`,
call `compute_global_transform`, and take `.translation()` of the `Ok` value.
Remember to import the helper.

</details>

Further reading: [`TransformHelper` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/transform/helper/struct.TransformHelper.html).

## transforms6: The Asteroid Catcher

Grand finale. A stray asteroid has drifted up to one of the planets, and the
clockmaker wants it mounted there, plus a flag on a spot she has marked in
mid-air. Both must end up exactly where they are meant to be, although the
planet sits on a turning arm and is twice the normal size.

As soon as something is a child, its `Transform` is read in the parent's space.
Hang a world position under a parent unchanged and the thing jumps. You have
to convert from world space to the parent's local space first:

```rust
// A whole transform: "what local Transform under `parent` looks like `child`?"
let local: Transform = child_global.reparented_to(&parent_global);
// A single point: undo the parent's transform.
let local: Vec3 = parent_global.affine().inverse().transform_point3(world_point);
```

Bevy also has `set_parent_in_place`, which does the first conversion for you,
but it trusts the stored `GlobalTransform`s. These orders can arrive right
after the arm has moved, so use fresh values from `TransformHelper`.

> **Your task.** Write `catch_asteroid` and `plant_flag`.

Open [`exercises/20_transforms/transforms6.rs`](../../../exercises/20_transforms/transforms6.rs), and check it with:

```console
$ bevy-rustling run transforms6
```

<details>
<summary>Hint</summary>

Both systems start by asking `helper.compute_global_transform(..)` for fresh values.
For the asteroid, call `reparented_to` on its global transform with the planet's,
then `insert` the resulting `Transform` together with `ChildOf(planet)`. For the
flag, convert the site with the inverse of the planet's affine, and spawn
`(Flag, Transform::from_translation(..), ChildOf(..))`.

</details>

Further reading: [`GlobalTransform` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/transform/components/struct.GlobalTransform.html).

---

Next: [Math, Shapes, Curves, Color](21-math.md)
