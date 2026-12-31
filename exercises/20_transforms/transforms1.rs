//! transforms1 -- "Winding Up the Orrery"
//!
//! A clockmaker has asked you to restore her orrery, a brass model of the solar
//! system. The sun and the planet are still lying in a heap in the middle of the
//! table, and the sun's spring is broken: it clicks, but never gets any further.
//!
//! Where a thing is, which way it is turned and how big it is all live in one
//! component, `Transform`, with three public fields:
//!
//! ```ignore
//! Transform {
//!     translation: Vec3, // position
//!     rotation: Quat,    // orientation
//!     scale: Vec3,       // size factor on each axis (1.0 = normal)
//! }
//! ```
//!
//! Start from `Transform::from_xyz(x, y, z)` or `Transform::default()` and adjust
//! with builders such as `.with_scale(Vec3::splat(2.0))`. To change one later,
//! assign a field, or call a method such as `rotate_y(radians)`, which turns it
//! a bit further from wherever it already is.
//!
//! Your mission: set up the two bodies and get the sun spinning.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/transform.rs

use bevy::prelude::*;

/// How far the sun turns around the Y axis each frame, in radians.
const SPIN: f32 = 0.25;

#[derive(Component)]
struct Sun;

#[derive(Component)]
struct Planet;

fn build_orrery(mut commands: Commands) {
    // TODO: the sun stays in the middle of the table, but it should be three
    // times its normal size in every direction.
    commands.spawn((Sun, Transform::default()));
    // TODO: the planet belongs 8 units along the +X axis, at half its normal size.
    commands.spawn((Planet, Transform::default()));
}

fn spin_sun(mut sun: Single<&mut Transform, With<Sun>>) {
    // TODO: every frame the sun should turn `SPIN` radians further.
    sun.rotation = Quat::from_rotation_y(SPIN);
}

fn main() {
    App::new()
        .add_systems(Startup, build_orrery)
        .add_systems(Update, spin_sun)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: Vec3, expected: Vec3, what: &str) {
        assert!(
            actual.abs_diff_eq(expected, 1e-4),
            "{what}: expected {expected}, got {actual}"
        );
    }

    fn orrery() -> App {
        let mut app = App::new();
        app.add_systems(Startup, build_orrery)
            .add_systems(Update, spin_sun);
        app
    }

    fn transform_of<M: Component>(app: &mut App) -> Transform {
        let world = app.world_mut();
        let mut query = world.query_filtered::<&Transform, With<M>>();
        *query.single(world).expect("there should be exactly one")
    }

    #[test]
    fn the_bodies_are_in_place() {
        let mut app = orrery();
        app.update();

        let sun = transform_of::<Sun>(&mut app);
        assert_close(sun.translation, Vec3::ZERO, "position of the sun");
        assert_close(sun.scale, Vec3::splat(3.0), "scale of the sun");

        let planet = transform_of::<Planet>(&mut app);
        assert_close(planet.translation, Vec3::new(8.0, 0.0, 0.0), "position of the planet");
        assert_close(planet.scale, Vec3::splat(0.5), "scale of the planet");
    }

    #[test]
    fn the_sun_keeps_turning() {
        let mut app = orrery();
        for frame in 1..=4 {
            app.update();
            let sun = transform_of::<Sun>(&mut app);
            let expected = Quat::from_rotation_y(SPIN * frame as f32);
            assert!(
                sun.rotation.abs_diff_eq(expected, 1e-4),
                "after {frame} frames the sun should have turned {} radians, but its \
                 rotation is {:?}",
                SPIN * frame as f32,
                sun.rotation
            );
        }

        // Someone turns the sun by hand: the spring carries on from there.
        let world = app.world_mut();
        let mut suns = world.query_filtered::<&mut Transform, With<Sun>>();
        suns.single_mut(world).unwrap().rotation = Quat::from_rotation_y(2.0);
        app.update();
        let sun = transform_of::<Sun>(&mut app);
        assert!(
            sun.rotation.abs_diff_eq(Quat::from_rotation_y(2.0 + SPIN), 1e-4),
            "the sun should turn `SPIN` further from wherever it already is, got {:?}",
            sun.rotation
        );
    }
}
