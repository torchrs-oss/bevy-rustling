//! scenes5 -- "The Fireproof Archive"
//!
//! The city wants every finished house on file, in case of fire. `bsn!` describes
//! what to build; now you need the reverse: look at what has been built, and write it
//! down. Your first attempt filed the pigeons on the roof, the love letter you wrote
//! on the back of a drawing, and somehow lost the owner's name.
//!
//! A `DynamicWorld` is a reflected copy of some entities and resources.
//! `DynamicWorld::from_world` copies everything it can, which is rarely what you want
//! (an app's clock is in there too, and cannot even be written as text). Pick what to
//! copy with a `DynamicWorldBuilder`:
//!
//! ```ignore
//! let registry = world.resource::<AppTypeRegistry>().read();
//! let copy = DynamicWorldBuilder::from_world(world, &registry)
//!     .deny_component::<Fleas>()               // filters come first..
//!     .extract_entities(horses.into_iter())    // ..then the entities to copy
//!     .build();
//! let text: String = copy.serialize(&registry)?;    // RON, as in chapter 26
//! ```
//!
//! It works through reflection, so it can only see components that have both
//! `#[derive(Reflect)]` and `#[reflect(Component)]`. Any other component is skipped
//! *without a word*: if something is missing from a save file, look there first.
//!
//! Your mission: file every house with its floors and owner, and nothing else.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/world_serialization/struct.DynamicWorldBuilder.html

use bevy::{prelude::*, world_serialization::DynamicWorldBuilder};

#[derive(Component, Reflect)]
#[reflect(Component)]
struct House {
    floors: u32,
}

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Owner(String);

/// Private! Not for the archive. (But you want to keep it, and your other tools need to
/// see it: leave the letter and its attributes as they are.)
#[derive(Component, Reflect)]
#[reflect(Component)]
struct LoveLetter(String);

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Pigeon {
    crumbs: u32,
}

/// Returns the text for the archive.
fn archive(world: &mut World) -> String {
    let mut query = world.query_filtered::<Entity, With<House>>();
    let houses: Vec<Entity> = query.iter(world).collect();

    let registry = world.resource::<AppTypeRegistry>().read();
    let copy = DynamicWorldBuilder::from_world(world, &registry)
        .deny_component::<LoveLetter>()
        .extract_entities(houses.into_iter())
        .build();
    copy.serialize(&registry).unwrap()
}

fn main() {
    // `App::new()` gives the world an `AppTypeRegistry` that knows all our types.
    let mut app = App::new();
    let world = app.world_mut();
    world.spawn((House { floors: 2 }, Owner("Ada".into()), LoveLetter("Dear B.".into())));
    world.spawn(House { floors: 7 });
    world.spawn(Pigeon { crumbs: 12 });
    println!("{}", archive(world));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::any::TypeId;

    #[derive(Component, Reflect)]
    #[reflect(Component)]
    struct Lamppost;

    fn town() -> App {
        let mut app = App::new();
        let world = app.world_mut();
        world.spawn((House { floors: 41 }, Owner("Ada".into()), LoveLetter("Dear B.".into())));
        world.spawn(Pigeon { crumbs: 12 });
        world.spawn(Lamppost);
        world.spawn((House { floors: 43 }, Owner("Grace".into())));
        app
    }

    /// How often a component of type `T` appears in the archive.
    fn count<T: TypePath>(text: &str) -> usize {
        text.matches(&format!("\"{}\"", T::type_path())).count()
    }

    #[test]
    fn every_house_is_on_file() {
        let text = archive(town().world_mut());
        assert_eq!(count::<House>(&text), 2, "the archive should list two houses:\n{text}");
        for floors in ["floors: 41", "floors: 43"] {
            assert!(text.contains(floors), "`{floors}` is missing from the archive:\n{text}");
        }
    }

    #[test]
    fn every_owner_is_on_file() {
        let text = archive(town().world_mut());
        for owner in ["Ada", "Grace"] {
            assert!(
                text.contains(owner),
                "{owner} owns a house, but `Owner` was silently left out:\n{text}"
            );
        }
        assert_eq!(count::<Owner>(&text), 2, "the archive should list two owners:\n{text}");
    }

    #[test]
    fn love_letters_stay_private() {
        let mut app = town();
        let text = archive(app.world_mut());
        assert_eq!(count::<LoveLetter>(&text), 0, "the city can read your letter!\n{text}");

        let world = app.world_mut();
        let letters = world.query::<&LoveLetter>().iter(world).count();
        assert_eq!(letters, 1, "`archive` should only copy: your letter is gone from the world");
        let registry = world.resource::<AppTypeRegistry>().read();
        assert!(
            registry.get_type_data::<ReflectComponent>(TypeId::of::<LoveLetter>()).is_some(),
            "leave `LoveLetter` as it is, and tell the builder to deny it"
        );
    }

    #[test]
    fn pigeons_are_not_real_estate() {
        let text = archive(town().world_mut());
        assert_eq!(count::<Pigeon>(&text), 0, "a pigeon was filed:\n{text}");
        assert_eq!(count::<Lamppost>(&text), 0, "a lamppost was filed:\n{text}");
        assert_eq!(
            text.matches("components:").count(),
            2,
            "the archive should hold two entities, the two houses, and nothing else \
             (not even empty entries):\n{text}"
        );
    }
}
