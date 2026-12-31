//! schedules5 -- "The Rules Lawyer"
//!
//! "First you find the coins, THEN you pay the toll!" -- "Says who?" Says nobody:
//! the rulebook forgot to mention it. On some evenings the goose ends up rich, on
//! others poor, and no one can tell why.
//!
//! Two systems are *ambiguous* when one writes data that the other reads or writes,
//! and nothing says which goes first. Bevy picks an order, and an unrelated change
//! can make it pick another. Such a bug may sleep for months. You don't have to
//! find it by reading, though: Bevy can look for you. Each schedule has its own
//! build settings:
//!
//! ```ignore
//! schedule.set_build_settings(ScheduleBuildSettings {
//!     ambiguity_detection: LogLevel::Error, // the default is `Ignore`
//!     ..default()
//! });
//! ```
//!
//! With `Error`, the schedule refuses to run while it is ambiguous, and names each
//! pair and the data they fight over. (`Warn` only logs it.) Settle each pair:
//!
//! - The order matters: declare it, with `.before()`, `.after()` or `.chain()`.
//! - It truly makes no difference: say so with `a.ambiguous_with(b)`. The two stay
//!   unordered, and Bevy stops asking.
//!
//! A sibling of this setting, `shuffle_seed: Some(n)`, makes Bevy pick another legal
//! order for each `n`. The tests use it to wake sleeping bugs.
//!
//! Your mission: turn the detector on for `Turn`, run the tests, and settle every
//! pair it reports. The rulebook says: move, then collect, then pay. The crowd may
//! clap and stomp in any order.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel};
use bevy::prelude::*;
use std::sync::Mutex;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Turn;

#[derive(Resource, Default)]
struct Square(u32);

#[derive(Resource, Default)]
struct Coins(u32);

#[derive(Resource, Default)]
struct Noise(u32);

/// Who acted, in order. Writing needs only a `Res`, so this never conflicts.
#[derive(Resource, Default)]
struct Diary(Mutex<Vec<&'static str>>);

impl Diary {
    fn note(&self, what: &'static str) {
        self.0.lock().unwrap().push(what);
    }
}

fn move_goose(mut square: ResMut<Square>) {
    square.0 += 4;
}

/// Square 4 holds 4 coins, square 8 holds 8, and so on.
fn collect_coins(square: Res<Square>, mut coins: ResMut<Coins>) {
    coins.0 += square.0;
}

/// The toll is half of all you have.
fn pay_toll(mut coins: ResMut<Coins>) {
    coins.0 /= 2;
}

fn clap(mut noise: ResMut<Noise>, diary: Res<Diary>) {
    noise.0 += 1;
    diary.note("clap");
}

fn stomp(mut noise: ResMut<Noise>, diary: Res<Diary>) {
    noise.0 += 3;
    diary.note("stomp");
}

fn goose_race(app: &mut App) {
    app.init_resource::<Square>()
        .init_resource::<Coins>()
        .init_resource::<Noise>()
        .init_resource::<Diary>();
    app.edit_schedule(Turn, |schedule| {
        schedule.set_build_settings(ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            ..default()
        });
    });
    app.add_systems(
        Turn,
        (
            (move_goose, collect_coins, pay_toll).chain(),
            // Both only add to the noise, and addition doesn't care about order.
            clap.ambiguous_with(stomp),
            stomp,
        ),
    );
}

fn main() {
    let mut app = App::new();
    goose_race(&mut app);
    for _ in 0..3 {
        app.world_mut().run_schedule(Turn);
        println!("The goose has {} coins", app.world().resource::<Coins>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::SingleThreadedExecutor;

    #[test]
    fn the_detector_is_switched_on() {
        let mut app = App::new();
        goose_race(&mut app);
        let settings = app.get_schedule(Turn).expect("no `Turn` schedule").get_build_settings();
        assert_eq!(
            settings.ambiguity_detection,
            LogLevel::Error,
            "an ambiguous `Turn` should be an error"
        );
    }

    #[test]
    fn the_rulebook_has_no_gaps() {
        let mut app = App::new();
        goose_race(&mut app);
        app.edit_schedule(Turn, |schedule| {
            let mut settings = schedule.get_build_settings();
            settings.ambiguity_detection = LogLevel::Error;
            schedule.set_build_settings(settings);
        });
        // If this panics, the message lists the pairs that are still to be settled.
        app.world_mut().run_schedule(Turn);
    }

    /// The same game, with every order you did not declare shuffled.
    fn shuffled_race(seed: u64) -> App {
        let mut app = App::new();
        goose_race(&mut app);
        app.edit_schedule(Turn, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            let mut settings = schedule.get_build_settings();
            settings.shuffle_seed = Some(seed);
            schedule.set_build_settings(settings);
        });
        app
    }

    #[test]
    fn move_then_collect_then_pay() {
        for seed in 0..64 {
            let mut app = shuffled_race(seed);
            // (0 + 4) / 2 = 2, then (2 + 8) / 2 = 5, then (5 + 12) / 2 = 8.
            for expected in [2, 5, 8] {
                app.world_mut().run_schedule(Turn);
                assert_eq!(
                    app.world().resource::<Coins>().0,
                    expected,
                    "shuffle {seed}: wrong number of coins; the rule is move, collect, pay"
                );
            }
            assert_eq!(app.world().resource::<Noise>().0, 12, "the crowd should clap and stomp");
        }
    }

    #[test]
    fn the_crowd_is_not_bossed_around() {
        let first = |seed| {
            let mut app = shuffled_race(seed);
            app.world_mut().run_schedule(Turn);
            app.world().resource::<Diary>().0.lock().unwrap()[0]
        };
        for who in ["clap", "stomp"] {
            assert!(
                (0..64).any(|seed| first(seed) == who),
                "`{who}` never comes first in 64 shuffles: `clap` and `stomp` need no order, \
                 just tell Bevy that their ambiguity is fine"
            );
        }
    }
}
