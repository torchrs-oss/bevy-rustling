//! transforms2 -- "Nose First"
//!
//! The orrery has two new toys: a little brass comet that should fly in a tidy
//! square, and a tiny telescope that should keep watching the planet. The comet
//! ignores its own steering, and the telescope stares at the wall.
//!
//! A rotation gives an entity its own idea of "ahead". In Bevy the nose of a
//! `Transform` points along its local -Z axis, and `transform.forward()` tells you
//! where that is in the surrounding space. It returns a `Dir3` (a vector of length
//! 1), so `transform.forward() * 3.0` is a step of length 3. There are also
//! `back()`, `right()`, `left()`, `up()` and `down()`.
//!
//! The opposite question, "which rotation makes me face that point?", is answered
//! by `looking_at`, which builds a turned copy, and `look_at`, which turns an
//! existing transform. Both want the target point and a rough "up" direction,
//! usually `Vec3::Y`.
//!
//! Your mission: make the comet follow its nose, and aim the telescope.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/3d_rotation.rs

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Distance the comet flies each frame.
const SPEED: f32 = 2.0;

#[derive(Component)]
struct Comet;

#[derive(Component)]
struct Telescope;

#[derive(Component)]
struct Planet;

/// Each frame: a quarter turn to the left, then one step ahead.
fn fly_comet(mut comet: Single<&mut Transform, With<Comet>>) {
    comet.rotate_y(FRAC_PI_2);
    // TODO: the step is only right while the nose points along -Z. Fly `SPEED`
    // units towards wherever the nose points now.
    comet.translation.z -= SPEED;
}

fn aim_telescope(
    mut telescope: Single<&mut Transform, (With<Telescope>, Without<Planet>)>,
    planet: Single<&Transform, With<Planet>>,
) {
    // TODO: turn the telescope so that its nose points at the planet. It must
    // stay where it is.
}

fn main() {
    App::new()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Comet, Transform::default()));
            commands.spawn((Telescope, Transform::from_xyz(0.0, 1.0, 5.0)));
            commands.spawn((Planet, Transform::from_xyz(8.0, 0.0, 0.0)));
        })
        .add_systems(Update, (fly_comet, aim_telescope))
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

    #[test]
    fn the_comet_flies_a_square() {
        let mut app = App::new();
        app.add_systems(Update, fly_comet);
        let comet = app
            .world_mut()
            .spawn((Comet, Transform::from_xyz(10.0, 0.0, 10.0)))
            .id();

        let corners = [(8.0, 10.0), (8.0, 12.0), (10.0, 12.0), (10.0, 10.0)];
        for (frame, (x, z)) in corners.into_iter().enumerate() {
            app.update();
            let position = app.world().get::<Transform>(comet).unwrap().translation;
            let what = format!("comet after frame {}", frame + 1);
            assert_close(position, Vec3::new(x, 0.0, z), &what);
        }

        // Nudge the comet to a new heading: it must still follow its nose.
        let mut transform = app.world_mut().get_mut::<Transform>(comet).unwrap();
        transform.rotation = Quat::from_rotation_y(0.5);
        app.update();
        let position = app.world().get::<Transform>(comet).unwrap().translation;
        let nose = Quat::from_rotation_y(0.5 + FRAC_PI_2) * Vec3::NEG_Z;
        let expected = Vec3::new(10.0, 0.0, 10.0) + nose * SPEED;
        assert_close(position, expected, "comet after being nudged to a new heading");
    }

    #[test]
    fn the_telescope_follows_the_planet() {
        let mut app = App::new();
        app.add_systems(Update, aim_telescope);
        let stand = Vec3::new(1.0, 2.0, 3.0);
        let telescope = app
            .world_mut()
            .spawn((Telescope, Transform::from_translation(stand)))
            .id();
        let planet = app.world_mut().spawn((Planet, Transform::default())).id();

        for spot in [Vec3::new(8.0, 0.0, 0.0), Vec3::new(-4.0, 6.0, 9.0)] {
            app.world_mut().get_mut::<Transform>(planet).unwrap().translation = spot;
            app.update();

            let transform = *app.world().get::<Transform>(telescope).unwrap();
            assert_close(transform.translation, stand, "the telescope must not move");
            assert_close(
                *transform.forward(),
                (spot - stand).normalize(),
                "direction the telescope's nose points",
            );
        }
    }
}
