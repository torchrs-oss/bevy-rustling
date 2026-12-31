//! schedules1 -- "Whose Turn Is It?"
//!
//! Game night! The Goose Race is on the table: roll the die, move your goose,
//! first one home wins. But the digital version has a bug. The goose waddles off
//! by itself, one roll per frame, before anyone has touched the die.
//!
//! `Update` is the wrong home for these systems: it runs every frame, and a turn
//! should run when a player takes one. A *schedule* is just a list of systems with
//! a name, and you can make your own. The name is a type that derives
//! `ScheduleLabel`:
//!
//! ```ignore
//! #[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
//! struct Deal;
//!
//! app.add_systems(Deal, (shuffle, hand_out).chain()); // creates the schedule
//! world.run_schedule(Deal);                           // runs it once, right now
//! ```
//!
//! Nothing runs a custom schedule for you. In return, you decide exactly when it
//! happens. When `run_schedule` returns, every system in it has finished and all
//! their commands have been applied.
//!
//! Your mission: frames alone must not move the goose; `take_turn` must.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.run_schedule

use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use std::collections::VecDeque;

/// One turn of the Goose Race.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Turn;

/// The rolls to come. A loaded die, so that we can test the game.
#[derive(Resource)]
struct Die(VecDeque<u32>);

/// What the die shows now.
#[derive(Resource, Default)]
struct Rolled(u32);

/// The square the goose stands on.
#[derive(Resource, Default)]
struct Goose(u32);

fn roll(mut die: ResMut<Die>, mut rolled: ResMut<Rolled>) {
    rolled.0 = die.0.pop_front().unwrap_or(1);
}

fn waddle(rolled: Res<Rolled>, mut goose: ResMut<Goose>) {
    goose.0 += rolled.0;
}

fn goose_race(app: &mut App) {
    app.insert_resource(Die([3, 5, 2, 6].into()))
        .init_resource::<Rolled>()
        .init_resource::<Goose>();
    // TODO: these systems belong to a turn, not to a frame.
    app.add_systems(Update, (roll, waddle).chain());
}

/// Called when a player presses the big red "ROLL" button.
fn take_turn(world: &mut World) {
    // TODO: play exactly one turn.
}

fn main() {
    let mut app = App::new();
    goose_race(&mut app);
    for _ in 0..3 {
        app.update();
        take_turn(app.world_mut());
        println!("The goose is on square {}", app.world().resource::<Goose>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    fn square(app: &App) -> u32 {
        app.world().resource::<Goose>().0
    }

    #[test]
    fn frames_do_not_move_the_goose() {
        let mut app = App::new();
        goose_race(&mut app);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            square(&app),
            0,
            "three frames went by and nobody took a turn, yet the goose moved"
        );
    }

    #[test]
    fn each_turn_moves_the_goose_once() {
        let mut app = App::new();
        goose_race(&mut app);
        // If this makes the turn panic: `roll` has to come before `waddle`, not just by luck.
        app.edit_schedule(Turn, |turn| {
            let ambiguity_detection = LogLevel::Error;
            turn.set_build_settings(ScheduleBuildSettings { ambiguity_detection, ..default() });
        });
        for (turn, expected) in [(1, 3), (2, 8), (3, 10)] {
            take_turn(app.world_mut());
            assert_eq!(
                square(&app),
                expected,
                "the goose is on the wrong square after turn {turn}"
            );
            app.update();
        }
        assert_eq!(square(&app), 10, "the goose moved between two turns");
    }

    #[derive(Resource, Default)]
    struct Honks(u32);

    #[test]
    fn house_rules_can_join_the_turn() {
        let mut app = App::new();
        goose_race(&mut app);
        app.init_resource::<Honks>();
        app.add_systems(Turn, |mut honks: ResMut<Honks>| honks.0 += 1);
        take_turn(app.world_mut());
        take_turn(app.world_mut());
        assert_eq!(
            app.world().resource::<Honks>().0,
            2,
            "a house rule added to the `Turn` schedule should run once per turn"
        );
    }
}
