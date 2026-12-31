//! dynamic2 -- "The X-Ray Machine"
//!
//! A crate arrives with no label. Something inside is purring, or possibly bubbling.
//! The old X-ray machine has a checklist of three traits and is blind to all others.
//!
//! A query can only ask about components you name. To ask "what do you have?", look at
//! the entity's `Archetype`: the exact set of components it has right now. Entities
//! with the same set share one archetype, whatever the *values* of the components are.
//!
//! ```ignore
//! for (id, info) in world.inspect_entity(crate_17)? {  // `Err` if it was despawned
//!     println!("{id:?} is {}", info.name());           // e.g. `my_game::zoo::Tail`
//! }
//! let archetype = world.entity(crate_17).archetype();
//! archetype.id();          // which set of components this is
//! archetype.components();  // the `ComponentId`s in the set
//! ```
//!
//! `info` is a `ComponentInfo`: name, memory layout, storage type and more. Its
//! `name()` is a `DebugName`, whose `shortname()` leaves out the module path.
//! Names are for people, though: two types in different modules can share a short
//! name. When code has to compare, compare ids.
//!
//! (Do you want the *values* too? That is a job for reflection, from chapter 26.)
//!
//! Your mission: make `x_ray` see everything, and fix `same_shape`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.inspect_entity

use bevy::prelude::*;

#[derive(Component)]
struct Fur;
#[derive(Component)]
struct Wings(u32);
#[derive(Component, Default)]
struct Lungs;
#[derive(Component)]
#[require(Lungs)]
struct Fangs;

/// The short names of all components of the specimen, in alphabetical order.
/// A specimen that has escaped (despawned) gives an empty list.
fn x_ray(world: &World, specimen: Entity) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entity) = world.get_entity(specimen) else {
        return found;
    };
    // TODO: throw this checklist away and list whatever is really there.
    if entity.contains::<Fur>() {
        found.push("Fur".to_string());
    }
    if entity.contains::<Wings>() {
        found.push("Wings".to_string());
    }
    if entity.contains::<Fangs>() {
        found.push("Fangs".to_string());
    }
    found.sort();
    found
}

/// Do two specimens have exactly the same set of components? Values do not matter.
fn same_shape(world: &World, a: Entity, b: Entity) -> bool {
    // TODO: the same *number* of components does not make the same shape.
    let (a, b) = (world.entity(a), world.entity(b));
    a.archetype().component_count() == b.archetype().component_count()
}

fn main() {
    let mut world = World::new();
    let bat = world.spawn((Fur, Wings(2), Fangs)).id();
    let moth = world.spawn((Fur, Wings(4))).id();
    println!("bat:  {:?}", x_ray(&world, bat));
    println!("moth: {:?}", x_ray(&world, moth));
    println!("same shape? {}", same_shape(&world, bat, moth));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    mod sea {
        #[derive(bevy::prelude::Component)]
        pub struct Skin;
    }
    mod land {
        #[derive(bevy::prelude::Component)]
        pub struct Skin;
    }
    #[derive(Component)]
    #[component(storage = "SparseSet")]
    struct Tentacles;

    #[test]
    fn the_x_ray_sees_traits_nobody_told_it_about() {
        let mut world = World::new();
        let thing = world.spawn((Wings(1), Tentacles, Fur)).id();
        assert_eq!(
            x_ray(&world, thing),
            ["Fur", "Tentacles", "Wings"],
            "the X-ray must show every component, by short name, in alphabetical order"
        );
        let blob = world.spawn_empty().id();
        assert!(x_ray(&world, blob).is_empty(), "a blob has no traits at all");
    }

    #[test]
    fn the_x_ray_sees_required_components() {
        let mut world = World::new();
        let snake = world.spawn(Fangs).id();
        assert_eq!(x_ray(&world, snake), ["Fangs", "Lungs"], "`Fangs` requires `Lungs`");
    }

    #[test]
    fn an_escaped_specimen_leaves_an_empty_picture() {
        let mut world = World::new();
        let ghost = world.spawn(Fur).id();
        world.despawn(ghost);
        assert!(x_ray(&world, ghost).is_empty(), "nothing is left to X-ray");
    }

    #[test]
    fn shape_means_the_same_set_of_components() {
        let mut world = World::new();
        let owl = world.spawn((Fur, Wings(2))).id();
        let moth = world.spawn((Wings(4), Fur)).id();
        let squid = world.spawn((Fur, Tentacles)).id();
        assert!(same_shape(&world, owl, moth), "order and values do not change the shape");
        let mouse = world.spawn(Fur).id();
        assert!(!same_shape(&world, owl, squid), "wings are not tentacles");
        assert!(!same_shape(&world, mouse, squid), "the mouse has no tentacles");

        world.entity_mut(moth).remove::<Wings>().insert(Tentacles);
        assert!(!same_shape(&world, owl, moth), "the moth has changed its shape");
        assert!(same_shape(&world, squid, moth), "the moth is now shaped like the squid");
    }

    #[test]
    fn two_skins_with_one_name_are_still_two_skins() {
        let mut world = World::new();
        let eel = world.spawn(sea::Skin).id();
        let toad = world.spawn(land::Skin).id();
        assert_eq!(x_ray(&world, eel), x_ray(&world, toad), "both are called `Skin`");
        assert!(
            !same_shape(&world, eel, toad),
            "`sea::Skin` and `land::Skin` are different components: do not compare names"
        );
    }
}
