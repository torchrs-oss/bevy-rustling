//! transforms4 -- "Yesterday's Starlight"
//!
//! The clockmaker keeps a logbook of where the moon is after every frame. The
//! entries are all perfectly accurate... for the frame before.
//!
//! `GlobalTransform` is not updated the moment you write a `Transform`. The
//! propagation systems recompute it once per frame, in `PostUpdate`, in the system
//! set `TransformSystems::Propagate`. Anything that reads a `GlobalTransform`
//! before that set, for instance in `Update`, sees the result of the previous
//! frame.
//!
//! So: move things in `Update`, and read world positions after propagation. You
//! order against a set just like against a system:
//!
//! ```ignore
//! app.add_systems(SomeSchedule, my_system.after(SomeSet));
//! ```
//!
//! (`TransformSystems` is in the prelude.)
//!
//! Your mission: make the logbook record where the moon is now.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/transform/enum.TransformSystems.html

use bevy::prelude::*;

#[derive(Component)]
struct Planet;

#[derive(Component)]
struct Moon;

/// The moon's world position, one entry per frame.
#[derive(Resource, Default)]
struct Logbook(Vec<Vec3>);

fn build(mut commands: Commands) {
    commands.spawn((
        Planet,
        Transform::default(),
        children![(Moon, Transform::from_xyz(0.0, 0.0, 3.0))],
    ));
}

fn advance_planet(mut planet: Single<&mut Transform, With<Planet>>) {
    planet.translation.x += 1.0;
}

fn record_moon(moon: Single<&GlobalTransform, With<Moon>>, mut logbook: ResMut<Logbook>) {
    logbook.0.push(moon.translation());
}

struct ObservatoryPlugin;

impl Plugin for ObservatoryPlugin {
    fn build(&self, app: &mut App) {
        // TODO: `record_moon` runs too early to see this frame's movement. Run it
        // when the `GlobalTransform`s are up to date.
        app.init_resource::<Logbook>()
            .add_systems(Startup, build)
            .add_systems(Update, (advance_planet, record_moon).chain());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins((TransformPlugin, ObservatoryPlugin));
    for _ in 0..3 {
        app.update();
    }
    println!("{:?}", app.world().resource::<Logbook>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    fn assert_close(actual: Vec3, expected: Vec3, what: &str) {
        assert!(
            actual.abs_diff_eq(expected, 1e-4),
            "{what}: expected {expected}, got {actual}"
        );
    }

    /// A last-moment correction, made just before propagation.
    fn wobble(mut planet: Single<&mut Transform, With<Planet>>) {
        planet.translation.y += 0.5;
    }

    #[test]
    fn the_logbook_is_up_to_date() {
        let mut app = App::new();
        app.add_plugins((TransformPlugin, ObservatoryPlugin));

        for frame in 1..=3 {
            app.update();
            let logbook = &app.world().resource::<Logbook>().0;
            assert_eq!(logbook.len(), frame, "one entry per frame");
            let expected = Vec3::new(frame as f32, 0.0, 3.0);
            assert_close(logbook[frame - 1], expected, &format!("entry of frame {frame}"));
        }
    }

    #[test]
    fn the_logbook_waits_for_propagation() {
        let mut app = App::new();
        app.add_plugins((TransformPlugin, ObservatoryPlugin))
            .add_systems(PostUpdate, wobble.before(TransformSystems::Propagate))
            // Refuse to run if the order between readers and writers is left to luck.
            .edit_schedule(PostUpdate, |schedule| {
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            });

        for frame in 1..=3 {
            app.update();
            let logbook = &app.world().resource::<Logbook>().0;
            assert_eq!(logbook.len(), frame, "one entry per frame");
            let expected = Vec3::new(frame as f32, 0.5 * frame as f32, 3.0);
            assert_close(logbook[frame - 1], expected, &format!("entry of frame {frame}"));
        }
    }
}
