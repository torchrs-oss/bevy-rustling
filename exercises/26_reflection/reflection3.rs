//! reflection3 -- "The Card Index"
//!
//! In the cellar of the Yard stands an oak cabinet with one card for every *type*
//! of evidence. Give the clerk a name, and he pulls out the card. Some cards also
//! carry stamps, which say what you can do with that sort of thing.
//!
//! The cabinet is the `TypeRegistry`, which an app keeps in the resource
//! `AppTypeRegistry`. A card is a `TypeRegistration`; a stamp is called *type data*.
//!
//! * Types that derive `Reflect` are filed by themselves when you call `App::new()`.
//! * Except generic ones: `Crate<Tea>` and `Crate<Gin>` are different types, and
//!   nobody can guess which ones you need. Register each: `app.register_type::<..>()`.
//! * A stamp is only there if you ask for it. `#[reflect(Component)]` puts the stamp
//!   `ReflectComponent` on the card: "this can be attached to an entity". Deriving
//!   both `Component` and `Reflect` is *not* enough, as the two do not know each other.
//!
//! ```ignore
//! #[derive(Component, Reflect)]
//! #[reflect(Component)]
//! struct Teapot;
//!
//! let card = registry.get_with_short_type_path("Teapot")?;   // Option
//! card.data::<ReflectComponent>()                            // Option: the stamp
//! ```
//!
//! Your mission: get all the cards in order, and teach the clerk to check the stamp.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/generic_reflection.rs

use bevy::prelude::*;
use bevy::reflect::TypeRegistry;

/// A component. It should be found in the card index as such.
// TODO: the card for `Fingerprint` has no stamp that says it is a component.
#[derive(Component, Reflect)]
struct Fingerprint {
    whorls: u32,
}

/// A sample of something in a glass tube. Also a component.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Sample<T: Reflect + TypePath> {
    contents: T,
}

#[derive(Reflect)]
struct Blood;

#[derive(Reflect)]
struct Poison;

/// What a suspect claims. This is not a component, only a piece of data.
#[derive(Reflect)]
struct Alibi {
    place: String,
}

#[derive(Debug, PartialEq)]
enum Card {
    /// There is no card with this name.
    Missing,
    /// There is a card, but this type is no component.
    Data,
    /// There is a card, and it says that the type is a component.
    Component,
}

fn look_up(registry: &TypeRegistry, short_name: &str) -> Card {
    // TODO: a card alone does not make a component. Return `Card::Data` when the
    // registration carries no `ReflectComponent`.
    match registry.get_with_short_type_path(short_name) {
        Some(_registration) => Card::Component,
        None => Card::Missing,
    }
}

fn card_index(app: &mut App) {
    // TODO: samples of `Blood` and of `Poison` should both have a card.
}

fn main() {
    let mut app = App::new();
    app.add_plugins(card_index);
    let registry = app.world().resource::<AppTypeRegistry>().read();
    for name in ["Fingerprint", "Sample<Blood>", "Sample<Poison>", "Alibi", "Butler"] {
        println!("{name:>15}: {:?}", look_up(&registry, name));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Reflect)]
    #[reflect(Component)]
    struct Monocle;

    /// Reflected, and a component, but nobody asked for the stamp.
    #[derive(Component, Reflect)]
    struct Smudge;

    fn check(name: &str) -> Card {
        let mut app = App::new();
        app.add_plugins(card_index);
        let registry = app.world().resource::<AppTypeRegistry>().read();
        look_up(&registry, name)
    }

    #[test]
    fn the_clerk_checks_the_stamp() {
        assert_eq!(check("Monocle"), Card::Component, "Monocle has #[reflect(Component)]");
        assert_eq!(check("Alibi"), Card::Data, "Alibi has a card, but it is not a component");
        assert_eq!(check("Smudge"), Card::Data, "the card of Smudge has no ReflectComponent");
        assert_eq!(check("Butler"), Card::Missing, "nobody ever filed a type called Butler");

        // A cabinet of our own, to see that the clerk really looks inside.
        let mut registry = TypeRegistry::empty();
        assert_eq!(look_up(&registry, "Sample<Blood>"), Card::Missing, "this cabinet is empty");
        registry.register::<Smudge>();
        assert_eq!(look_up(&registry, "Smudge"), Card::Data, "a card without a stamp");
        registry.register_type_data::<Smudge, ReflectComponent>();
        assert_eq!(look_up(&registry, "Smudge"), Card::Component, "the card now has the stamp");
    }

    #[test]
    fn the_fingerprint_card_is_stamped() {
        let app = App::new();
        let registry = app.world().resource::<AppTypeRegistry>().read();
        let card = registry
            .get(std::any::TypeId::of::<Fingerprint>())
            .expect("Fingerprint should derive Reflect");
        assert!(
            card.data::<ReflectComponent>().is_some(),
            "Fingerprint should ask for its stamp itself, with an attribute: #[reflect(Component)]"
        );
    }

    #[test]
    fn both_kinds_of_sample_are_filed() {
        assert_eq!(
            check("Sample<Blood>"),
            Card::Component,
            "generic types are not filed by themselves: register Sample<Blood>"
        );
        assert_eq!(
            check("Sample<Poison>"),
            Card::Component,
            "every version of a generic type needs its own card: register Sample<Poison>"
        );
    }
}
