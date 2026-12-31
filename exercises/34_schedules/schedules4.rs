//! schedules4 -- "The Antique Dice Cup"
//!
//! Somebody brought an antique dice cup, and it is a fussy thing: whatever you put
//! in can only be taken out by the same *thread*. (Real libraries do this too: many
//! old C libraries, and everything that uses `thread_local!`.) So far, the cup has
//! come up empty all evening.
//!
//! Who decides which thread a system runs on? The schedule's *executor*:
//!
//! - `MultiThreadedExecutor` is the default. It hands systems to a pool of worker
//!   threads, and runs those that don't conflict at the same time. Good for big
//!   schedules with real work in them.
//! - `SingleThreadedExecutor` runs one system after another on the thread that
//!   called the schedule. No parallelism, but no handing over either, so it is often
//!   the faster one for a tiny schedule that runs many times per frame.
//!
//! Each schedule has its own, and you can swap it:
//!
//! ```ignore
//! app.edit_schedule(MyLabel, |schedule| {
//!     schedule.set_executor(SingleThreadedExecutor::new());
//! });
//! ```
//!
//! One warning: a single thread does not replace `.before()` and `.chain()`. Systems
//! you left unordered still run in an order that *Bevy* picks.
//!
//! Your mission: get all the dice out of the cup again. Only the schedule that uses
//! the cup may give up its worker threads. The other one should keep all it can get.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.SystemExecutor.html

use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
use bevy::prelude::*;

/// One turn: tiny, and it uses the antique cup.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Turn;

/// Hundreds of spectators, each busy with their own snacks.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Audience;

/// The antique. You can't change how it works.
mod antique_cup {
    use std::cell::RefCell;

    thread_local! {
        static DICE: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    pub fn put_in(die: u32) {
        DICE.with_borrow_mut(|dice| dice.push(die));
    }

    /// Takes all the dice out and adds them up.
    pub fn tip_out() -> u32 {
        DICE.with_borrow_mut(|dice| dice.drain(..).sum())
    }
}

#[derive(Resource, Default)]
struct Goose(u32);

#[derive(Resource, Default)]
struct Popcorn(u32);

#[derive(Resource, Default)]
struct Lemonade(u32);

fn add_bonus_die() {
    antique_cup::put_in(1);
}

fn waddle(mut goose: ResMut<Goose>) {
    goose.0 += antique_cup::tip_out();
}

fn munch(mut popcorn: ResMut<Popcorn>) {
    popcorn.0 += 1;
}

fn slurp(mut lemonade: ResMut<Lemonade>) {
    lemonade.0 += 1;
}

fn game_night(app: &mut App) {
    app.init_resource::<Goose>()
        .init_resource::<Popcorn>()
        .init_resource::<Lemonade>()
        .add_systems(Turn, (add_bonus_die, waddle).chain())
        .add_systems(Audience, (munch, slurp));
    // TODO: whoever puts dice into the cup and whoever takes them out must be on the same
    // thread. Give the schedule that needs it another executor.
}

/// The player drops two dice into the cup, then the turn is played.
fn take_turn(world: &mut World, dice: [u32; 2]) {
    for die in dice {
        antique_cup::put_in(die);
    }
    world.run_schedule(Turn);
}

fn main() {
    let mut app = App::new();
    game_night(&mut app);
    for dice in [[3, 4], [6, 1]] {
        take_turn(app.world_mut(), dice);
        app.world_mut().run_schedule(Audience);
        println!("The goose is on square {}", app.world().resource::<Goose>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::{ThreadId, current};

    #[test]
    fn the_goose_moves_by_everything_in_the_cup() {
        let mut app = App::new();
        game_night(&mut app);
        take_turn(app.world_mut(), [3, 4]);
        assert_eq!(
            app.world().resource::<Goose>().0,
            8,
            "3 + 4 and a bonus of 1 went into the cup, but `waddle` did not get them all out: \
             it ran on another thread than the player"
        );
        take_turn(app.world_mut(), [6, 1]);
        assert_eq!(app.world().resource::<Goose>().0, 16, "the second turn went wrong");
    }

    /// The threads that systems of one schedule ran on.
    #[derive(Resource, Default)]
    struct Threads(Vec<ThreadId>);

    fn note_thread(mut threads: ResMut<Threads>) {
        threads.0.push(current().id());
    }

    fn threads_of(label: impl ScheduleLabel + Clone) -> Vec<ThreadId> {
        let mut app = App::new();
        game_night(&mut app);
        app.init_resource::<Threads>();
        app.add_systems(label.clone(), (note_thread, note_thread, note_thread));
        for _ in 0..5 {
            app.world_mut().run_schedule(label.clone());
        }
        let threads = app.world_mut().remove_resource::<Threads>().unwrap();
        assert_eq!(threads.0.len(), 15);
        threads.0
    }

    #[test]
    fn every_system_of_a_turn_stays_on_the_calling_thread() {
        assert!(
            threads_of(Turn).iter().all(|thread| *thread == current().id()),
            "a system in `Turn` ran on a worker thread: `Turn` still has a multi-threaded executor"
        );
    }

    #[test]
    fn the_audience_is_spread_over_worker_threads() {
        assert!(
            threads_of(Audience).iter().all(|thread| *thread != current().id()),
            "the `Audience` ran on the calling thread instead of the workers: that \
             schedule should keep its multi-threaded executor"
        );
    }
}
