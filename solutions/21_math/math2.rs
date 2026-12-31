//! math2 -- "Spin Doctor"
//!
//! The house trick-shot artist wants three practice lines fanned out from her
//! aim, and balls that visibly ROLL as they travel. Right now the fan is shut
//! and the balls spin flat on the cloth like dropped coins.
//!
//! A rotation is a value you multiply onto a vector or direction. In 2D it is a
//! `Rot2`; in 3D it is a `Quat`. Positive angles turn counter-clockwise.
//!
//!     let turned: Dir2 = Rot2::degrees(90.0) * Dir2::X;   // now points along Y
//!     let q = Quat::from_axis_angle(axis, radians);       // `axis`: unit Vec3
//!     let both = second * first;                          // read right to left
//!
//! The table is the XY plane and Z points up. A ball rolling with velocity `v`
//! turns about the flat axis `Vec3::Z.cross(v)` (normalised), by
//! `distance / radius` radians. Each new turn is made in the TABLE's frame, on
//! top of however the ball is already turned.
//!
//! Your mission: open the fan, and make `roll` roll.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/math/struct.Rot2.html

use bevy::prelude::*;

#[derive(Component)]
struct Ball {
    radius: f32,
}

#[derive(Component)]
struct Velocity(Vec2);

/// Seconds that pass in one step of the table.
#[derive(Resource)]
struct Step(f32);

/// Three practice lines: `spread` degrees counter-clockwise of `aim`,
/// `aim` itself, then `spread` degrees clockwise of it.
fn fan(aim: Dir2, spread: f32) -> [Dir2; 3] {
    // TODO: turn the outer two lines.
    [
        Rot2::degrees(spread) * aim,
        aim,
        Rot2::degrees(-spread) * aim,
    ]
}

fn roll(step: Res<Step>, mut balls: Query<(&Ball, &Velocity, &mut Transform)>) {
    for (ball, velocity, mut transform) in &mut balls {
        let angle = velocity.0.length() * step.0 / ball.radius;
        // TODO: this is a coin spinning about Z, and it forgets earlier turns.
        // Roll the ball the way it is travelling. A resting ball stays put.
        if let Some(axis) = Vec3::Z.cross(velocity.0.extend(0.0)).try_normalize() {
            transform.rotation = Quat::from_axis_angle(axis, angle) * transform.rotation;
        }
    }
}

fn main() {
    println!("practice lines: {:?}", fan(Dir2::Y, 15.0));
    App::new()
        .insert_resource(Step(0.1))
        .add_systems(Update, roll)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn same(a: Dir2, b: Dir2) -> bool {
        close(a.x, b.x) && close(a.y, b.y)
    }

    #[test]
    fn the_fan_opens_both_ways() {
        let [left, middle, right] = fan(Dir2::Y, 30.0);
        let half = 0.5;
        let tall = 0.75_f32.sqrt();
        assert!(close(middle.x, 0.0) && close(middle.y, 1.0), "middle line is {middle:?}");
        assert!(
            close(left.x, -half) && close(left.y, tall),
            "the first line should be 30 degrees counter-clockwise, got {left:?}"
        );
        assert!(
            close(right.x, half) && close(right.y, tall),
            "the last line should be 30 degrees clockwise, got {right:?}"
        );
        let [left, _, right] = fan(Dir2::X, 90.0);
        assert!(same(left, Dir2::Y) && same(right, Dir2::NEG_Y), "a spread of 90 degrees around \
             X should give Y and -Y, got {left:?} and {right:?}");
    }

    fn table(velocity: Vec2) -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(Step(1.0)).add_systems(Update, roll);
        let ball = Ball { radius: 2.0 };
        let id = app
            .world_mut()
            .spawn((ball, Velocity(velocity), Transform::default()))
            .id();
        (app, id)
    }

    /// Where the dot painted on top of the ball is pointing now.
    fn dot(app: &App, ball: Entity) -> Vec3 {
        app.world().get::<Transform>(ball).unwrap().rotation * Vec3::Z
    }

    #[test]
    fn the_top_rolls_to_the_front() {
        // The radius is 2, so travelling twice the angle turns the ball by that angle.
        for (way, angle) in
            [(Vec2::X, FRAC_PI_2), (Vec2::NEG_Y, 0.5), (Vec2::new(0.6, 0.8), 1.0)]
        {
            let (mut app, ball) = table(way * 2.0 * angle);
            app.update();
            let now = dot(&app, ball);
            let expected = Vec3::Z * angle.cos() + way.extend(0.0) * angle.sin();
            assert!(
                now.abs_diff_eq(expected, 1e-4),
                "after rolling {angle} radians towards {way}, the top dot should point to \
                 {expected}, not {now}"
            );
        }
    }

    #[test]
    fn turns_add_up_in_the_table_frame() {
        let (mut app, ball) = table(Vec2::X * 2.0 * FRAC_PI_2);
        app.update();
        // The dot now faces +X. Rolling along Y turns about the X axis,
        // so the dot must stay where it is.
        app.world_mut().get_mut::<Velocity>(ball).unwrap().0 = Vec2::Y * 2.0 * FRAC_PI_2;
        app.update();
        let now = dot(&app, ball);
        assert!(now.abs_diff_eq(Vec3::X, 1e-4), "the dot should still face +X, not {now}");
    }

    #[test]
    fn a_resting_ball_stays_put() {
        let (mut app, ball) = table(Vec2::X * 2.0 * FRAC_PI_2);
        app.update();
        app.world_mut().get_mut::<Velocity>(ball).unwrap().0 = Vec2::ZERO;
        app.update();
        let now = dot(&app, ball);
        assert!(now.abs_diff_eq(Vec3::X, 1e-4), "a ball at rest moved its dot to {now}");
    }
}
