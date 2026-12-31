//! components4 -- "Rise and Shine"
//!
//! An entity is not stuck with the components it was born with. Borrow it
//! mutably with `world.entity_mut(id)` and change its outfit at any time:
//!
//! ```ignore
//! world.entity_mut(id)
//!     .insert(Hat)         // adds `Hat`, or replaces the old one
//!     .remove::<Scarf>();  // takes `Scarf` off
//! ```
//!
//! Morning in the hive: a sleeping nurse bee is promoted to forager. She
//! should wake up, take the new job and pick up an empty pollen basket. The
//! current code "promotes" her by hiring a brand new bee, while the original
//! snores on.
//!
//! Your mission: change the bee you were given. Do not create any new ones.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.EntityWorldMut.html

use bevy::prelude::*;

#[derive(Component)]
struct Bee;

#[derive(Component, Debug, PartialEq)]
enum Job {
    Nurse,
    Forager,
}

/// Marks a bee that is fast asleep.
#[derive(Component)]
struct Sleeping;

/// Grains of pollen in a bee's basket. Only foragers carry one.
#[derive(Component, Debug, PartialEq)]
struct PollenBasket(u32);

/// Wakes the bee up and turns her into a forager with an empty basket.
fn promote(world: &mut World, bee: Entity) {
    // TODO: this spawns a second bee and leaves `bee` untouched. Change `bee`
    // itself: new job, an empty `PollenBasket`, and no more `Sleeping`. Anything
    // else she has stays with her.
    world.spawn((Bee, Job::Forager, PollenBasket(0)));
}

fn main() {
    let mut world = World::new();
    let bea = world.spawn((Bee, Job::Nurse, Sleeping)).id();
    promote(&mut world, bea);
    println!("Bea's job is now {:?}.", world.get::<Job>(bea));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sleepy_nurse_becomes_a_forager() {
        let mut world = World::new();
        let bea = world
            .spawn((Bee, Job::Nurse, Sleeping, Name::new("Bea")))
            .id();

        promote(&mut world, bea);

        let job = world.get::<Job>(bea);
        assert_eq!(job, Some(&Job::Forager), "she still has her old job");
        assert!(world.get::<Sleeping>(bea).is_none(), "she is still asleep");
        assert_eq!(
            world.get::<PollenBasket>(bea),
            Some(&PollenBasket(0)),
            "a new forager needs an empty basket"
        );
        assert!(
            world.get::<Bee>(bea).is_some() && world.get::<Name>(bea).is_some(),
            "promotion changes her job, basket and sleep: keep everything else she has"
        );

        let bees = world.query::<&Bee>().iter(&world).count();
        assert_eq!(bees, 1, "promoting a bee must not create another one");
    }
}
