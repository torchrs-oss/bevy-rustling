//! performance3 -- "Many Feet, Many Baskets"
//!
//! The Queen wants a new tunnel. A thousand ants stand ready, yet only one digs at a
//! time, because an ordinary `for` loop runs on a single CPU core.
//!
//! `par_iter` / `par_iter_mut` cut a query into *batches* and share them out over
//! all cores:
//!
//! ```ignore
//! ants.par_iter_mut()
//!     .batching_strategy(BatchingStrategy::fixed(100)) // optional
//!     .for_each(|(mut hunger, size)| hunger.0 += size.0);
//! ```
//!
//! The closure runs on many threads at once, so it cannot change captured variables:
//! no `total += 1`, and no `Commands`. There is a tool for each:
//!
//! * `for_each_init(|| make(), |mine, item| ..)` calls the first closure once per
//!   batch. Collect into `mine`, and nobody has to wait for anybody.
//! * The system parameter `ParallelCommands` lends you `Commands` for a moment:
//!   `par_commands.command_scope(|mut commands| { .. })`.
//!
//! Handing out batches has a cost, so for cheap work on few entities a plain loop
//! wins. The order of items, and of the commands, is up to the threads.
//!
//! Your mission: make `dig` parallel, in batches of `BATCH` ants. Every batch takes
//! *one* basket. The outcome must be the same as that of the loop.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/parallel_query.rs

use bevy::ecs::batching::BatchingStrategy;
use bevy::prelude::*;
use std::collections::HashSet;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread::{ThreadId, current};
use std::time::Duration;

const BATCH: usize = 100;

#[derive(Component)]
struct Strength(u32);

#[derive(Component, Debug, PartialEq)]
struct Stamina(u32);

/// This ant has dug enough for today.
#[derive(Component)]
struct Resting;

// The `Pile` is given, at the bottom of this file. `pile.take_basket()` hands you a
// `Basket`: add to its `grains`. When it is dropped, it empties itself onto the pile.

fn dig(
    mut ants: Query<(Entity, &Strength, &mut Stamina), Without<Resting>>,
    pile: Res<Pile>,
    par_commands: ParallelCommands,
) {
    ants.par_iter_mut()
        .batching_strategy(BatchingStrategy::fixed(BATCH))
        .for_each_init(
            // Once per batch...
            || pile.take_basket(),
            // ...and once per ant.
            |basket, (ant, strength, mut stamina)| {
                basket.grains += strength.0;
                stamina.0 -= 1;
                if stamina.0 == 0 {
                    par_commands.command_scope(|mut commands| {
                        commands.entity(ant).insert(Resting);
                    });
                }
            },
        );
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Pile>().add_systems(Update, dig);
    app.world_mut()
        .spawn_batch((0..1000).map(|i| (Strength(i % 7), Stamina(1 + i % 3))));
    app.update();
    let pile = app.world().resource::<Pile>();
    println!("{:?} grains in {:?} baskets", pile.grains, pile.baskets);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----

/// The pile outside the nest. Atomics can be changed through a shared reference.
#[derive(Resource, Default)]
struct Pile {
    grains: AtomicU32,
    baskets: AtomicU32,
    crew: Mutex<Crew>,
    arrival: Condvar,
}

/// The threads that have taken a basket so far.
#[derive(Default)]
struct Crew {
    threads: HashSet<ThreadId>,
    gave_up: bool,
}

impl Pile {
    fn take_basket(&self) -> Basket<'_> {
        self.baskets.fetch_add(1, Ordering::Relaxed);
        if cfg!(test) {
            self.wait_for_company();
        }
        Basket { pile: self, grains: 0 }
    }

    /// The first digger waits until another thread takes a basket as well. In a loop on
    /// one thread that never happens, and after a few seconds she gives up.
    fn wait_for_company(&self) {
        let mut crew = self.crew.lock().unwrap();
        crew.threads.insert(current().id());
        self.arrival.notify_all();
        let alone = |crew: &mut Crew| crew.threads.len() < 2 && !crew.gave_up;
        let patience = Duration::from_secs(5);
        crew = self.arrival.wait_timeout_while(crew, patience, alone).unwrap().0;
        crew.gave_up = crew.threads.len() < 2;
    }
}

/// Collects grains, and is emptied onto the pile when it is dropped.
struct Basket<'a> {
    pile: &'a Pile,
    grains: u32,
}

impl Drop for Basket<'_> {
    fn drop(&mut self) {
        self.pile.grains.fetch_add(self.grains, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::tasks::{ComputeTaskPool, TaskPoolBuilder};

    fn colony() -> (App, Vec<Entity>) {
        // The same number of threads on every computer, even one with a single core.
        ComputeTaskPool::get_or_init(|| TaskPoolBuilder::new().num_threads(4).build());
        let mut app = App::new();
        app.init_resource::<Pile>().add_systems(Update, dig);
        let ants = app
            .world_mut()
            .spawn_batch((0..1000).map(|i| (Strength(i % 7), Stamina(1 + i % 3))))
            .collect();
        (app, ants)
    }

    #[test]
    fn every_batch_takes_one_basket() {
        let (mut app, _) = colony();
        app.update();
        let baskets = app.world().resource::<Pile>().baskets.load(Ordering::Relaxed);
        assert_ne!(baskets, 1, "one basket: a single worker did all the digging");
        assert_ne!(baskets, 1000, "every ant took her own basket: share it within a batch");
        assert_eq!(baskets, 10, "1000 ants in batches of {BATCH} need 10 baskets");
        let threads = app.world().resource::<Pile>().crew.lock().unwrap().threads.len();
        assert!(threads > 1, "one thread took all the baskets: the batches should run in parallel");
    }

    #[test]
    fn the_outcome_is_the_same_as_that_of_a_loop() {
        let (mut app, ants) = colony();
        let mut grains = 0;
        for day in 1..=3 {
            app.update();
            for (i, &ant) in ants.iter().enumerate() {
                let (strength, stamina) = (i as u32 % 7, 1 + i as u32 % 3);
                if stamina >= day {
                    grains += strength;
                }
                let ant = app.world().entity(ant);
                assert_eq!(
                    ant.get::<Stamina>(),
                    Some(&Stamina(stamina.saturating_sub(day))),
                    "day {day}: digging costs 1 stamina, resting costs nothing"
                );
                assert_eq!(
                    ant.contains::<Resting>(),
                    stamina <= day,
                    "day {day}: exactly the ants without stamina should be resting"
                );
            }
            assert_eq!(
                app.world().resource::<Pile>().grains.load(Ordering::Relaxed),
                grains,
                "day {day}: grains were lost or counted twice"
            );
        }
    }
}
