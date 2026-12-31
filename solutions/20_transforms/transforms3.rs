//! transforms3 -- "The Moon Comes Along"
//!
//! Time for gears. Each brass arm of the orrery turns around its own pivot, and
//! should carry everything mounted on it. Right now every part is loose on the
//! table: the arms spin, and nothing goes anywhere.
//!
//! `Transform` is *local*: it is measured from the entity's parent (or from the
//! world origin if it has none). The result in world space is a second component,
//! `GlobalTransform`, which Bevy adds together with `Transform` and computes for
//! you by walking down the `ChildOf` tree. Move, turn or scale a parent and every
//! descendant follows, without its own `Transform` changing at all.
//!
//! That computation is done by `TransformPlugin`. It is part of `DefaultPlugins`,
//! but not of `MinimalPlugins`: without it, `GlobalTransform` is never updated.
//!
//! A turning arm is just an invisible entity sitting at the pivot: rotate it, and
//! a child placed at some distance from it travels in a circle.
//!
//! Your mission: assemble the orrery, each part mounted on the one before:
//!
//! ```text
//! Sun -> EarthArm -> Earth -> MoonArm -> Moon
//! ```
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/transforms/transform.rs

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// An arm turns this many radians around the Y axis each frame.
#[derive(Component)]
struct Arm(f32);

fn turn_arms(mut arms: Query<(&mut Transform, &Arm)>) {
    for (mut transform, arm) in &mut arms {
        transform.rotate_y(arm.0);
    }
}

// The numbers below are already right, as distances from the part each one should
// be mounted on.
fn build_orrery(mut commands: Commands) {
    commands.spawn((
        Name::new("Sun"),
        Transform::from_xyz(0.0, 5.0, 0.0),
        children![(
            Name::new("EarthArm"),
            Arm(FRAC_PI_2),
            Transform::default(),
            children![(
                Name::new("Earth"),
                Transform::from_xyz(10.0, 0.0, 0.0),
                children![(
                    Name::new("MoonArm"),
                    Arm(FRAC_PI_2),
                    Transform::default(),
                    children![(Name::new("Moon"), Transform::from_xyz(2.0, 0.0, 0.0))],
                )],
            )],
        )],
    ));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .add_systems(Startup, build_orrery)
        .add_systems(Update, turn_arms);
    // Turn the crank by hand: `run()` would keep a headless app looping forever.
    for _ in 0..4 {
        app.update();
        let world = app.world_mut();
        let mut parts = world.query::<(&Name, &GlobalTransform)>();
        for (name, global) in parts.iter(world) {
            if name.as_str() == "Moon" {
                println!("The moon is at {}", global.translation());
            }
        }
    }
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
        app.add_plugins(TransformPlugin)
            .add_systems(Startup, build_orrery)
            .add_systems(Update, turn_arms);
        app
    }

    fn find(app: &mut App, wanted: &str) -> Entity {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Name)>();
        let found = query.iter(world).find(|(_, name)| name.as_str() == wanted);
        found.unwrap_or_else(|| panic!("there is no `{wanted}`")).0
    }

    fn world_position(app: &mut App, name: &str) -> Vec3 {
        let entity = find(app, name);
        app.world().get::<GlobalTransform>(entity).unwrap().translation()
    }

    #[test]
    fn each_part_is_mounted_on_the_one_before() {
        let mut app = orrery();
        app.update();
        let chain = ["Sun", "EarthArm", "Earth", "MoonArm", "Moon"];
        for pair in chain.windows(2) {
            let parent = find(&mut app, pair[0]);
            let child = find(&mut app, pair[1]);
            let mounted_on = app.world().get::<ChildOf>(child).map(ChildOf::parent);
            assert_eq!(
                mounted_on,
                Some(parent),
                "{} should be a child of {}",
                pair[1],
                pair[0]
            );
        }
    }

    #[test]
    fn the_moon_rides_along() {
        let mut app = orrery();
        // One quarter turn of each arm.
        app.update();
        assert_close(world_position(&mut app, "Sun"), Vec3::new(0.0, 5.0, 0.0), "Sun");
        assert_close(world_position(&mut app, "Earth"), Vec3::new(0.0, 5.0, -10.0), "Earth");
        assert_close(world_position(&mut app, "Moon"), Vec3::new(-2.0, 5.0, -10.0), "Moon");

        // And another one.
        app.update();
        assert_close(world_position(&mut app, "Earth"), Vec3::new(-10.0, 5.0, 0.0), "Earth");
        assert_close(world_position(&mut app, "Moon"), Vec3::new(-8.0, 5.0, 0.0), "Moon");
    }
}
