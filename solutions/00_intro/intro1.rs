//! intro1 -- "The Gremlin in the Schedule"
//!
//! Welcome to Bevy Rustling! Bevy is a game engine built around ECS:
//!
//! * `World`     -- the big box that holds all your game data.
//! * `Entity`    -- just an ID ("thing number 42").
//! * `Component` -- a piece of data stuck onto an entity (position, health, ...).
//! * `System`    -- a plain Rust function that reads and changes that data.
//! * `App`       -- owns the World and decides which systems run, and when.
//!
//! This app adds one friendly system to the `Startup` schedule, which runs once
//! when the app begins. Unfortunately a gremlin snuck a second one in, and it
//! crashes the game before anyone can play it.
//!
//! Your mission: evict the gremlin so the app greets you and exits cleanly.
//! The friendly greeting must stay on the `Startup` schedule.
//! (There is no window here: every exercise is "headless" and runs in your terminal.)

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// A note left behind by the greeting, so the tests know it really happened.
#[derive(Resource)]
struct Greeted;

fn wake_up(mut commands: Commands) {
    commands.insert_resource(Greeted);
    println!("Good morning, World! The ECS is up and running.");
}

fn gremlin() {
    panic!("Hee hee! The gremlin strikes again!");
}

fn schedule_systems(app: &mut App) {
    // Systems are only run if you schedule them. The gremlin stays unemployed.
    app.add_systems(Startup, wake_up);
}

fn main() {
    let mut app = App::new();
    // The bare minimum plugins, told to run one frame and then quit.
    app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
    schedule_systems(&mut app);
    app.run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_greets_you_without_crashing() {
        let mut app = App::new();
        schedule_systems(&mut app);
        app.update();
        assert!(
            app.world().contains_resource::<Greeted>(),
            "evict only the gremlin: `wake_up` must still be scheduled in `Startup`"
        );
    }
}
