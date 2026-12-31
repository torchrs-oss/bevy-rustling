//! time2 -- "The Dispatcher's Rehearsal"
//!
//! Before publishing a new timetable, the dispatcher rehearses it: ten seconds
//! of railway, played through instantly, with no waiting around.
//!
//! The `TimeUpdateStrategy` resource decides how the clock advances on each
//! `app.update()`. By default it reads your computer's clock. For rehearsals
//! and tests you can dictate the length of a frame instead:
//!
//! ```ignore
//! app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(20)));
//! app.update(); // one frame
//! ```
//!
//! Two traps await:
//!
//! * The very first `update()` only starts the clock: its delta is zero.
//! * Game time never jumps more than 250 ms in one frame, so that a hiccup
//!   cannot teleport trains through walls. The rest is silently thrown away.
//!
//! Your mission: fix `rehearse` so that exactly `seconds` of game time pass.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/time/enum.TimeUpdateStrategy.html

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Component)]
struct Position(f32);

/// Metres per second.
#[derive(Component)]
struct Speed(f32);

fn drive_trains(time: Res<Time>, mut trains: Query<(&mut Position, &Speed)>) {
    for (mut position, speed) in &mut trains {
        position.0 += speed.0 * time.delta_secs();
    }
}

/// Plays `seconds` seconds of game time on an app that has never been updated.
fn rehearse(app: &mut App, seconds: u32) {
    // TODO: the dispatcher asked for 10 seconds and got barely two. Make the
    // game clock advance by exactly `seconds`, using `app.update()`, and keep
    // the 250 ms safety limit on every frame.
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
    for _ in 0..seconds {
        app.update();
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_systems(Update, drive_trains);
    app.world_mut().spawn((Position(0.0), Speed(30.0)));
    rehearse(&mut app, 10);
    let elapsed = app.world().resource::<Time>().elapsed_secs();
    println!("The rehearsal covered {elapsed} seconds of railway.");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct LongestFrame(Duration);

    fn watch_frames(time: Res<Time>, mut longest: ResMut<LongestFrame>) {
        longest.0 = longest.0.max(time.delta());
    }

    fn check(seconds: u32) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<LongestFrame>()
            .add_systems(Update, (drive_trains, watch_frames));
        let train = app.world_mut().spawn((Position(0.0), Speed(30.0))).id();

        rehearse(&mut app, seconds);

        assert_eq!(
            app.world().resource::<Time>().elapsed(),
            Duration::from_secs(seconds.into()),
            "the game clock should show exactly {seconds} s"
        );
        let longest = app.world().resource::<LongestFrame>().0;
        assert!(
            longest <= Duration::from_millis(250),
            "a frame jumped {longest:?}: keep the 250 ms safety limit and play more frames"
        );
        let distance = app.world().get::<Position>(train).unwrap().0;
        let expected = 30.0 * seconds as f32;
        assert!(
            (distance - expected).abs() < 0.01,
            "the train should have driven {expected} m during the rehearsal, not {distance} m"
        );
    }

    #[test]
    fn a_ten_second_rehearsal() {
        check(10);
    }

    #[test]
    fn a_three_second_rehearsal() {
        check(3);
    }
}
