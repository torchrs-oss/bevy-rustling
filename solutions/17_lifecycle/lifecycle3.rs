//! lifecycle3 -- "The Groaning Shelf"
//!
//! The oak shelf in the reading room holds a limited weight, so a dial shows its
//! load. Counting loans was easy: a loan exists or it does not. But a weight has a
//! *value*, and when a book is rebound the new value replaces the old one.
//!
//! Hooks come in two matching pairs:
//!
//! | pair                       | follows                                          |
//! |----------------------------|--------------------------------------------------|
//! | `on_add` / `on_remove`     | is the component there at all?                   |
//! | `on_insert` / `on_discard` | which *value* is there? (also runs on overwrite) |
//!
//! `on_discard` runs just *before* a value is dropped, whether it is being replaced,
//! removed or despawned. The old value can still be read inside the hook, so this
//! is the last chance to undo whatever `on_insert` did with it:
//!
//!     insert Weight(3)              on_add, on_insert (sees 3)
//!     insert Weight(5) over it      on_discard (sees 3), on_insert (sees 5)
//!     remove it                     on_discard (sees 5), on_remove (sees 5)
//!
//! Your mission: the dial only ever goes up. Write `unload` and attach it to the
//! right moment.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/index.html

use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;

/// The dial: total weight of everything on the shelf.
#[derive(Resource, Default)]
struct ShelfLoad(i32);

#[derive(Component)]
#[component(on_insert = load, on_discard = unload)]
struct Weight(i32);

fn load(mut world: DeferredWorld, context: HookContext) {
    let weight = world.get::<Weight>(context.entity).unwrap().0;
    world.resource_mut::<ShelfLoad>().0 += weight;
}

fn unload(mut world: DeferredWorld, context: HookContext) {
    let weight = world.get::<Weight>(context.entity).unwrap().0;
    world.resource_mut::<ShelfLoad>().0 -= weight;
}

fn main() {
    let mut world = World::new();
    world.init_resource::<ShelfLoad>();
    let atlas = world.spawn(Weight(3)).id();
    println!("atlas shelved: {}", world.resource::<ShelfLoad>().0);
    world.entity_mut(atlas).insert(Weight(5));
    println!("atlas rebound: {}", world.resource::<ShelfLoad>().0);
    world.despawn(atlas);
    println!("atlas pulped:  {}", world.resource::<ShelfLoad>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn reading_room() -> World {
        let mut world = World::new();
        world.init_resource::<ShelfLoad>();
        world
    }

    fn dial(world: &World) -> i32 {
        world.resource::<ShelfLoad>().0
    }

    #[test]
    fn a_rebound_book_is_weighed_once() {
        let mut world = reading_room();
        let atlas = world.spawn(Weight(3)).id();
        world.spawn(Weight(10));
        assert_eq!(dial(&world), 13, "two books of 3 and 10 are on the shelf");

        world.entity_mut(atlas).insert(Weight(5));
        assert_eq!(
            dial(&world),
            15,
            "the atlas now weighs 5 instead of 3: its old weight should leave the dial"
        );

        world.entity_mut(atlas).insert(Weight(1));
        assert_eq!(
            dial(&world),
            11,
            "the atlas lost its cover and weighs only 1"
        );
    }

    #[test]
    fn a_book_taken_away_takes_its_weight_along() {
        let mut world = reading_room();
        let atlas = world.spawn(Weight(3)).id();
        let bible = world.spawn(Weight(10)).id();

        world.entity_mut(atlas).remove::<Weight>();
        assert_eq!(dial(&world), 10, "the atlas is off the shelf");

        world.despawn(bible);
        assert_eq!(dial(&world), 0, "the shelf is empty");
    }
}
