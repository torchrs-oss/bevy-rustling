//! components2 -- "One Bee, One Job"
//!
//! An enum makes a fine component when something is exactly one of several
//! things:
//!
//! ```ignore
//! #[derive(Component)]
//! enum Mood { Calm, Angry }
//! ```
//!
//! An entity holds at most ONE component of each type. `Mood::Calm` and
//! `Mood::Angry` are two values of the same type, `Mood`, so no single entity
//! can have both. If you want two moods at once, you want two entities.
//!
//! An eager apprentice tried to register the whole colony in one `spawn` call.
//! Bevy stopped the program with a complaint about "duplicate components".
//!
//! Your mission: give the colony three bees, one for each role, and return
//! their IDs in the order the function promises.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

/// Marks everything that is a bee.
#[derive(Component)]
struct Bee;

/// The job a bee does. Each bee has exactly one.
#[derive(Component, Debug, PartialEq)]
enum Role {
    Queen,
    Worker,
    Drone,
}

/// Spawns the colony and returns the IDs as `[queen, worker, drone]`.
fn spawn_colony(world: &mut World) -> [Entity; 3] {
    // TODO: this tries to cram three roles into a single entity. The colony
    // needs three separate bees, each with the `Bee` marker and its own `Role`.
    let colony = world
        .spawn((Bee, Role::Queen, Role::Worker, Role::Drone))
        .id();
    [colony, colony, colony]
}

fn main() {
    let mut world = World::new();
    for bee in spawn_colony(&mut world) {
        println!("Bee {bee} reports for duty: {:?}", world.get::<Role>(bee));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_gets_its_own_bee() {
        let mut world = World::new();
        let [queen, worker, drone] = spawn_colony(&mut world);

        assert!(
            queen != worker && worker != drone && queen != drone,
            "three roles need three different entities"
        );
        for (bee, role) in [
            (queen, Role::Queen),
            (worker, Role::Worker),
            (drone, Role::Drone),
        ] {
            assert!(world.get::<Bee>(bee).is_some(), "the {role:?} is not a Bee");
            assert_eq!(world.get::<Role>(bee), Some(&role), "wrong role");
        }

        let bees = world.query::<&Bee>().iter(&world).count();
        assert_eq!(bees, 3, "the colony should be exactly three bees");
    }
}
