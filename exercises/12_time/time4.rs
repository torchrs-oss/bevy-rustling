//! time4 -- "The Milk Train Cometh"
//!
//! The dairy at the end of the line loads churns onto a conveyor, one every
//! 100 ms. The railway pays per churn, and the farmer says she is being robbed.
//!
//! A frame can be longer than a repeating timer's duration. The timer then
//! wraps around *several times in a single tick*. `just_finished()` only says
//! "at least once". To learn how many times, ask:
//!
//! ```ignore
//! drip.tick(time.delta());
//! let drops: u32 = drip.times_finished_this_tick(); // may be 0, 1, 2, ...
//! ```
//!
//! Your mission: count every churn, on slow frames and fast ones alike.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/time/struct.Timer.html

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// Attached to each dairy: how often it produces a churn.
#[derive(Component)]
struct Conveyor(Timer);

/// Churns waiting on the platform.
#[derive(Component)]
struct Churns(u32);

fn load_churns(time: Res<Time>, mut dairies: Query<(&mut Conveyor, &mut Churns)>) {
    for (mut conveyor, mut churns) in &mut dairies {
        // TODO: several churns can roll off the belt during one frame.
        if conveyor.0.tick(time.delta()).just_finished() {
            churns.0 += 1;
        }
    }
}

fn dairy(period_ms: u64) -> (Conveyor, Churns) {
    let period = Duration::from_millis(period_ms);
    (Conveyor(Timer::new(period, TimerMode::Repeating)), Churns(0))
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
        .add_systems(Update, load_churns);
    let farm = app.world_mut().spawn(dairy(100)).id();
    for _ in 0..5 {
        app.update();
    }
    let churns = app.world().get::<Churns>(farm).unwrap();
    println!("One second of work: {} churns.", churns.0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn churns_after(frames: u32, frame_ms: u64, period_ms: u64) -> u32 {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                frame_ms,
            )))
            .add_systems(Update, load_churns);
        let farm = app.world_mut().spawn(dairy(period_ms)).id();
        app.update(); // starts the clock
        for _ in 0..frames {
            app.update();
        }
        app.world().get::<Churns>(farm).unwrap().0
    }

    #[test]
    fn slow_frames_lose_no_milk() {
        assert_eq!(
            churns_after(4, 250, 100),
            10,
            "one second at one churn per 100 ms is 10 churns"
        );
        assert_eq!(
            churns_after(8, 250, 30),
            66,
            "two seconds at one churn per 30 ms is 66 churns"
        );
    }

    #[test]
    fn a_new_dairy_starts_with_an_empty_platform() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
            .add_systems(Update, load_churns);
        app.update(); // starts the clock
        for _ in 0..4 {
            app.update();
        }
        // This one opens when the railway has already been running for a second.
        let late = app.world_mut().spawn(dairy(100)).id();
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(
            app.world().get::<Churns>(late).unwrap().0,
            10,
            "each dairy makes churns only while its own conveyor timer is ticking"
        );
    }

    #[test]
    fn fast_frames_invent_no_milk() {
        assert_eq!(
            churns_after(100, 10, 100),
            10,
            "one second at one churn per 100 ms is still 10 churns"
        );
        assert_eq!(churns_after(9, 10, 100), 0, "the first churn takes 100 ms");
    }
}
