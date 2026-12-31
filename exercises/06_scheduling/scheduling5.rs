//! scheduling5 -- "Opening Hours"
//!
//! Some jobs don't need `.before`/`.after` at all: Bevy's built-in schedules
//! already run in a fixed order.
//!
//! ```text
//! first frame only:  PreStartup -> Startup -> PostStartup
//! every frame:       First -> PreUpdate -> Update -> PostUpdate -> Last
//! ```
//!
//! On the first frame the three startup schedules run before `First`.
//! (There are more schedules, for fixed timesteps and such, for later.)
//!
//! The new apprentice wrote the timetable by guessing.
//!
//! Your mission: give each job its proper schedule. The comment above each job
//! says when it must happen. Each of the eight schedules gets exactly one job.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/startup_system.rs

use bevy::prelude::*;

#[derive(Resource, Default)]
struct Log(Vec<&'static str>);

/// Once, before any other start-of-day job.
fn unlock_doors(mut log: ResMut<Log>) {
    log.0.push("unlock doors");
}
/// Once: the ordinary start-of-day job.
fn light_stoves(mut log: ResMut<Log>) {
    log.0.push("light stoves");
}
/// Once, after the ordinary start-of-day job.
fn write_menu(mut log: ResMut<Log>) {
    log.0.push("write menu");
}
/// Every frame, before anything else.
fn wipe_tables(mut log: ResMut<Log>) {
    log.0.push("wipe tables");
}
/// Every frame, getting ready for the main work.
fn take_orders(mut log: ResMut<Log>) {
    log.0.push("take orders");
}
/// Every frame: the main work.
fn cook(mut log: ResMut<Log>) {
    log.0.push("cook");
}
/// Every frame, reacting to the main work.
fn garnish(mut log: ResMut<Log>) {
    log.0.push("garnish");
}
/// Every frame, after everything else.
fn wash_up(mut log: ResMut<Log>) {
    log.0.push("wash up");
}

fn kitchen(app: &mut App) {
    app.init_resource::<Log>();
    // TODO: most of these jobs are in the wrong schedule.
    app.add_systems(PostStartup, unlock_doors);
    app.add_systems(Startup, light_stoves);
    app.add_systems(PreStartup, write_menu);
    app.add_systems(Last, wipe_tables);
    app.add_systems(Update, take_orders);
    app.add_systems(PreUpdate, cook);
    app.add_systems(First, garnish);
    app.add_systems(PostUpdate, wash_up);
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.update();
    println!("{:#?}", app.world().resource::<Log>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleLabel;

    /// Runs one schedule on its own and returns what got done in it.
    fn jobs_in(schedule: impl ScheduleLabel) -> Vec<&'static str> {
        let mut app = App::new();
        kitchen(&mut app);
        // A schedule with no systems may not exist at all: then nothing is logged.
        let _ = app.world_mut().try_run_schedule(schedule);
        app.world().resource::<Log>().0.clone()
    }

    #[test]
    fn each_start_of_day_job_has_its_schedule() {
        assert_eq!(jobs_in(PreStartup), ["unlock doors"], "wrong jobs in PreStartup");
        assert_eq!(jobs_in(Startup), ["light stoves"], "wrong jobs in Startup");
        assert_eq!(jobs_in(PostStartup), ["write menu"], "wrong jobs in PostStartup");
    }

    #[test]
    fn each_every_frame_job_has_its_schedule() {
        assert_eq!(jobs_in(First), ["wipe tables"], "wrong jobs in First");
        assert_eq!(jobs_in(PreUpdate), ["take orders"], "wrong jobs in PreUpdate");
        assert_eq!(jobs_in(Update), ["cook"], "wrong jobs in Update");
        assert_eq!(jobs_in(PostUpdate), ["garnish"], "wrong jobs in PostUpdate");
        assert_eq!(jobs_in(Last), ["wash up"], "wrong jobs in Last");
    }

    #[test]
    fn two_frames_at_the_restaurant() {
        let mut app = App::new();
        kitchen(&mut app);
        app.update();
        app.update();
        let frame = ["wipe tables", "take orders", "cook", "garnish", "wash up"];
        let mut day = vec!["unlock doors", "light stoves", "write menu"];
        day.extend(frame);
        day.extend(frame);
        assert_eq!(app.world().resource::<Log>().0, day, "the day ran out of order");
    }
}
