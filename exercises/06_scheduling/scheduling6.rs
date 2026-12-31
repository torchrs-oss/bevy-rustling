//! scheduling6 -- "The Silent Bell"
//!
//! `.chain()` is strict: every station waits for the one before it, even a
//! porter with a mop who needs nothing from the cooks.
//!
//! `.chain_weak()` keeps an order only between systems that *conflict*: one
//! writes data the other reads or writes (systems using `Commands` count too).
//! Everyone else is free to run in any order, even in parallel.
//!
//! The catch: Bevy only sees the access written in system parameters. The cook's
//! bell here is an `AtomicBool`, rung through a shared `Res`. To Bevy, ringing
//! it and listening for it are two harmless reads. For a hidden dependency like
//! that, you still have to add a strict rule such as `.after(..)` yourself.
//!
//! Your mission: stop making unrelated cooks wait for each other, without ever
//! letting the waiter miss the bell.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.IntoScheduleConfigs.html#method.chain_weak

use bevy::prelude::*;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum Station {
    Prep,
    Cook,
    Pass,
}

/// Who did what, in order. The `Mutex` lets systems write with only a `Res`.
#[derive(Resource, Default)]
struct Diary(Mutex<Vec<&'static str>>);

impl Diary {
    fn note(&self, what: &'static str) {
        self.0.lock().unwrap().push(what);
    }
}

#[derive(Resource, Default)]
struct Board(Vec<&'static str>);

#[derive(Resource, Default)]
struct Bell(AtomicBool);

fn chop(mut board: ResMut<Board>, diary: Res<Diary>) {
    board.0.push("onion");
    diary.note("chop");
}

fn fry(mut board: ResMut<Board>, diary: Res<Diary>) {
    board.0.pop();
    diary.note("fry");
}

fn ring_when_ready(bell: Res<Bell>, diary: Res<Diary>) {
    bell.0.store(true, Ordering::SeqCst);
    diary.note("ring");
}

fn carry_out(bell: Res<Bell>, diary: Res<Diary>) {
    if bell.0.load(Ordering::SeqCst) {
        diary.note("carry out");
    } else {
        diary.note("missed the bell");
    }
}

fn kitchen(app: &mut App) {
    app.init_resource::<Diary>()
        .init_resource::<Board>()
        .init_resource::<Bell>();
    // TODO: order the stations weakly instead of strictly, then add the one
    // strict rule that Bevy cannot work out for itself.
    app.configure_sets(Update, (Station::Prep, Station::Cook, Station::Pass).chain());
    app.add_systems(
        Update,
        (
            chop.in_set(Station::Prep),
            (fry, ring_when_ready).in_set(Station::Cook),
            carry_out.in_set(Station::Pass),
        ),
    );
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.update();
    println!("{:?}", app.world().resource::<Diary>().0.lock().unwrap());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{ScheduleBuildSettings, SingleThreadedExecutor};

    /// Builds the kitchen, then shuffles every order in `Update` that you did
    /// not declare. The same seed always gives the same shuffle.
    fn shuffled_kitchen(seed: u64) -> App {
        let mut app = App::new();
        kitchen(&mut app);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule.set_build_settings(ScheduleBuildSettings {
                shuffle_seed: Some(seed),
                ..default()
            });
        });
        app
    }

    // Extra cooks who only know the names of the stations.
    fn wash_leeks(mut board: ResMut<Board>, diary: Res<Diary>) {
        board.0.push("leek");
        diary.note("wash leeks");
    }
    fn inspect_board(_board: Res<Board>, diary: Res<Diary>) {
        diary.note("inspect board");
    }
    fn mop_floor(diary: Res<Diary>) {
        diary.note("mop");
    }

    fn diary_of(seed: u64) -> Vec<&'static str> {
        let mut app = shuffled_kitchen(seed);
        app.add_systems(Update, (inspect_board, mop_floor).in_set(Station::Pass));
        app.add_systems(Update, wash_leeks.in_set(Station::Prep));
        app.update();
        app.world().resource::<Diary>().0.lock().unwrap().clone()
    }

    fn before(diary: &[&str], first: &str, then: &str) -> bool {
        let at = |what| diary.iter().position(|line| *line == what);
        at(first).expect(first) < at(then).expect(then)
    }

    #[test]
    fn whoever_depends_on_someone_waits_for_them() {
        for seed in 0..64 {
            let diary = diary_of(seed);
            assert!(
                diary.contains(&"carry out"),
                "shuffle {seed}: the waiter listened before the bell rang: {diary:?}"
            );
            for (first, then) in [
                ("chop", "fry"),
                ("wash leeks", "fry"),
                ("fry", "inspect board"),
            ] {
                assert!(
                    before(&diary, first, then),
                    "shuffle {seed}: `{first}` must happen before `{then}`: {diary:?}"
                );
            }
        }
    }

    #[test]
    fn nobody_waits_without_a_reason() {
        assert!(
            (0..64).any(|seed| before(&diary_of(seed), "mop", "chop")),
            "the porter in `Station::Pass` shares nothing with `chop`, yet always waits \
             for it: the stations are ordered too strictly"
        );
    }
}
