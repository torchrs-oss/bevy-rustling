//! performance2 -- "A Thousand Eggs"
//!
//! Tonight a thousand eggs hatch at once. The nurses do it the slow way: they carry
//! out an egg, put it down, fetch it again to add some energy, put it down, fetch it
//! once more to assign a bunk...
//!
//! You now know what that costs: every `insert` of a new component moves the ant to
//! another archetype and another table. Those half-finished stops, `[Ant]` and
//! `[Ant, Energy]`, also never go away. An archetype, once created, stays in the
//! `World` even when it is empty, and every query that matches it keeps it on its
//! list. Two rules follow:
//!
//! * Spawn an entity *complete*, with one bundle.
//! * To spawn many of the same kind, hand over the whole crowd at once:
//!
//! ```ignore
//! commands.spawn_batch((0..3).map(|i| (Egg, Size(i))));
//! ```
//!
//! `spawn_batch` takes any iterator of bundles (or a `Vec`, or an array). It looks up
//! the archetype once and makes room for everybody before the first one moves in,
//! while single spawns make the table grow, and be copied, again and again.
//! (The iterator is used later, when the command is applied, so it must own its data.)
//!
//! Your mission: hatch the same thousand ants without half-finished archetypes and
//! without a table that has to grow.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html#method.spawn_batch

use bevy::prelude::*;

const EGGS: u32 = 1000;

#[derive(Component)]
struct Ant;

#[derive(Component, Debug, PartialEq)]
struct Energy(u32);

/// Every ant has a bunk of her own, numbered from 0.
#[derive(Component)]
struct Bunk(u32);

fn hatch(mut commands: Commands) {
    // TODO: spawn complete ants, all in one go.
    for number in 0..EGGS {
        let ant = commands.spawn(Ant).id();
        commands.entity(ant).insert(Energy(100));
        commands.entity(ant).insert(Bunk(number));
    }
}

/// Prints every archetype that has ants, or was made for ants.
fn inspect_nest(world: &World) {
    let ant = world.component_id::<Ant>().unwrap();
    for archetype in world.archetypes().iter().filter(|a| a.contains(ant)) {
        println!(
            "{:?}: {} components, {} ants",
            archetype.id(),
            archetype.component_count(),
            archetype.len()
        );
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, hatch);
    app.update();
    inspect_nest(app.world());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn hatched() -> App {
        let mut app = App::new();
        app.add_systems(Startup, hatch);
        app.update();
        app
    }

    #[test]
    fn every_egg_hatches() {
        let mut app = hatched();
        let world = app.world_mut();
        let mut ants = world.query_filtered::<(&Energy, &Bunk), With<Ant>>();
        let mut bunks = Vec::new();
        for (energy, bunk) in ants.iter(world) {
            assert_eq!(energy, &Energy(100), "ants hatch with 100 energy");
            bunks.push(bunk.0);
        }
        bunks.sort();
        assert!(
            bunks.into_iter().eq(0..EGGS),
            "there should be one ant for every bunk from 0 to {}",
            EGGS - 1
        );
    }

    #[test]
    fn no_half_finished_archetypes_are_left_behind() {
        let app = hatched();
        let world = app.world();
        let ant = world.component_id::<Ant>().expect("no ant ever hatched");
        let sizes: Vec<usize> = world
            .archetypes()
            .iter()
            .filter(|archetype| archetype.contains(ant))
            .map(|archetype| archetype.component_count())
            .collect();
        assert_eq!(
            sizes,
            [3],
            "all ants are alike, so there should be one ant archetype, with 3 components. \
             These are the component counts of all the ant archetypes that were created"
        );
    }

    #[test]
    fn the_table_never_has_to_grow() {
        let mut app = hatched();
        let world = app.world_mut();
        let mut ants = world.query_filtered::<Entity, With<Bunk>>();
        let ant = ants.iter(world).next().expect("no ant has a bunk");
        let table = world.entity(ant).archetype().table_id();
        let capacity = world.storages().tables[table].capacity();

        // The same crowd in a fresh nest, announced up front.
        let mut fresh = World::new();
        let crowd = (0..EGGS).map(|number| (Ant, Energy(100), Bunk(number)));
        let ant = fresh.spawn_batch(crowd).next().unwrap();
        let table = fresh.entity(ant).archetype().table_id();
        let needed = fresh.storages().tables[table].capacity();
        assert_eq!(
            capacity, needed,
            "the table has room for {capacity} ants instead of {needed}: it was enlarged \
             again and again instead of being told up front that {EGGS} ants are coming"
        );
    }
}
