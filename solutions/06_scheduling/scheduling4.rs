//! scheduling4 -- "Stations!"
//!
//! The brigade has grown. Each station registers its own systems, and no cook
//! wants to know the names of everyone else's. A `SystemSet` is a label for a
//! group of systems: order the labels once, and every member obeys.
//!
//! ```ignore
//! #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
//! enum Day { Morning, Evening }
//!
//! app.configure_sets(Update, (Day::Morning, Day::Evening).chain()); // order the sets
//! app.add_systems(Update, (yawn, stretch).in_set(Day::Morning));    // join a set
//! ```
//!
//! Your mission: all prepping happens before any cooking, and all cooking
//! before any serving. Inside one station, any order is fine. Other cooks may
//! join a station later, so use the `KitchenSet` labels. Everything stays in
//! `Update`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum KitchenSet {
    Prep,
    Cook,
    Serve,
}

/// Every job writes a line in the kitchen log.
#[derive(Resource, Default)]
struct Log(Vec<&'static str>);

fn chop(mut log: ResMut<Log>) {
    log.0.push("prep: chop");
}
fn peel(mut log: ResMut<Log>) {
    log.0.push("prep: peel");
}
fn fry(mut log: ResMut<Log>) {
    log.0.push("cook: fry");
}
fn boil(mut log: ResMut<Log>) {
    log.0.push("cook: boil");
}
fn plate(mut log: ResMut<Log>) {
    log.0.push("serve: plate");
}
fn ring_bell(mut log: ResMut<Log>) {
    log.0.push("serve: bell");
}

fn serving_station(app: &mut App) {
    app.add_systems(Update, (plate, ring_bell).in_set(KitchenSet::Serve));
}

fn cooking_station(app: &mut App) {
    app.add_systems(Update, (fry, boil).in_set(KitchenSet::Cook));
}

fn prep_station(app: &mut App) {
    app.add_systems(Update, (chop, peel).in_set(KitchenSet::Prep));
}

fn kitchen(app: &mut App) {
    app.init_resource::<Log>();
    app.configure_sets(
        Update,
        (KitchenSet::Prep, KitchenSet::Cook, KitchenSet::Serve).chain(),
    );
    serving_station(app);
    cooking_station(app);
    prep_station(app);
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
    fn guest_prep(mut log: ResMut<Log>) {
        log.0.push("prep: guest");
    }
    fn guest_cook(mut log: ResMut<Log>) {
        log.0.push("cook: guest");
    }
    fn guest_serve(mut log: ResMut<Log>) {
        log.0.push("serve: guest");
    }

    fn stations(log: &[&'static str]) -> Vec<&'static str> {
        log.iter().map(|line| line.split(':').next().unwrap()).collect()
    }

    #[test]
    fn the_stations_work_in_order() {
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.world_mut().run_schedule(Update);
            let log = &app.world().resource::<Log>().0;
            assert_eq!(log.len(), 6, "all six jobs should be done once, in `Update`: {log:?}");
            assert_eq!(
                stations(log),
                ["prep", "prep", "cook", "cook", "serve", "serve"],
                "shuffle {seed}: the stations got in each other's way: {log:?}"
            );
        }
    }

    #[test]
    fn new_cooks_only_need_to_name_their_station() {
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.add_systems(
                Update,
                (
                    guest_serve.in_set(KitchenSet::Serve),
                    guest_cook.in_set(KitchenSet::Cook),
                    guest_prep.in_set(KitchenSet::Prep),
                ),
            );
            app.world_mut().run_schedule(Update);
            let log = &app.world().resource::<Log>().0;
            assert_eq!(
                stations(log),
                ["prep", "prep", "prep", "cook", "cook", "cook", "serve", "serve", "serve"],
                "shuffle {seed}: a guest cook who joined a `KitchenSet` was out of turn: {log:?}"
            );
        }
    }
}
