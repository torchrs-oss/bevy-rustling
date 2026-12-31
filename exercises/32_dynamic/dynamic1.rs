//! dynamic1 -- "The Lab Catalogue"
//!
//! Welcome to the shapeshifter's lab. Your subjects grow wings before breakfast and
//! drop them by noon, so the notes here never say "the Wings type". They say
//! "trait number 7". Your first job is the catalogue that maps labels to numbers.
//!
//! Inside a `World`, every component type has a `ComponentId`: a small number that is
//! handed out when the type is *registered*. It is a plain value, so you can put it in
//! a map, pass it to a function, or pick it while the game runs. No generics needed:
//!
//! ```ignore
//! let id: ComponentId = world.register_component::<Tail>(); // needs `&mut World`
//! world.entity(cat).contains_id(id);                        // same as contains::<Tail>()
//! ```
//!
//! * `world.register_component::<T>()` registers `T` if necessary, then returns its id.
//!   Calling it again returns the same id.
//! * `world.component_id::<T>()` only looks. It returns `None` if this world has not
//!   met `T` yet, for example because nobody has spawned one.
//!
//! An id belongs to the world that handed it out. Never use it in another world.
//!
//! Two bugs: on a quiet morning the catalogue comes out empty, and `has_trait` claims
//! that every specimen has every trait in the book.
//!
//! Your mission: list all four traits, always, and answer `has_trait` by id.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/component/struct.ComponentId.html

use bevy::ecs::component::ComponentId;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Component)]
struct Fur;
#[derive(Component)]
struct Gills;
#[derive(Component)]
struct Wings;
#[derive(Component)]
struct Claws;

/// What the label on the jar says, and which component it stands for.
type Catalogue = HashMap<&'static str, ComponentId>;

fn write_catalogue(world: &mut World) -> Catalogue {
    // TODO: every trait belongs in the book, even one that no specimen has grown yet.
    let entries = [
        ("fur", world.component_id::<Fur>()),
        ("gills", world.component_id::<Gills>()),
        ("wings", world.component_id::<Wings>()),
        ("claws", world.component_id::<Claws>()),
    ];
    entries
        .into_iter()
        .filter_map(|(label, id)| Some((label, id?)))
        .collect()
}

/// Does this specimen have the trait with this label? Unknown labels: no.
fn has_trait(world: &World, catalogue: &Catalogue, specimen: Entity, label: &str) -> bool {
    // TODO: being in the book is not enough, the specimen must have the component.
    catalogue.contains_key(label)
}

fn main() {
    let mut world = World::new();
    let catalogue = write_catalogue(&mut world);
    let flying_fish = world.spawn((Gills, Wings)).id();
    for label in ["fur", "gills", "wings", "claws"] {
        let answer = has_trait(&world, &catalogue, flying_fish, label);
        println!("Does the flying fish have {label}? {answer}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_is_complete_before_any_specimen_arrives() {
        let mut world = World::new();
        let book = write_catalogue(&mut world);
        let mut labels: Vec<_> = book.keys().copied().collect();
        labels.sort();
        assert_eq!(
            labels,
            ["claws", "fur", "gills", "wings"],
            "nobody has spawned these traits yet, but the catalogue must list them all"
        );
        let subjects = world.query_filtered::<(), Or<(With<Fur>, With<Gills>)>>().iter(&world).count();
        assert_eq!(subjects, 0, "register the traits, do not spawn a specimen to get their ids");
        assert_eq!(book["fur"], world.register_component::<Fur>(), "wrong id for fur");
        assert_eq!(book["gills"], world.register_component::<Gills>(), "wrong id for gills");
        assert_eq!(book["wings"], world.register_component::<Wings>(), "wrong id for wings");
        assert_eq!(book["claws"], world.register_component::<Claws>(), "wrong id for claws");
    }

    #[test]
    fn specimens_only_have_the_traits_they_have() {
        let mut world = World::new();
        let bat = world.spawn((Fur, Wings)).id();
        let book = write_catalogue(&mut world);
        assert!(has_trait(&world, &book, bat, "fur"), "the bat has fur");
        assert!(has_trait(&world, &book, bat, "wings"), "the bat has wings");
        assert!(!has_trait(&world, &book, bat, "gills"), "the bat has no gills");
        assert!(!has_trait(&world, &book, bat, "charm"), "`charm` is not in the catalogue");

        world.entity_mut(bat).remove::<Wings>();
        assert!(!has_trait(&world, &book, bat, "wings"), "the bat has shed its wings");
    }

    #[test]
    fn has_trait_works_for_traits_added_to_the_book_later() {
        #[derive(Component)]
        struct Horns;
        let mut world = World::new();
        let goat = world.spawn(Horns).id();
        let newt = world.spawn_empty().id();
        let book = Catalogue::from([("horns", world.register_component::<Horns>())]);
        assert!(has_trait(&world, &book, goat, "horns"), "look the trait up by its id");
        assert!(!has_trait(&world, &book, newt, "horns"), "the newt has no horns");
    }
}
