//! transforms5 -- "The Impatient Astronomer"
//!
//! The clockmaker's apprentice wants to know where the moon is *immediately*
//! after the arm has turned, still in `Update`, because other gears depend on the
//! answer. Waiting for `PostUpdate` is not an option, and the stored
//! `GlobalTransform` is one turn behind.
//!
//! `TransformHelper` is a system parameter that computes a fresh
//! `GlobalTransform` on demand, from the current `Transform`s of an entity and
//! all its ancestors:
//!
//! ```ignore
//! use bevy::transform::helper::TransformHelper;
//!
//! fn system(helper: TransformHelper, /* .. */) {
//!     // A `Result`: the entity may not exist, or lack a `Transform`.
//!     let fresh: Result<GlobalTransform, _> = helper.compute_global_transform(entity);
//! }
//! ```
//!
//! It walks up the whole tree on every call, so use it where you really need the
//! answer now, and the stored component everywhere else. It reads `Transform`, so
//! the same system cannot also write `Transform` through another query.
//!
//! Your mission: give the apprentice an answer that is not out of date.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/transform/helper/struct.TransformHelper.html

use bevy::prelude::*;
use bevy::transform::helper::TransformHelper;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
struct Arm;

#[derive(Component)]
struct Moon;

/// The moon's world position, as last measured.
#[derive(Resource, Default)]
struct Gauge(Vec3);

fn turn_arm(mut arm: Single<&mut Transform, With<Arm>>) {
    arm.rotate_y(FRAC_PI_2);
}

fn read_gauge(
    moon: Single<Entity, With<Moon>>,
    helper: TransformHelper,
    mut gauge: ResMut<Gauge>,
) {
    if let Ok(global) = helper.compute_global_transform(*moon) {
        gauge.0 = global.translation();
    }
}

fn main() {
    App::new()
        .add_plugins(TransformPlugin)
        .init_resource::<Gauge>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                Arm,
                Transform::default(),
                children![(Moon, Transform::from_xyz(4.0, 0.0, 0.0))],
            ));
        })
        .add_systems(Update, (turn_arm, read_gauge).chain())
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
    fn the_gauge_is_never_behind() {
        let mut app = App::new();
        app.add_plugins(TransformPlugin)
            .init_resource::<Gauge>()
            .add_systems(Update, (turn_arm, read_gauge).chain());

        // The moon sits on an arm, mounted on a stand that is off-centre and doubled in size.
        let stand = app
            .world_mut()
            .spawn(Transform::from_xyz(1.0, 7.0, 2.0).with_scale(Vec3::splat(2.0)))
            .id();
        let arm = app
            .world_mut()
            .spawn((Arm, Transform::default(), ChildOf(stand)))
            .id();
        app.world_mut()
            .spawn((Moon, Transform::from_xyz(4.0, 0.0, 0.0), ChildOf(arm)));

        let expected = [
            Vec3::new(1.0, 7.0, -6.0),
            Vec3::new(-7.0, 7.0, 2.0),
            Vec3::new(1.0, 7.0, 10.0),
        ];
        for (frame, position) in expected.into_iter().enumerate() {
            app.update();
            let gauge = app.world().resource::<Gauge>().0;
            let what = format!("gauge in frame {}", frame + 1);
            assert_close(gauge, position, &what);
        }

        // The whole stand is put on a trolley: one more ancestor to count.
        let trolley = app.world_mut().spawn(Transform::from_xyz(0.0, 100.0, 0.0)).id();
        app.world_mut().entity_mut(stand).insert(ChildOf(trolley));
        app.update();
        let gauge = app.world().resource::<Gauge>().0;
        assert_close(gauge, Vec3::new(9.0, 107.0, 2.0), "gauge with the stand on a trolley");
    }
}
