//! time1 -- "The 8:15 to Anywhere"
//!
//! The Bevy Valley Railway has a problem: its trains run faster on faster
//! computers. A passenger with a new laptop has already missed three stations.
//!
//! `Update` runs once per frame, and frames do not all last the same time. If a
//! system moves a train by a fixed amount per run, the speed depends on the
//! frame rate. The `Time` resource tells you how long this frame took:
//!
//! ```ignore
//! fn grow(time: Res<Time>, mut query: Query<&mut Height>) {
//!     // `delta_secs` is the seconds since the previous frame, as an `f32`.
//!     for mut height in &mut query {
//!         height.0 += 2.0 * time.delta_secs(); // 2 metres per *second*
//!     }
//! }
//! ```
//!
//! (The tests do not wait for a real clock: they tell Bevy how long each frame
//! lasts. You will do that yourself in the next exercise.)
//!
//! Your mission: make `Speed` mean metres per second, not metres per frame.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/time.rs

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Distance from the depot, in metres.
#[derive(Component)]
struct Position(f32);

/// Metres per second.
#[derive(Component)]
struct Speed(f32);

fn drive_trains(mut trains: Query<(&mut Position, &Speed)>) {
    for (mut position, speed) in &mut trains {
        // TODO: the train covers `speed.0` metres every second, however many
        // frames that second is chopped into. You will need another parameter.
        position.0 += speed.0;
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
        .add_systems(Update, drive_trains);
    let train = app.world_mut().spawn((Position(0.0), Speed(30.0))).id();
    for _ in 0..9 {
        app.update();
    }
    let position = app.world().get::<Position>(train).unwrap();
    println!("After two seconds the train is {} m down the line.", position.0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the railway for `frames` frames of `frame_ms` milliseconds each.
    fn distance_after(frames: u32, frame_ms: u64, speed: f32) -> f32 {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                frame_ms,
            )))
            .add_systems(Update, drive_trains);
        let train = app.world_mut().spawn((Position(0.0), Speed(speed))).id();
        // The very first frame always lasts zero seconds.
        app.update();
        for _ in 0..frames {
            app.update();
        }
        app.world().get::<Position>(train).unwrap().0
    }

    #[test]
    fn one_second_is_one_second_on_a_fast_computer() {
        let distance = distance_after(64, 15, 32.0);
        // 64 frames of 15 ms make 0.96 seconds.
        assert!(
            (distance - 30.72).abs() < 0.01,
            "in 0.96 s a 32 m/s train should cover 30.72 m, but it went {distance} m"
        );
    }

    #[test]
    fn slow_and_fast_computers_agree() {
        let smooth = distance_after(8, 125, 80.0);
        let choppy = distance_after(4, 250, 80.0);
        assert!(
            (smooth - 80.0).abs() < 0.01,
            "after one second an 80 m/s train should be at 80 m, not {smooth} m"
        );
        assert!(
            (choppy - 80.0).abs() < 0.01,
            "with slower frames it should still be at 80 m, not {choppy} m"
        );
    }

    #[test]
    fn a_paused_game_stops_the_train() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)))
            .add_systems(Update, drive_trains);
        app.world_mut().resource_mut::<Time<Virtual>>().pause();
        let train = app.world_mut().spawn((Position(0.0), Speed(50.0))).id();
        for _ in 0..5 {
            app.update();
        }
        let distance = app.world().get::<Position>(train).unwrap().0;
        assert_eq!(distance, 0.0, "the game is paused: ask `Res<Time>`, the game's own clock");
    }
}
