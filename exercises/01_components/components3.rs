//! components3 -- "Roll Call"
//!
//! The beekeeper wants to know who is who. Bevy ships a component for that:
//! `Name`, made with `Name::new("Maya")` and read with `name.as_str()`.
//!
//! To read data back from the `World`, look up the entity and ask it for a
//! component type:
//!
//! ```ignore
//! let age: Option<&Age> = world.entity(id).get::<Age>();
//! ```
//!
//! You get an `Option`, because an entity may simply not have that component.
//! Calling `unwrap` on it is a bet that it does.
//!
//! Your mission: give every new bee its name, and make the roll call cope with
//! bees that carry no nectar at all (drones never do).
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/name/struct.Name.html

use bevy::prelude::*;

/// Milligrams of nectar in a bee's belly.
#[derive(Component)]
struct Nectar(u32);

/// Spawns a bee called `name`.
fn spawn_bee(world: &mut World, name: &'static str) -> Entity {
    // TODO: the new bee should have a `Name` component holding `name`.
    world.spawn_empty().id()
}

/// Describes a bee, for example "Maya carries 40 mg of nectar".
/// A bee without `Nectar` is described as "Willi carries nothing".
fn roll_call(world: &World, bee: Entity) -> String {
    let bee = world.entity(bee);
    let name = bee.get::<Name>().expect("every bee has a name").as_str();

    // TODO: not every bee carries nectar. Handle both cases.
    let nectar = bee.get::<Nectar>().unwrap();
    format!("{name} carries {} mg of nectar", nectar.0)
}

fn main() {
    let mut world = World::new();
    let maya = spawn_bee(&mut world, "Maya");
    world.entity_mut(maya).insert(Nectar(40));
    let willi = spawn_bee(&mut world, "Willi");

    println!("{}", roll_call(&world, maya));
    println!("{}", roll_call(&world, willi));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_bees_are_named() {
        let mut world = World::new();
        let bee = spawn_bee(&mut world, "Flip");
        let name = world.get::<Name>(bee).map(Name::as_str);
        assert_eq!(name, Some("Flip"), "a new bee should have its Name");
    }

    #[test]
    fn a_forager_reports_her_nectar() {
        let mut world = World::new();
        let bee = spawn_bee(&mut world, "Maya");
        world.entity_mut(bee).insert(Nectar(12));
        assert_eq!(roll_call(&world, bee), "Maya carries 12 mg of nectar");
    }

    #[test]
    fn a_drone_reports_nothing() {
        let mut world = World::new();
        for name in ["Willi", "Barry"] {
            let bee = spawn_bee(&mut world, name);
            assert_eq!(
                roll_call(&world, bee),
                format!("{name} carries nothing"),
                "any bee without `Nectar` carries nothing, whatever its name"
            );
        }
    }
}
