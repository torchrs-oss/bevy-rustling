//! time7 -- "The Lever and the Lost Express"
//!
//! The signal box lever switches the points between the Main and Branch lines.
//! Meanwhile a train is dispatched every half second down whichever line the
//! points select. Sometimes a pull of the lever does nothing. Sometimes it
//! switches the points and switches them straight back.
//!
//! `Lever::just_pulled` is true for exactly one *frame*, like a key that was
//! just pressed. `FixedUpdate` does not run once per frame: it may skip that
//! frame completely, or run twice during it.
//!
//! The cure is to *latch* the pull: every frame, before the fixed steps (for
//! instance in `PreUpdate`), remember that it happened. The first fixed step to
//! see the note acts on it and wipes it.
//!
//! ```ignore
//! if button_was_just_pressed { note.waiting = true; } // every frame
//! if note.waiting { note.waiting = false; /* act */ } // in FixedUpdate
//! ```
//!
//! Your mission:
//! 1. Make every pull switch the points exactly once. `SignalBox` is your note.
//!    Safety rule: the points themselves only move during a fixed step.
//! 2. Every 0.5 s of fixed time, push the current line onto `Departures`.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/movement/physics_in_fixed_timestep.rs

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum Line {
    #[default]
    Main,
    Branch,
}

/// Set from outside; true only during the frame in which the lever was pulled.
#[derive(Resource, Default)]
struct Lever {
    just_pulled: bool,
}

/// A pull that the fixed-time world has not dealt with yet.
#[derive(Resource, Default)]
struct SignalBox {
    pull_waiting: bool,
}

/// The line the points currently lead to.
#[derive(Resource, Default)]
struct Points(Line);

/// The line taken by each train so far.
#[derive(Resource, Default)]
struct Departures(Vec<Line>);

fn latch_lever(lever: Res<Lever>, mut signal_box: ResMut<SignalBox>) {
    if lever.just_pulled {
        signal_box.pull_waiting = true;
    }
}

fn throw_points(mut signal_box: ResMut<SignalBox>, mut points: ResMut<Points>) {
    if signal_box.pull_waiting {
        signal_box.pull_waiting = false;
        points.0 = match points.0 {
            Line::Main => Line::Branch,
            Line::Branch => Line::Main,
        };
    }
}

#[derive(Resource)]
struct Timetable(Timer);

fn dispatch(
    time: Res<Time>,
    mut timetable: ResMut<Timetable>,
    points: Res<Points>,
    mut departures: ResMut<Departures>,
) {
    if timetable.0.tick(time.delta()).just_finished() {
        departures.0.push(points.0);
    }
}

fn signal_box(app: &mut App) {
    app.insert_resource(Time::<Fixed>::from_hz(8.0))
        .init_resource::<Lever>()
        .init_resource::<SignalBox>()
        .init_resource::<Points>()
        .init_resource::<Departures>()
        .insert_resource(Timetable(Timer::from_seconds(0.5, TimerMode::Repeating)))
        .add_systems(PreUpdate, latch_lever)
        .add_systems(FixedUpdate, (throw_points, dispatch).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, signal_box))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app.update();
    for frame in 0..8 {
        app.world_mut().resource_mut::<Lever>().just_pulled = frame == 3;
        app.update();
    }
    println!("Trains went: {:?}", app.world().resource::<Departures>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Watches for trains or points that change while the fixed loop is not running.
    #[derive(Resource, Default)]
    struct Inspector {
        seen: Option<(usize, Line)>,
        cheated: bool,
    }

    fn before_fixed(mut it: ResMut<Inspector>, trains: Res<Departures>, points: Res<Points>) {
        if it.seen.is_some_and(|seen| seen != (trains.0.len(), points.0)) {
            it.cheated = true;
        }
    }

    fn after_fixed(mut it: ResMut<Inspector>, trains: Res<Departures>, points: Res<Points>) {
        it.seen = Some((trains.0.len(), points.0));
    }

    fn assert_only_fixed_changes(app: &App) {
        assert!(
            !app.world().resource::<Inspector>().cheated,
            "trains and points may only change in fixed time (`FixedUpdate`), not once per frame"
        );
    }

    fn start(frame: Duration) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, signal_box))
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
            .init_resource::<Inspector>()
            .add_systems(
                RunFixedMainLoop,
                (
                    before_fixed.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                    after_fixed.in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
                ),
            );
        app.update(); // starts the clock
        app
    }

    fn frames(app: &mut App, count: u32) {
        for _ in 0..count {
            app.update();
        }
    }

    /// One frame during which the lever is pulled.
    fn pull(app: &mut App) {
        app.world_mut().resource_mut::<Lever>().just_pulled = true;
        app.update();
        app.world_mut().resource_mut::<Lever>().just_pulled = false;
    }

    fn points(app: &App) -> Line {
        app.world().resource::<Points>().0
    }

    const FAST: Duration = Duration::from_micros(31_250);
    const SLOW: Duration = Duration::from_millis(250);

    #[test]
    fn a_pull_between_fixed_steps_is_not_lost() {
        let mut app = start(FAST);
        pull(&mut app); // no fixed step happens in this frame
        assert_eq!(
            points(&app),
            Line::Main,
            "safety rule: the points only move during a fixed step"
        );
        frames(&mut app, 8);
        assert_eq!(points(&app), Line::Branch, "the pull was forgotten");
        assert_only_fixed_changes(&app);
    }

    #[test]
    fn a_pull_during_a_slow_frame_counts_once() {
        let mut app = start(SLOW);
        pull(&mut app); // two fixed steps happen in this frame
        frames(&mut app, 2);
        assert_eq!(points(&app), Line::Branch, "one pull, one switch");
        pull(&mut app);
        frames(&mut app, 2);
        assert_eq!(points(&app), Line::Main, "a second pull switches back");
    }

    #[test]
    fn a_train_leaves_every_half_second() {
        for frame in [FAST, SLOW] {
            let mut app = start(frame);
            let per_second = (Duration::from_secs(1).as_micros() / frame.as_micros()) as u32;
            frames(&mut app, per_second * 3);
            assert_eq!(
                app.world().resource::<Departures>().0,
                [Line::Main; 6],
                "3 seconds should see 6 trains (frame length {frame:?})"
            );
            assert_only_fixed_changes(&app);
        }
    }

    #[test]
    fn the_express_takes_the_branch_line() {
        let mut app = start(FAST);
        frames(&mut app, 36); // just past 1 s: two trains gone
        pull(&mut app);
        frames(&mut app, 27); // 2 s in total
        assert_eq!(
            app.world().resource::<Departures>().0,
            [Line::Main, Line::Main, Line::Branch, Line::Branch],
            "trains should follow the points as set at departure time"
        );
    }
}
