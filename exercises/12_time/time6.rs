//! time6 -- "By the Signalman's Clock"
//!
//! The signalling computer must give the same answers on every machine, so the
//! railway's rule book says: signals are computed in steps of exactly 125 ms.
//!
//! `Update` runs once per frame, whatever a frame lasts. `FixedUpdate` runs in
//! equal steps of game time: before `Update`, Bevy runs it as many times as
//! whole steps have piled up. On a fast computer that is often *zero* times in
//! a frame; after a slow frame it is several times. Inside it, `Res<Time>` is
//! the fixed clock, so `delta_secs()` is always one step.
//!
//! The step length is a resource (64 steps per second unless you say otherwise):
//!
//! ```ignore
//! app.insert_resource(Time::<Fixed>::from_hz(20.0))
//!     .add_systems(FixedUpdate, simulate);
//! ```
//!
//! Your mission: run the trains on the signalman's clock, 8 steps per second.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fixed_timestep.rs

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Component)]
struct Position(f32);

/// Metres per second.
#[derive(Component)]
struct Speed(f32);

/// How many simulation steps have been computed.
#[derive(Resource, Default)]
struct Steps(u32);

fn simulate(
    time: Res<Time>,
    mut steps: ResMut<Steps>,
    mut trains: Query<(&mut Position, &Speed)>,
) {
    steps.0 += 1;
    for (mut position, speed) in &mut trains {
        position.0 += speed.0 * time.delta_secs();
    }
}

fn signalling(app: &mut App) {
    // TODO: `simulate` must run 8 times per second of game time, in equal
    // steps, no matter how fast the frames come.
    app.init_resource::<Steps>()
        .add_systems(Update, simulate);
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, signalling))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    for _ in 0..9 {
        app.update();
    }
    let steps = app.world().resource::<Steps>().0;
    println!("{steps} steps computed in two seconds.");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleCleanupPolicy;

    fn start(frame: Duration) -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, signalling))
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        let train = app.world_mut().spawn((Position(0.0), Speed(16.0))).id();
        app.update(); // starts the clock
        (app, train)
    }

    /// The number of steps computed in each of the next `frames` frames.
    fn steps_per_frame(app: &mut App, frames: u32) -> Vec<u32> {
        (0..frames)
            .map(|_| {
                let before = app.world().resource::<Steps>().0;
                app.update();
                app.world().resource::<Steps>().0 - before
            })
            .collect()
    }

    #[test]
    fn the_fixed_loop_does_the_counting() {
        let mut app = App::new();
        app.add_plugins(signalling);
        let policy = ScheduleCleanupPolicy::RemoveSystemsOnly;
        let found = app.remove_systems_in_set(FixedUpdate, simulate, policy);
        assert!(
            found.is_ok_and(|count| count == 1),
            "add `simulate` itself to `FixedUpdate`: Bevy counts out the steps for you"
        );
    }

    #[test]
    fn a_slow_computer_takes_several_steps_per_frame() {
        let (mut app, train) = start(Duration::from_millis(250));
        assert_eq!(
            steps_per_frame(&mut app, 4),
            [2, 2, 2, 2],
            "a 250 ms frame holds two 125 ms steps"
        );
        assert_eq!(app.world().get::<Position>(train).unwrap().0, 16.0);
    }

    #[test]
    fn a_fast_computer_skips_frames() {
        let (mut app, train) = start(Duration::from_micros(62_500));
        assert_eq!(
            steps_per_frame(&mut app, 6),
            [0, 1, 0, 1, 0, 1],
            "with 62.5 ms frames only every other frame completes a step"
        );
        assert_eq!(
            app.world().get::<Position>(train).unwrap().0,
            6.0,
            "three steps at 16 m/s is 6 m"
        );
    }
}
