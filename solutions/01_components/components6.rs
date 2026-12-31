//! components6 -- "Dusk at the Hive"
//!
//! An `Entity` is only an ID, like a ticket number. You may copy it, keep it in
//! a list and use it much later, but the bee behind it may be gone by then.
//! Despawning frees the entity's slot. A later spawn may reuse the slot under a
//! new *generation*, so an old ID never points at the newcomer.
//!
//! `world.entity(id)` panics when the entity is gone. When that can happen, use
//! the forms that return a `Result` instead:
//!
//! ```ignore
//! if let Ok(bee) = world.get_entity(id) { /* read it */ }
//! if let Ok(mut bee) = world.get_entity_mut(id) { /* change or despawn it */ }
//! ```
//!
//! Your mission: write the evening routine. The roster was taken this morning,
//! and not every bee on it survived the day. For each ID on the roster:
//!
//! 1. A bee that no longer exists is skipped.
//! 2. A bee with worn out wings (`Wings(0)`) is despawned. Her nectar is lost.
//! 3. Any other bee empties her belly into the hive: add her `Nectar` to the
//!    hive's `Honey`, and remove the `Nectar` component from her. Some bees
//!    carry none. All of these bees go into the returned list, in roster order.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/entity/index.html

use bevy::prelude::*;

/// How many more flights a bee's wings can take.
#[derive(Component, Debug, PartialEq)]
struct Wings(u32);

/// Milligrams of nectar in a bee's belly.
#[derive(Component)]
struct Nectar(u32);

/// The hive's stores. It lives on the hive entity.
#[derive(Component)]
struct Honey(u32);

/// Runs the evening routine and returns the bees that are still alive.
fn dusk(world: &mut World, hive: Entity, roster: &[Entity]) -> Vec<Entity> {
    let mut survivors = Vec::new();
    let mut harvest = 0;

    for &id in roster {
        let Ok(mut bee) = world.get_entity_mut(id) else {
            continue;
        };
        if bee.get::<Wings>() == Some(&Wings(0)) {
            bee.despawn();
            continue;
        }
        if let Some(nectar) = bee.get::<Nectar>() {
            harvest += nectar.0;
            bee.remove::<Nectar>();
        }
        survivors.push(id);
    }

    let mut hive = world.entity_mut(hive);
    let stored = hive.get::<Honey>().map_or(0, |honey| honey.0);
    hive.insert(Honey(stored + harvest));
    survivors
}

fn main() {
    let mut world = World::new();
    let hive = world.spawn(Honey(0)).id();
    let maya = world.spawn((Wings(3), Nectar(30))).id();
    let gus = world.spawn((Wings(0), Nectar(10))).id();
    let lost = world.spawn(Wings(5)).id();
    world.despawn(lost);

    let survivors = dusk(&mut world, hive, &[maya, gus, lost]);
    let honey = world.get::<Honey>(hive).map(|honey| honey.0);
    println!("Still buzzing: {survivors:?}. Honey in store: {honey:?}");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn honey(world: &World, hive: Entity) -> u32 {
        world.get::<Honey>(hive).expect("the hive lost its Honey").0
    }

    #[test]
    fn healthy_bees_unload_their_nectar() {
        let mut world = World::new();
        let hive = world.spawn(Honey(100)).id();
        let maya = world.spawn((Wings(3), Nectar(30))).id();
        let flip = world.spawn((Wings(1), Nectar(12))).id();
        let willi = world.spawn(Wings(9)).id();

        let survivors = dusk(&mut world, hive, &[maya, flip, willi]);

        assert_eq!(survivors, [maya, flip, willi], "all three are healthy");
        assert_eq!(honey(&world, hive), 142, "100 in store plus 30 and 12");
        assert!(world.get::<Nectar>(maya).is_none(), "Maya still has nectar");
        assert!(world.get::<Nectar>(flip).is_none(), "Flip still has nectar");
    }

    #[test]
    fn worn_out_bees_are_despawned() {
        let mut world = World::new();
        let hive = world.spawn(Honey(0)).id();
        let gus = world.spawn((Wings(0), Nectar(10))).id();

        let survivors = dusk(&mut world, hive, &[gus]);

        assert!(survivors.is_empty(), "Gus did not survive the evening");
        assert!(world.get_entity(gus).is_err(), "Gus should be despawned");
        assert_eq!(honey(&world, hive), 0, "Gus's nectar is lost");
    }

    #[test]
    fn missing_bees_are_skipped() {
        let mut world = World::new();
        let hive = world.spawn(Honey(0)).id();
        let lost = world.spawn((Wings(5), Nectar(50))).id();
        world.despawn(lost);
        // The newcomer may move into the lost bee's slot, but has her own ID.
        let newcomer = world.spawn((Wings(5), Nectar(7))).id();
        assert_ne!(lost, newcomer);

        let survivors = dusk(&mut world, hive, &[lost]);

        assert!(survivors.is_empty(), "a missing bee is not a survivor");
        assert_eq!(honey(&world, hive), 0, "the newcomer is not on the roster");
        assert!(world.get::<Nectar>(newcomer).is_some());
    }
}
