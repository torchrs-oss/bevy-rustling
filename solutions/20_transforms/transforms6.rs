//! transforms6 -- "The Asteroid Catcher"
//!
//! Grand finale. A stray asteroid has drifted up to one of the planets, and the
//! clockmaker wants it mounted there, plus a flag on a spot she has marked in
//! mid-air. Both must end up exactly where they are meant to be, although the
//! planet sits on a turning arm and is twice the normal size.
//!
//! As soon as something is a child, its `Transform` is read in the parent's space.
//! Hang a world position under a parent unchanged and the thing jumps. You have
//! to convert from world space to the parent's local space first:
//!
//! ```ignore
//! // A whole transform: "what local Transform under `parent` looks like `child`?"
//! let local: Transform = child_global.reparented_to(&parent_global);
//! // A single point: undo the parent's transform.
//! let local: Vec3 = parent_global.affine().inverse().transform_point3(world_point);
//! ```
//!
//! Bevy also has `set_parent_in_place`, which does the first conversion for you,
//! but it trusts the stored `GlobalTransform`s. These orders can arrive right
//! after the arm has moved, so use fresh values from `TransformHelper`.
//!
//! Your mission: write `catch_asteroid` and `plant_flag`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/transform/components/struct.GlobalTransform.html

use bevy::prelude::*;
use bevy::transform::helper::TransformHelper;

#[derive(Component)]
struct Arm;

#[derive(Component)]
struct Planet;

#[derive(Component)]
struct Asteroid;

#[derive(Component)]
struct Flag;

/// Where the flag has to be, in world space.
#[derive(Resource)]
struct FlagSite(Vec3);

/// Makes the loose asteroid a child of the planet, without moving, turning or
/// resizing it as seen in the world.
fn catch_asteroid(
    asteroid: Single<Entity, (With<Asteroid>, Without<ChildOf>)>,
    planet: Single<Entity, With<Planet>>,
    helper: TransformHelper,
    mut commands: Commands,
) {
    let (Ok(asteroid_global), Ok(planet_global)) = (
        helper.compute_global_transform(*asteroid),
        helper.compute_global_transform(*planet),
    ) else {
        return;
    };
    commands.entity(*asteroid).insert((
        asteroid_global.reparented_to(&planet_global),
        ChildOf(*planet),
    ));
}

/// Spawns a `Flag` as a child of the planet, standing at the `FlagSite`.
fn plant_flag(
    site: Res<FlagSite>,
    planet: Single<Entity, With<Planet>>,
    helper: TransformHelper,
    mut commands: Commands,
) {
    let Ok(planet_global) = helper.compute_global_transform(*planet) else {
        return;
    };
    let local = planet_global.affine().inverse().transform_point3(site.0);
    commands.spawn((Flag, Transform::from_translation(local), ChildOf(*planet)));
}

fn main() {
    App::new()
        .add_plugins(TransformPlugin)
        .insert_resource(FlagSite(Vec3::new(10.0, 2.0, 0.0)))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                Arm,
                Transform::default(),
                children![(Planet, Transform::from_xyz(10.0, 0.0, 0.0))],
            ));
            commands.spawn((Asteroid, Transform::from_xyz(13.0, 0.0, 0.0)));
        })
        .add_systems(PostStartup, (catch_asteroid, plant_flag))
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use std::f32::consts::FRAC_PI_2;

    fn assert_close(actual: Vec3, expected: Vec3, what: &str) {
        assert!(
            actual.abs_diff_eq(expected, 1e-4),
            "{what}: expected {expected}, got {actual}"
        );
    }

    /// An arm at the origin carrying a double-sized planet, and a loose asteroid.
    fn orrery() -> (App, Entity, Entity, Entity) {
        orrery_with(Vec3::new(3.0, 1.0, -10.0))
    }

    fn orrery_with(drifting_at: Vec3) -> (App, Entity, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins(TransformPlugin);
        let world = app.world_mut();
        let arm = world.spawn((Arm, Transform::default())).id();
        let planet = world
            .spawn((
                Planet,
                Transform::from_xyz(10.0, 0.0, 0.0).with_scale(Vec3::splat(2.0)),
                ChildOf(arm),
            ))
            .id();
        let asteroid = world
            .spawn((
                Asteroid,
                Transform::from_translation(drifting_at).with_rotation(Quat::from_rotation_x(0.5)),
            ))
            .id();
        app.update();
        (app, arm, planet, asteroid)
    }

    fn turn(app: &mut App, arm: Entity) {
        let mut transform = app.world_mut().get_mut::<Transform>(arm).unwrap();
        transform.rotate_y(FRAC_PI_2);
    }

    fn global(app: &App, entity: Entity) -> Transform {
        app.world().get::<GlobalTransform>(entity).unwrap().compute_transform()
    }

    fn assert_parent(app: &App, child: Entity, parent: Entity, what: &str) {
        let actual = app.world().get::<ChildOf>(child).map(ChildOf::parent);
        assert_eq!(actual, Some(parent), "{what} should be a child of the planet");
    }

    #[test]
    fn the_asteroid_is_caught_without_a_jump() {
        for start in [Vec3::new(3.0, 1.0, -10.0), Vec3::new(-2.0, 4.0, -7.0)] {
            catch_one_at(start);
        }
    }

    fn catch_one_at(start: Vec3) {
        let (mut app, arm, planet, asteroid) = orrery_with(start);
        // The arm has just moved: the stored `GlobalTransform`s are out of date.
        turn(&mut app, arm);
        app.world_mut().run_system_once(catch_asteroid).unwrap();
        app.update();

        assert_parent(&app, asteroid, planet, "the asteroid");
        let now = global(&app, asteroid);
        assert_close(now.translation, start, "asteroid in the world");
        assert_close(now.scale, Vec3::ONE, "size of the asteroid in the world");
        assert!(
            now.rotation.angle_between(Quat::from_rotation_x(0.5)) < 1e-2,
            "the asteroid should not have turned"
        );

        // From now on it travels with the planet, which goes from -Z to -X.
        turn(&mut app, arm);
        app.update();
        assert_close(
            global(&app, asteroid).translation,
            Quat::from_rotation_y(FRAC_PI_2) * start,
            "asteroid after the next turn",
        );
    }

    #[test]
    fn the_flag_stands_on_the_marked_spot() {
        for site in [Vec3::new(1.0, 2.0, -10.0), Vec3::new(-3.0, 5.0, -8.0)] {
            flag_at(site);
        }
    }

    fn flag_at(site: Vec3) {
        let (mut app, arm, planet, _) = orrery();
        app.insert_resource(FlagSite(site));
        turn(&mut app, arm);
        app.world_mut().run_system_once(plant_flag).unwrap();
        app.update();

        let world = app.world_mut();
        let mut flags = world.query_filtered::<Entity, With<Flag>>();
        let flag = flags.single(world).expect("there should be exactly one flag");
        assert_parent(&app, flag, planet, "the flag");
        assert_close(global(&app, flag).translation, site, "flag in the world");

        turn(&mut app, arm);
        app.update();
        assert_close(
            global(&app, flag).translation,
            Quat::from_rotation_y(FRAC_PI_2) * site,
            "flag after the next turn",
        );
    }
}
