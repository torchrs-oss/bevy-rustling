//! systems2 -- "An Attic Full of Tocks"
//!
//! Tock moves! But something is very wrong: every tick of the clock, another
//! brand new Tock appears, and none of them has a heartbeat.
//!
//! Each system is added to a schedule, and the schedule decides *when* it runs:
//!
//! * `Startup` -- once, during the very first `app.update()`, before `Update`.
//!                Perfect for building things.
//! * `Update`  -- once on every `app.update()`, the first one included.
//!                Perfect for things that keep happening.
//!
//! ```ignore
//! app.add_systems(Startup, build_the_stage)
//!     .add_systems(Update, dance);
//! ```
//!
//! Your mission: build exactly one Tock, and let its heart tick every frame.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/startup_system.rs

use bevy::prelude::*;

/// Counts the heartbeats of one automaton.
#[derive(Component)]
struct Heart {
    ticks: u32,
}

fn build_tock(mut commands: Commands) {
    println!("Assembling one automaton...");
    commands.spawn(Heart { ticks: 0 });
}

fn heartbeat(mut hearts: Query<&mut Heart>) {
    for mut heart in &mut hearts {
        heart.ticks += 1;
        println!("tick {}", heart.ticks);
    }
}

fn assemble(app: &mut App) {
    // TODO: these two systems are in the wrong schedules.
    app.add_systems(Startup, heartbeat);
    app.add_systems(Update, build_tock);
}

fn main() {
    let mut app = App::new();
    assemble(&mut app);
    for _frame in 0..3 {
        app.update();
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_tock_is_built_and_its_heart_beats_every_frame() {
        let mut app = App::new();
        assemble(&mut app);

        let mut frames = 0;
        for target in [1, 5] {
            while frames < target {
                app.update();
                frames += 1;
            }
            let world = app.world_mut();
            let ticks: Vec<u32> = world.query::<&Heart>().iter(world).map(|h| h.ticks).collect();
            assert_eq!(ticks.len(), 1, "there should be exactly one Tock, ever");
            assert_eq!(ticks[0], target, "the heart should beat once in every frame");
        }
    }
}
