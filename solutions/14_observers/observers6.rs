//! observers6 -- "Spilled Gold"
//!
//! The dungeon taxes treasure, so it always knows how much gold is being carried
//! through the corridor. And when a pouch is lost, its gold spills on the floor.
//! The bookkeeping is wrong as soon as anybody swaps a pouch for a bigger one.
//!
//! `Discard<T>` and `Remove<T>` run just *before* the value goes away. Inside the
//! observer an ordinary query can still read it, one last time:
//!
//! ```ignore
//! fn last_words(gone: On<Remove<Ghost>>, ghosts: Query<&Ghost>) {
//!     let ghost = ghosts.get(gone.entity).unwrap();   // still there!
//! }
//! ```
//!
//! What happens when `Pouch(5)` is replaced by inserting `Pouch(8)`?
//!
//! 1. `Discard` runs. Queries see the old value, 5.
//! 2. `Insert` runs. Queries see the new value, 8.
//!
//! `Add` and `Remove` do not run at all: the entity had a pouch all along. So
//! `Insert` + `Discard` follow the *value*, `Add` + `Remove` follow the *presence*.
//!
//! Your mission: keep `CarriedGold` equal to the sum of all pouches, and spill the
//! gold of a pouch that is really lost (not of one that is merely swapped).
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/removal_detection.rs

use bevy::prelude::*;

#[derive(Component)]
struct Pouch(u32);

/// Always the sum of every `Pouch` in the dungeon.
#[derive(Resource, Default)]
struct CarriedGold(i64);

/// Gold lying around for the rats.
#[derive(Resource, Default)]
struct FloorGold(i64);

/// Every new value counts, also one that replaces another.
fn count_in(pouch: On<Insert<Pouch>>, pouches: Query<&Pouch>, mut carried: ResMut<CarriedGold>) {
    carried.0 += pouches.get(pouch.entity).unwrap().0 as i64;
}

/// Every old value is taken off again, just before it disappears.
fn count_out(pouch: On<Discard<Pouch>>, pouches: Query<&Pouch>, mut carried: ResMut<CarriedGold>) {
    carried.0 -= pouches.get(pouch.entity).unwrap().0 as i64;
}

/// Only runs if the entity ends up without a pouch.
fn spill(pouch: On<Remove<Pouch>>, pouches: Query<&Pouch>, mut floor: ResMut<FloorGold>) {
    floor.0 += pouches.get(pouch.entity).unwrap().0 as i64;
}

fn treasury(app: &mut App) {
    app.init_resource::<CarriedGold>()
        .init_resource::<FloorGold>()
        .add_observer(count_in)
        .add_observer(count_out)
        .add_observer(spill);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(treasury);
    let world = app.world_mut();
    let thief = world.spawn(Pouch(5)).id();
    world.entity_mut(thief).insert(Pouch(8));
    println!("carried: {}", world.resource::<CarriedGold>().0);
    world.despawn(thief);
    println!("on the floor: {}", world.resource::<FloorGold>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Two adventurers with 5 and 20 gold.
    fn build() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.add_plugins(treasury);
        let thief = app.world_mut().spawn(Pouch(5)).id();
        let knight = app.world_mut().spawn(Pouch(20)).id();
        (app, thief, knight)
    }

    fn carried(app: &App) -> i64 {
        app.world().resource::<CarriedGold>().0
    }

    fn floor(app: &App) -> i64 {
        app.world().resource::<FloorGold>().0
    }

    #[test]
    fn swapping_a_pouch_updates_the_sum() {
        let (mut app, thief, _) = build();
        assert_eq!(carried(&app), 25, "the pouches hold 5 + 20 gold");
        app.world_mut().entity_mut(thief).insert(Pouch(8));
        assert_eq!(carried(&app), 28, "the pouch of 5 was replaced by one of 8: 8 + 20");
        app.world_mut().entity_mut(thief).insert(Pouch(1));
        assert_eq!(carried(&app), 21, "the pouch of 8 was replaced by one of 1: 1 + 20");
        assert_eq!(floor(&app), 0, "swapping a pouch should not spill any gold");
    }

    #[test]
    fn a_lost_pouch_spills_its_gold() {
        let (mut app, thief, knight) = build();
        app.world_mut().entity_mut(thief).remove::<Pouch>();
        assert_eq!(carried(&app), 20, "the thief no longer carries anything");
        assert_eq!(floor(&app), 5, "the thief's 5 gold should be on the floor");

        app.world_mut().despawn(knight);
        assert_eq!(carried(&app), 0, "nobody carries anything any more");
        assert_eq!(floor(&app), 25, "a despawned knight drops his 20 gold too");
    }
}
