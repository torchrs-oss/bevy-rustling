<!-- Written by tools/gen_guide.py from exercises/21_math. Change the exercises, not this file. -->

# Math, Shapes, Curves, Color

Use Bevy's vectors, rotations, shapes, ray casts, easing curves and colour spaces.

The billiards hall is falling apart: balls ignore cushions, the referee is
blind and the scoreboard is dark. Fix it with vectors and directions,
rotations, shapes and their measurements, bounding circles, ray casts,
easing curves and colour mixing. Nothing is drawn: it is all numbers.

![Left, a billiard ball hits a cushion and its velocity is mirrored along the cushion's normal. Right, the QuadraticIn easing curve from SOFT to HARD, flat at first and steep at the end.](../../images/guide/21_math.svg)

Run the commands below from the course folder. [Start here](../0-course/01-start-here.md) shows how to install `bevy-rustling`.

## math1: Off the Cushion

Welcome to the billiards hall. Today the cue ball has a mind of its own:
long shots leave like cannonballs, and every cushion sends it straight back
the way it came.

Positions and velocities on the table are `Vec2`s. A `Dir2` is a `Vec2` that
is guaranteed to have length 1: a direction with no "how far" in it.

```rust
let step: Vec2 = b - a;              // direction AND distance
let aim = Dir2::new(step);           // Err if `step` has no direction
let push: Vec2 = Dir2::X * 3.0;      // direction * speed
let along = step.dot(*Dir2::X);      // how much of `step` points along X
let mirrored = step.reflect(*Dir2::Y); // flip the part along the normal
```

A cushion's `normal` is the direction it faces: out into the table.

> **Your task.** Fix `shot_velocity` and `bounce`.

Open [`exercises/21_math/math1.rs`](../../../exercises/21_math/math1.rs), and check it with:

```console
$ bevy-rustling run math1
```

<details>
<summary>Hint</summary>

`Dir2::new(target - cue)` gives a `Result`; `.ok()` turns it into an `Option`,
and a `Dir2` times the speed is the velocity. In `bounce`, the ball is heading
into the cushion when `velocity.dot(*normal)` is negative; `reflect` does the rest.

</details>

Further reading: [`Dir2` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/math/struct.Dir2.html).

## math2: Spin Doctor

The house trick-shot artist wants three practice lines fanned out from her
aim, and balls that visibly ROLL as they travel. Right now the fan is shut
and the balls spin flat on the cloth like dropped coins.

A rotation is a value you multiply onto a vector or direction. In 2D it is a
`Rot2`; in 3D it is a `Quat`. Positive angles turn counter-clockwise.

```rust
let turned: Dir2 = Rot2::degrees(90.0) * Dir2::X;   // now points along Y
let q = Quat::from_axis_angle(axis, radians);       // `axis`: unit Vec3
let both = second * first;                          // read right to left
```

The table is the XY plane and Z points up. A ball rolling with velocity `v`
turns about the flat axis `Vec3::Z.cross(v)` (normalised), by
`distance / radius` radians. Each new turn is made in the TABLE's frame, on
top of however the ball is already turned.

> **Your task.** Open the fan, and make `roll` roll.

Open [`exercises/21_math/math2.rs`](../../../exercises/21_math/math2.rs), and check it with:

```console
$ bevy-rustling run math2
```

<details>
<summary>Hint</summary>

`Rot2::degrees(angle) * aim` turns a `Dir2`; a negative angle turns clockwise.
For the ball: `velocity.0.extend(0.0)` makes a `Vec3`, `try_normalize` copes with
a resting ball, and the new turn goes on the LEFT:
`Quat::from_axis_angle(..) * transform.rotation`.

</details>

Further reading: [`Rot2` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/math/struct.Rot2.html).

## math3: Measure Twice

The hall is re-covering its famous OVAL tables and needs numbers: how much
cloth, how much cushion rail, and how crowded the table is. The order form is
blank, and the ball workshop has been turning out monsters.

Bevy has plain geometric shapes: `Rectangle`, `Circle`, `Ellipse` (an oval), ...
They have a size but no position, and they are not components, so wrap them
in your own. The `Measured2d` trait (in the prelude) measures them:

```rust
let mat = Rectangle::new(4.0, 2.0); // full width, full height
let coin = Circle::new(1.0);        // the RADIUS
mat.area();      // 8.0
mat.perimeter(); // 12.0
```

No school formula gives the perimeter of an ellipse. Luckily, you need not know
what is inside a shape in order to measure it.

> **Your task.** Fix `ball_shape`, then fill in the `survey`.

Open [`exercises/21_math/math3.rs`](../../../exercises/21_math/math3.rs), and check it with:

```console
$ bevy-rustling run math3
```

<details>
<summary>Hint</summary>

`Circle::new` wants a radius. In `survey`, call `area()` and `perimeter()` on
`felt.0`, and add up `ball.0.area()` over the query with `.iter().map(..).sum()`.

</details>

Further reading: [`Measured2d` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/shape/trait.Measured2d.html).

## math4: Kiss and Drop

The referee has gone home and the automatic one is hopeless: it misses balls
that are plainly touching, and as soon as there is a pocket on the table, it
declares every single ball potted.

A `Circle` is only a size. A `BoundingCircle` is a circle put somewhere, and an
`Aabb2d` is a box put somewhere. Any two of them can be tested for contact:

```rust
let ball = BoundingCircle::new(Vec2::ZERO, 1.0);         // centre, radius
let other = BoundingCircle::new(Vec2::new(1.5, 0.0), 1.0);
ball.intersects(&other); // true: they touch or overlap
let slab = Aabb2d::new(Vec2::new(0.0, 4.0), Vec2::new(5.0, 2.0)); // centre, HALF size
ball.intersects(&slab);  // false: the slab starts at y = 2
```

(`intersects` comes from the `IntersectsVolume` trait, in the prelude.)

> **Your task.** Two balls kiss when their circles meet. The pockets of this table
> are greedy rectangular slots: a ball drops as soon as any part of it touches one.

Open [`exercises/21_math/math4.rs`](../../../exercises/21_math/math4.rs), and check it with:

```console
$ bevy-rustling run math4
```

<details>
<summary>Hint</summary>

Each `BoundingCircle::new(centre, radius)` needs the right radius. For a kiss
both balls keep theirs. For a pot, make an `Aabb2d` for the pocket (it wants the
centre and HALF the size) and a circle for the ball, and see whether they intersect.

</details>

Further reading: [`examples/math/bounding_2d.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/math/bounding_2d.rs).

## math5: Line of Sight

The aiming laser lies. It reports a clear path when the cue ball is about to
clip something, and sometimes it names a ball hiding behind another one.

A `RayCast2d` shoots a thin line from a point, along a `Dir2`, up to a
maximum length, and says how far away a shape is first met:

```rust
let ray = RayCast2d::new(Vec2::ZERO, Dir2::X, 50.0);
let ball = BoundingCircle::new(Vec2::new(10.0, 0.0), 1.0);
ray.circle_intersection_at(&ball); // Some(9.0), or None for a miss
```

But the cue ball is not thin. It touches another ball when their CENTRES are
the two radii apart. So cast the centre's path against a target grown by the
cue ball's own radius.

> **Your task.** Report the FIRST ball the cue ball would hit, and how far its
> centre travels to get there.

Open [`exercises/21_math/math5.rs`](../../../exercises/21_math/math5.rs), and check it with:

```console
$ bevy-rustling run math5
```

<details>
<summary>Hint</summary>

Grow the target: its radius is the two balls' radii added. Then use
`filter_map` to collect every hit, and `min_by` with `f32::total_cmp` on the
distances to keep the closest.

</details>

Further reading: [`RayCast2d` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/shape/struct.RayCast2d.html).

## math6: The Power Meter

Hold the button and a meter climbs; let go and you strike. But the meter
sticks at full, so anyone patient gets a maximum shot, and gentle taps are
impossible to judge.

A `Curve` maps a number to a value. `EaseFunction`s are ready-made curves
from 0 to 1, and `EasingCurve` stretches one between two values of yours:

```rust
let c = EasingCurve::new(10.0, 20.0, EaseFunction::CubicOut);
c.sample_clamped(0.5); // input outside 0..=1 is clamped
```

`CurveExt` (prelude) builds new curves from old ones. `ping_pong()` plays a
curve forwards then backwards, `forever()` loops it. Both return a `Result`,
because they need a finite domain. A finished curve can be passed around like
any value: a function that makes one returns `impl Curve<f32>`.

> **Your task.** * the meter rises 0 to 1 in one second, falls back to 0 in the next, and
>   repeats for as long as the button is held;
> * the strike runs from `SOFT` to `HARD` along a `QuadraticIn` ease, so there
>   is fine control at the gentle end.

Open [`exercises/21_math/math6.rs`](../../../exercises/21_math/math6.rs), and check it with:

```console
$ bevy-rustling run math6
```

<details>
<summary>Hint</summary>

Start from `EaseFunction::Linear`, call `.ping_pong()`, then `.forever()`
and unwrap both. For the strike, return an `EasingCurve::new(SOFT, HARD, ..)`.
You only build the curves: the tests and `main` do the sampling.

</details>

Further reading: [`examples/animation/easing_functions.rs`](https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/easing_functions.rs).

## math7: The Scoreboard

Final night of the Red v. Blue tournament. Over the table hangs a lamp that
should glow in a blend of the team colours, leaning towards whoever has
scored more, and a "POINT!" banner that should flicker out. Both are dead.

A `Color` remembers which colour space it is in. Blending raw sRGB numbers
looks muddy; `Oklaba` is built so that halfway LOOKS halfway:

```rust
let a = Oklaba::from(Color::WHITE);        // convert into a space
let b = Oklaba::from(Color::BLACK);
let grey: Color = a.mix(&b, 0.25).into();  // a quarter of the way to b
let ghost = grey.with_alpha(0.5);          // same colour, see-through
```

Your mission, in `update_scoreboard`:
* lamp: an Oklab mix from `RED` to `BLUE`, by Blue's share of all points
  (an even mix while the score is 0-0);
* banner: keeps its colour, with alpha going from 1 to 0 over `FADE_SECONDS`
  along `EaseFunction::BounceOut` (it flickers), then staying at 0.

> **Your task.** Make the tests in the file pass, following the rules above.

Open [`exercises/21_math/math7.rs`](../../../exercises/21_math/math7.rs), and check it with:

```console
$ bevy-rustling run math7
```

<details>
<summary>Hint</summary>

Blue's share is `blue / (red + blue)` as `f32`; watch out for 0-0. Convert both
team colours with `Oklaba::from` before `mix`, and `.into()` the result. For the
banner, sample an `EasingCurve` from 1.0 to 0.0 at `age / FADE_SECONDS` and pass
it to `set_alpha`.

</details>

Further reading: [`color` in the Bevy API](https://docs.rs/bevy/0.20.1/bevy/color/index.html).

---

Next: [Assets](22-assets.md)
