//! reflection4 -- "The Evidence Planter"
//!
//! A crooked inspector whispers a single word to his man in the storeroom: "Glove."
//! A moment later there is a glove on the suspect. The storeroom man never asks what
//! a glove *is*. He looks it up, takes a fresh one off the shelf, and plants it.
//!
//! A level editor has the same job: you pick a component from a menu, and it has to
//! attach something it knows only by name. No generics can help, as there is no `T`.
//! Instead, the type data on the registration does the work:
//!
//! ```ignore
//! // from #[reflect(Default)]: makes a new value
//! let made: Box<dyn Reflect> = registration.data::<ReflectDefault>()?.default();
//!
//! // from #[reflect(Component)]: attaches a value to an entity
//! let stamp = registration.data::<ReflectComponent>()?;
//! stamp.insert(&mut world.entity_mut(entity), made.as_partial_reflect(), &registry);
//! ```
//!
//! `PartialReflect` is the part of `Reflect` that even incomplete values have. We will
//! meet one of those in the next puzzle.
//!
//! Your mission: finish `plant`, for every component that anyone will ever name.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/reflect/struct.ReflectComponent.html

use bevy::prelude::*;

#[derive(Component, Reflect, Debug, PartialEq)]
#[reflect(Component, Default)]
struct Glove {
    size: u32,
    left: bool,
}

impl Default for Glove {
    fn default() -> Self {
        Glove { size: 9, left: true }
    }
}

#[derive(Component, Reflect, Default, Debug, PartialEq)]
#[reflect(Component, Default)]
struct Letter {
    text: String,
}

/// Attaches a default value of the component called `short_name` to `entity`.
/// Returns `false`, and does nothing, if the name is not in the registry, or if the
/// type lacks `ReflectDefault` or `ReflectComponent`.
fn plant(world: &mut World, entity: Entity, short_name: &str) -> bool {
    // The clone is only a new handle to the same registry. It keeps the `world` free,
    // because we need `&mut World` while the registry is being read.
    let registry = world.resource::<AppTypeRegistry>().clone();
    let registry = registry.read();

    let Some(registration) = registry.get_with_short_type_path(short_name) else {
        return false;
    };
    let (Some(reflect_default), Some(reflect_component)) =
        (registration.data::<ReflectDefault>(), registration.data::<ReflectComponent>())
    else {
        return false;
    };
    let value = reflect_default.default();
    reflect_component.insert(
        &mut world.entity_mut(entity),
        value.as_partial_reflect(),
        &registry,
    );
    true
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let suspect = world.spawn(Name::new("Mr. Finch")).id();
    for word in ["Glove", "Letter", "Elephant"] {
        println!("\"{word}\" planted: {}", plant(world, suspect, word));
    }
    println!("On the suspect: {:?}", world.get::<Glove>(suspect));
    println!("On the suspect: {:?}", world.get::<Letter>(suspect));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Unknown to `plant`, like the components of a game that is not yet written.
    #[derive(Component, Reflect, Debug, PartialEq)]
    #[reflect(Component, Default)]
    struct PocketWatch {
        stopped_at: u32,
    }

    impl Default for PocketWatch {
        fn default() -> Self {
            PocketWatch { stopped_at: 1147 }
        }
    }

    /// Data that can be made, but not attached to an entity.
    #[derive(Reflect, Default)]
    #[reflect(Default)]
    struct Rumour;

    /// A component that cannot be made out of nothing.
    #[derive(Component, Reflect)]
    #[reflect(Component)]
    struct Heirloom {
        year: u32,
    }

    #[test]
    fn known_things_are_planted() {
        let mut app = App::new();
        let suspect = app.world_mut().spawn_empty().id();
        let bystander = app.world_mut().spawn_empty().id();
        assert!(plant(app.world_mut(), suspect, "Glove"), "Glove can be planted");
        assert_eq!(
            app.world().get::<Glove>(suspect),
            Some(&Glove { size: 9, left: true }),
            "the suspect should now have a default Glove"
        );
        assert!(app.world().get::<Letter>(suspect).is_none(), "nobody asked for a Letter");
        assert!(app.world().get::<Glove>(bystander).is_none(), "wrong entity");
    }

    #[test]
    fn any_component_can_be_planted_by_name() {
        let mut app = App::new();
        let suspect = app.world_mut().spawn_empty().id();
        assert!(
            plant(app.world_mut(), suspect, "PocketWatch"),
            "`plant` should find every component through the registry"
        );
        assert_eq!(
            app.world().get::<PocketWatch>(suspect),
            Some(&PocketWatch { stopped_at: 1147 })
        );
    }

    #[test]
    fn impossible_orders_are_refused() {
        let mut app = App::new();
        let suspect = app.world_mut().spawn_empty().id();
        let world = app.world_mut();
        assert!(!plant(world, suspect, "Elephant"), "there is no type called Elephant");
        assert!(!plant(world, suspect, "Rumour"), "Rumour is not a component");
        assert!(!plant(world, suspect, "Heirloom"), "Heirloom has no reflected Default");
        assert!(world.get::<Heirloom>(suspect).is_none());
    }
}
