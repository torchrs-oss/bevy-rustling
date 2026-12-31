//! math1 -- "Off the Cushion"
//!
//! Welcome to the billiards hall. Today the cue ball has a mind of its own:
//! long shots leave like cannonballs, and every cushion sends it straight back
//! the way it came.
//!
//! Positions and velocities on the table are `Vec2`s. A `Dir2` is a `Vec2` that
//! is guaranteed to have length 1: a direction with no "how far" in it.
//!
//!     let step: Vec2 = b - a;              // direction AND distance
//!     let aim = Dir2::new(step);           // Err if `step` has no direction
//!     let push: Vec2 = Dir2::X * 3.0;      // direction * speed
//!     let along = step.dot(*Dir2::X);      // how much of `step` points along X
//!     let mirrored = step.reflect(*Dir2::Y); // flip the part along the normal
//!
//! A cushion's `normal` is the direction it faces: out into the table.
//!
//! Your mission: fix `shot_velocity` and `bounce`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/math/struct.Dir2.html

use bevy::prelude::*;

/// Half the width and half the height of the table. (0, 0) is the middle.
const HALF_TABLE: Vec2 = Vec2::new(10.0, 5.0);

#[derive(Component)]
struct Position(Vec2);

#[derive(Component)]
struct Velocity(Vec2);

/// The velocity of a shot from `cue` towards `target`.
/// Every shot with the same `speed` is equally fast, however far the target is.
/// If the target is on top of the cue ball there is no shot: `None`.
fn shot_velocity(cue: Vec2, target: Vec2, speed: f32) -> Option<Vec2> {
    // TODO: aim at the target, then apply the speed.
    Dir2::new(target - cue).ok().map(|aim| aim * speed)
}

/// The velocity after touching a cushion that faces `normal`.
/// Only a ball moving INTO the cushion bounces; one already leaving is left be.
fn bounce(velocity: Vec2, normal: Dir2) -> Vec2 {
    // TODO: mirror the velocity in the cushion, when it should be mirrored.
    if velocity.dot(*normal) < 0.0 {
        velocity.reflect(*normal)
    } else {
        velocity
    }
}

fn cushions(mut balls: Query<(&Position, &mut Velocity)>) {
    for (position, mut velocity) in &mut balls {
        let p = position.0;
        if p.x >= HALF_TABLE.x {
            velocity.0 = bounce(velocity.0, Dir2::NEG_X);
        }
        if p.x <= -HALF_TABLE.x {
            velocity.0 = bounce(velocity.0, Dir2::X);
        }
        if p.y >= HALF_TABLE.y {
            velocity.0 = bounce(velocity.0, Dir2::NEG_Y);
        }
        if p.y <= -HALF_TABLE.y {
            velocity.0 = bounce(velocity.0, Dir2::Y);
        }
    }
}

fn main() {
    let shot = shot_velocity(Vec2::ZERO, Vec2::new(3.0, 4.0), 10.0);
    println!("the cue ball leaves at {shot:?}");
    App::new().add_systems(Update, cushions).run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn same(a: Vec2, b: Vec2) -> bool {
        close(a.x, b.x) && close(a.y, b.y)
    }

    #[test]
    fn distance_does_not_change_speed() {
        let near = shot_velocity(Vec2::new(1.0, 1.0), Vec2::new(4.0, 5.0), 10.0).unwrap();
        assert!(same(near, Vec2::new(6.0, 8.0)), "near shot left at {near}, expected [6, 8]");
        let far = shot_velocity(Vec2::ZERO, Vec2::new(-9.0, 0.0), 2.0).unwrap();
        assert!(same(far, Vec2::new(-2.0, 0.0)), "far shot left at {far}, expected [-2, 0]");
    }

    #[test]
    fn no_direction_no_shot() {
        let spot = Vec2::new(2.0, 3.0);
        assert_eq!(shot_velocity(spot, spot, 10.0), None, "there is nothing to aim at");
    }

    #[test]
    fn a_cushion_mirrors_the_ball() {
        let out = bounce(Vec2::new(3.0, 4.0), Dir2::NEG_X);
        assert!(same(out, Vec2::new(-3.0, 4.0)), "off the right cushion: got {out}");
        // The slanted jaw of a corner pocket.
        let jaw = Dir2::from_xy(-0.6, -0.8).unwrap();
        let out = bounce(Vec2::new(5.0, 0.0), jaw);
        assert!(same(out, Vec2::new(1.4, -4.8)), "off the slanted jaw: got {out}");
    }

    #[test]
    fn a_ball_that_is_leaving_does_not_bounce_again() {
        let leaving = Vec2::new(-3.0, 4.0);
        let out = bounce(leaving, Dir2::NEG_X);
        assert!(same(out, leaving), "it was already leaving, but now moves at {out}");
    }

    #[test]
    fn the_table_keeps_the_ball() {
        let mut app = App::new();
        app.add_systems(Update, cushions);
        let ball = app
            .world_mut()
            .spawn((Position(Vec2::new(10.1, -5.1)), Velocity(Vec2::new(2.0, -1.0))))
            .id();
        app.update();
        app.update(); // still past the cushion: it must not turn round again
        let v = app.world().get::<Velocity>(ball).unwrap().0;
        assert!(same(v, Vec2::new(-2.0, 1.0)), "corner bounce gave {v}, expected [-2, 1]");
    }
}
