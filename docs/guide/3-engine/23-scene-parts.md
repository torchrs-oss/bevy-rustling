<!-- Written by tools/gen_guide.py from exercises/23_scene_parts. Change the exercises, not this file. -->

# Cameras, Meshes, Sprites, Visibility

Describe cameras, meshes, sprites and lights as data on entities, and control what is visible.

Welcome backstage at the Grand Rustling Theatre. Before a play can be drawn, it has
to be described: who looks at it, from where, what is on stage and what is hidden.
In Bevy all of that is plain data on entities. You will set up cameras and their
projections, turn pixels into places, work the curtain, build meshes, hang sprites
and light the star.

There is no renderer in this course, so your work is checked by the numbers and by
Bevy's own visibility systems. To SEE these parts in action (with materials, which
belong to the renderer), run the official examples, which open a window:
<https://github.com/bevyengine/bevy/tree/v0.20.1/examples> (2d/, 3d/ and camera/).

![Left, a camera's view between its near and far planes: two things inside it are seen, one above and one beyond it are not. Right, a tree of entities with the Visibility you set and the InheritedVisibility Bevy computes.](../../images/guide/23_scene_parts.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## scene_parts1: The Best Seat in the House

The Grand Rustling Theatre has hired you to stage its new play. Its first
rule is about the audience: whatever the shape of their window, they must see
the WHOLE stage, and nothing may look stretched. Tonight they can hardly see
the actors at all: every one of them is a speck.

A camera is an ordinary entity. `Camera2d` (or `Camera3d`) requires `Camera`,
`Transform` and `Projection`. The transform says where the camera is, and the
`Projection` says how much of the world fits into the picture:

* `Projection::Perspective(..)`: far things look smaller (default in 3D)
* `Projection::Orthographic(..)`: distance does not matter (default in 2D)

For the orthographic one, `scaling_mode` picks the visible area in world units:

| `ScalingMode`                      | what you see                              |
|------------------------------------|-------------------------------------------|
| `WindowSize`                       | 1 unit per pixel (the default)            |
| `Fixed { width, height }`          | exactly this area, stretched to fit       |
| `FixedVertical { viewport_height }`| this height; the width follows the window |
| `AutoMin { min_width, min_height }`| at least this area, not stretched         |
| `AutoMax { max_width, max_height }`| at most this area, not stretched          |

To change one field and keep the good 2D defaults for the rest, start from
`..OrthographicProjection::default_2d()`.

> **Your task.** Give the camera a projection that obeys the first rule.

Open [`exercises/23_scene_parts/scene_parts1.rs`](../../../exercises/23_scene_parts/scene_parts1.rs), and check it with:

```console
$ bevy-rustling run scene_parts1
```

<details>
<summary>Hint</summary>

Rule out the modes one by one: which ones can stretch the picture, and which ones
can cut off part of the stage in a very wide or very tall window? The camera is
spawned as a tuple: `Camera2d` plus a `Projection::Orthographic(..)`. Take
everything you do not care about from `default_2d()`; the 3D defaults clip away
whatever is in front of the camera's z.

</details>

Further reading: [`examples/camera/projection_zoom.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/camera/projection_zoom.rs).

## scene_parts2: Follow the Pointer

The follow spot is a circle of light that chases the actors. Its operator
points at the picture with a mouse, and the light should land there. Instead it
swings off into the wings, because two coordinate systems are being mixed up:

* The pointer is in VIEWPORT coordinates: pixels, (0, 0) in the top left corner,
  y grows DOWNWARDS. `window.cursor_position()` returns it as an `Option<Vec2>`
  (`None` while the pointer is outside the window).
* The light is in WORLD coordinates: units, y grows UPWARDS, and what a pixel
  means depends on where the camera is, how it is turned and how far it is zoomed.

The camera knows how to translate, given its own `GlobalTransform`:

```rust
camera.world_to_viewport(camera_transform, world_point)?    // Vec3 -> Vec2
camera.viewport_to_world_2d(camera_transform, pixel)?       // Vec2 -> Vec2
camera.viewport_to_world(camera_transform, pixel)?          // Vec2 -> a 3D ray
```

They return a `Result`, since a camera that has not drawn anything yet cannot
know the answer. A system may return Bevy's `Result` too, so `?` works in it.

A `Window` is just a component on an entity, and the main one carries the marker
`PrimaryWindow`. That is why this puzzle can run without a screen.

> **Your task.** Put the light where the operator points.

Open [`exercises/23_scene_parts/scene_parts2.rs`](../../../exercises/23_scene_parts/scene_parts2.rs), and check it with:

```console
$ bevy-rustling run scene_parts2
```

<details>
<summary>Hint</summary>

You need the direction "viewport to world", in its 2D version. It takes the camera's
`GlobalTransform` and the pointer, and returns a `Result<Vec2, _>`: put a `?` behind
it. Do not try to do the arithmetic yourself, the tests move and zoom the camera.

</details>

Further reading: [`examples/2d/2d_viewport_to_world.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/2d_viewport_to_world.rs).

## scene_parts3: Curtain!

The curtain should hide the whole act, and bring it back exactly as it was. The
stagehand flips every prop by hand: he forgets the cast and reveals the trapdoor.

Visibility flows down the hierarchy, just like transforms do. You set
`Visibility`, and Bevy computes `InheritedVisibility` from it in `PostUpdate`:

* `Visibility::Inherited` (the default): do as my parent does; a root is visible
* `Visibility::Hidden`: hidden, whatever the parent does
* `Visibility::Visible`: visible, EVEN IF the parent is hidden

So hiding a group takes one change, at the top. Everyone below keeps their own
setting for when the group comes back.

The chain must not have gaps: below an entity without any `Visibility`, children
behave like roots. Things that can be drawn (`Sprite`, `Mesh3d`, ..) bring the
component along, but to a plain grouping entity you must add it.

> **Your task.** Work the curtain with one change, and make the script come true:
>
>   1. Curtain closed: everything in the act is hidden, however deep it is nested.
>   2. ... except the ghost, who glows right through the curtain.
>   3. Curtain open: every prop is back to its own setting. The trapdoor is secret.

Open [`exercises/23_scene_parts/scene_parts3.rs`](../../../exercises/23_scene_parts/scene_parts3.rs), and check it with:

```console
$ bevy-rustling run scene_parts3
```

<details>
<summary>Hint</summary>

In `build_act`: which entity between the act and the king has no `Visibility`? And
which of the three settings ignores a hidden parent? In `work_the_curtain`, query
`&mut Visibility` with `With<Act>`, and switch between `Hidden` and `Inherited`.

</details>

Further reading: [`Visibility` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/camera/visibility/enum.Visibility.html).

## scene_parts4: Four Corners and a Hammer

The carpenter built a flat: a rectangular wall of scenery. The audience sees
nothing at all. From backstage, half of it is clearly visible.

A `Mesh` is a bag of numbers. There is a list of VERTICES, with one value per
vertex for each attribute (position, normal, texture coordinate, ..), and a list
of INDICES into it. In a `TriangleList`, every three indices make a triangle.

The order of the three matters. Seen from its front, a triangle runs
COUNTER-CLOCKWISE. Its back is normally not drawn at all:

```text
    2                  2
    | \                | \
    0 - 1              0 - 1
  [0, 1, 2]          [0, 2, 1]
  faces you          faces away from you
```

NORMALS say which way the surface faces, for lighting. Without them a lit mesh
has no shading. Bevy can work them out from the triangles, once those exist:
`mesh.with_computed_normals()`.

For common shapes you need none of this: primitives can become meshes, and
a mesh can be moved: `Mesh::from(Sphere::new(1.0)).translated_by(Vec3::Y * 3.0)`.

> **Your task.** Finish the flat, then build a podium that stands ON the floor.

Open [`exercises/23_scene_parts/scene_parts4.rs`](../../../exercises/23_scene_parts/scene_parts4.rs), and check it with:

```console
$ bevy-rustling run scene_parts4
```

<details>
<summary>Hint</summary>

Put your finger on corner 0 of the drawing and trace a triangle counter-clockwise;
then do the same for the corners that are left over. Six indices in total. Normals
are computed from the triangles, so ask for them after inserting the indices. For
the podium, look at `Cuboid::from_size` and `translated_by`: how far is it from the
middle of a block to its bottom?

</details>

Further reading: [`examples/3d/generate_custom_mesh.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/generate_custom_mesh.rs).

## scene_parts5: Cardboard and Paint

Tonight: Jack and the Beanstalk, in cardboard. The beanstalk grows into the
cellar, and when the giant turns around, his speech bubble is mirrored too.

A `Sprite` is a flat picture. How it is drawn is decided by its own fields:

* `image`: a `Handle<Image>`, and `color`: a tint for it
* `custom_size`: `Some(size)` in world units, or `None` for the size of the image
* `flip_x`, `flip_y`: mirror the picture

There is also `Anchor`, a separate component. It says which point of the picture
sits at the entity's `Transform`. The default is `Anchor::CENTER`. With
`Anchor::TOP_LEFT`, say, the picture hangs to the right of and below that point.

These change the picture ONLY. The `Transform` also applies to every child.

> **Your task.** Root the beanstalk to the floor, and turn the giant's picture
> around without mirroring what is attached to him.

Open [`exercises/23_scene_parts/scene_parts5.rs`](../../../exercises/23_scene_parts/scene_parts5.rs), and check it with:

```console
$ bevy-rustling run scene_parts5
```

<details>
<summary>Hint</summary>

`Anchor` has constants such as `Anchor::CENTER` and `Anchor::TOP_LEFT`; one of them
names the middle of the bottom edge. Add it to the beanstalk's tuple. The giant's
picture is mirrored by a `bool` field of `Sprite`, so his query needs `&mut Sprite`
and can read his `Transform` immutably. `Single::into_inner` helps to split a tuple.

</details>

Further reading: [`examples/2d/sprite_flipping.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/sprite_flipping.rs).

## scene_parts6: Opening Night

Everything comes together: a stage, a star, a spotlight and two cameras. The
audience gets one picture, the stage manager another. On the floor under the
star there is a strip of tape, so she knows where to stand. The stage manager
must see it, and the audience must not.

`Visibility` cannot do that: it hides a thing from everybody. `RenderLayers`
can. A camera draws an entity only if they have at least ONE layer in common:

```rust
RenderLayers::layer(3)             // on layer 3 only
RenderLayers::from_layers(&[0, 3]) // on both
// no `RenderLayers` component:       layer 0
```

Lights are components as well. A `SpotLight` shines along its transform's forward
direction, so you aim it with `looking_at`, like a camera. Its cone is
`outer_angle` wide, in radians, measured from the MIDDLE of the beam to its edge:

```text
  lamp *--------------- distance ---------------+ target
         `--.  ) outer_angle                    |
               `--.                             | radius
                    `---.                       |
                          `---------------------+
```

(A `PointLight` shines in all directions; a `DirectionalLight` is a sun.)

> **Your task.** Write `set_the_stage` according to the prompt book below.

Open [`exercises/23_scene_parts/scene_parts6.rs`](../../../exercises/23_scene_parts/scene_parts6.rs), and check it with:

```console
$ bevy-rustling run scene_parts6
```

<details>
<summary>Hint</summary>

Work through the prompt book one test at a time. Every mesh is
`Mesh3d(meshes.add(..some primitive..))` plus a `Transform`. The cone is a right
triangle: tan(angle) = radius / distance, and `f32` has an `atan` method. The stage
manager needs `RenderLayers` with BOTH layers, because adding the component replaces
the default layer 0. When looking straight down, "up" cannot be `Vec3::Y`: pass the
direction that should be at the top of the picture.

</details>

Further reading: [`examples/3d/split_screen.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/split_screen.rs), [`examples/3d/spotlight.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/spotlight.rs).

---

Next: [UI, Widgets, Picking](24-ui.md)
