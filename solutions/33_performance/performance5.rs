//! performance5 -- "Whole Columns at Once"
//!
//! The colony has bought a treadmill. It is wide enough for hundreds of ants, and
//! starting it is the expensive part. The ants step onto it one by one.
//!
//! A table keeps each component in one unbroken array. A normal query shows you
//! that array item by item; a *contiguous* query hands you the whole slice, one per
//! table. Loops over slices are what compilers turn into SIMD code, which handles
//! several values per instruction.
//!
//! ```ignore
//! for (mut hunger, size) in query.contiguous_iter_mut().unwrap() {
//!     // `size` is a `&[Size]`; `hunger` dereferences to a `&mut [Hunger]`.
//!     // Same length, same order: index 3 is the same ant in both.
//! }
//! ```
//!
//! There is a condition: the query must be *dense*, that is, everything it mentions,
//! filters included, must be stored in tables. A sparse set has no column to lend
//! you. If the query is not dense, you get a `QueryNotDenseError` instead of slices.
//!
//! Your mission: start the treadmill once per table instead of once per ant. Resting
//! ants stay in bed. Then deal with what `Resting` does to your query. It changes
//! only twice a day, so was its storage a good choice?
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/contiguous_query.rs

use bevy::prelude::*;

#[derive(Component, Clone, Debug, PartialEq)]
struct Energy(f32);

#[derive(Component, Clone)]
struct Load(f32);

/// Soldiers wear armour, so they live in a table of their own.
#[derive(Component)]
struct Armour;

/// Goes on at dusk and off at dawn. That is rare, so a table is fine, and it keeps
/// every query that filters on it dense.
#[derive(Component)]
struct Resting;

#[derive(Resource, Default)]
struct Treadmill {
    starts: usize,
}

impl Treadmill {
    fn run(&mut self, energy: &mut [Energy], load: &[Load]) {
        assert_eq!(energy.len(), load.len());
        self.starts += 1;
        for (energy, load) in energy.iter_mut().zip(load) {
            energy.0 -= 1.0 + load.0 * 0.5;
        }
    }
}

fn exercise(
    mut ants: Query<(&mut Energy, &Load), Without<Resting>>,
    mut treadmill: ResMut<Treadmill>,
) {
    // One round per table.
    for (mut energy, load) in ants.contiguous_iter_mut().unwrap() {
        treadmill.run(&mut energy, load);
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Treadmill>().add_systems(Update, exercise);
    app.world_mut()
        .spawn_batch(vec![(Energy(50.0), Load(2.0)); 300]);
    app.update();
    let starts = app.world().resource::<Treadmill>().starts;
    println!("300 ants exercised, the treadmill was started {starts} time(s)");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn gym() -> App {
        let mut app = App::new();
        app.init_resource::<Treadmill>().add_systems(Update, exercise);
        app
    }

    #[test]
    fn the_treadmill_starts_once_per_table() {
        let mut app = gym();
        let world = app.world_mut();
        world.spawn_batch((0..200).map(|i| (Energy(100.0), Load(i as f32))));
        app.update();
        assert_eq!(
            app.world().resource::<Treadmill>().starts,
            1,
            "200 workers share one table, so one start is enough"
        );

        let world = app.world_mut();
        world.spawn_batch((0..100).map(|i| (Energy(100.0), Load(i as f32), Armour)));
        #[derive(Component)]
        struct Guest;
        world.spawn_batch((0..50).map(|i| (Energy(100.0), Load(i as f32), Guest)));
        world.resource_mut::<Treadmill>().starts = 0;
        app.update();
        assert_eq!(
            app.world().resource::<Treadmill>().starts,
            3,
            "workers, soldiers and guests live in three tables: that takes three starts"
        );
    }

    #[test]
    fn everybody_exercises_except_resting_ants() {
        let mut app = gym();
        let world = app.world_mut();
        let light = world.spawn((Energy(20.0), Load(0.0))).id();
        let heavy = world.spawn((Energy(20.0), Load(6.0))).id();
        let soldier = world.spawn((Energy(20.0), Load(2.0), Armour)).id();
        let sleeper = world.spawn((Energy(20.0), Load(2.0), Resting)).id();
        app.update();

        let energy = |app: &App, ant| app.world().get::<Energy>(ant).unwrap().0;
        assert_eq!(energy(&app, light), 19.0, "no load: 1 energy per round");
        assert_eq!(energy(&app, heavy), 16.0, "a load of 6 costs 1 + 3");
        assert_eq!(energy(&app, soldier), 18.0, "soldiers exercise too");
        assert_eq!(energy(&app, sleeper), 20.0, "resting ants must not exercise");

        app.world_mut().entity_mut(sleeper).remove::<Resting>();
        app.world_mut().entity_mut(light).insert(Resting);
        app.update();
        assert_eq!(energy(&app, sleeper), 18.0, "she got up, so she exercises");
        assert_eq!(energy(&app, light), 19.0, "she went to bed");
    }
}
