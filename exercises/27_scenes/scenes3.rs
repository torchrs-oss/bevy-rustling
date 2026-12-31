//! scenes3 -- "Tracing Paper"
//!
//! Nobody designs a house from scratch. You take the drawing of the family home, lay
//! a sheet of tracing paper on top, and draw only what is different. But the sheets on
//! your desk are out of order, and the builders follow them to the letter.
//!
//! The entries of a scene are applied from top to bottom, and `Horse { age: 3 }` does
//! not replace the whole component. It is a *patch*: it changes `age`, and leaves the
//! other fields as the earlier entries made them (or at their defaults, if there were
//! none). That is how one scene inherits from another:
//!
//! ```ignore
//! fn horse() -> impl Scene { bsn! { Horse { age: 9, name: "Bella" } } }
//!
//! bsn! { @horse() Horse { age: 3 } }    // age 3, still called Bella
//! bsn! { Horse { age: 3 } @horse() }    // age 9: the include had the last word
//! bsn! { @horse() Horse::foal() }       // a ready-made value replaces ALL fields
//! ```
//!
//! `Children [..]` entries add up: an included scene's children are kept, and yours
//! come after them. A scene can also be a parameter, `base: impl Scene`. As it is a
//! variable and not a function call, include it with `@base` or `@{base}`.
//!
//! Your mission: every variation should differ from its base *only* where it says so.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/scene/index.html#patching

use bevy::{prelude::*, scene::ScenePlugin};

#[derive(Default, Clone, Copy, Debug, PartialEq)]
enum Roof {
    #[default]
    Thatch,
    Slate,
    Copper,
}

#[derive(Component, Default, Clone, Debug, PartialEq)]
struct House {
    floors: u32,
    chimneys: u32,
    roof: Roof,
}

impl House {
    fn with_floors(floors: u32) -> Self {
        House { floors, ..default() }
    }
}

/// The base drawing. There is nothing wrong with this one.
fn family_home(roof: Roof) -> impl Scene {
    bsn! {
        House { floors: 2, chimneys: 1, roof: roof }
        Children [ #Kitchen -- #Bedroom ]
    }
}

/// A family home with 5 chimneys.
fn bakery(roof: Roof) -> impl Scene {
    // TODO: the bakers have ordered 5 chimneys, but they get only 1.
    bsn! {
        House { chimneys: 5 }
        @family_home(roof)
    }
}

/// A family home with 4 floors, and a `Ballroom` after the other rooms.
fn manor(roof: Roof) -> impl Scene {
    // TODO: the manor has 4 floors, but its roof and chimney are gone. Write down only
    // what differs from the family home.
    bsn! {
        @family_home(roof)
        House::with_floors(4)
        Children [ #Ballroom ]
    }
}

/// Any building at all, with a `Porch` after its other rooms. The porch builders also
/// put a `Slate` roof on it, whatever it had before.
fn with_porch(base: impl Scene) -> impl Scene {
    // TODO: this draws a porch, but there is no building behind it, and no new roof.
    bsn! {
        Children [ #Porch ]
    }
}

/// Everything `bsn!` scenes need in an app without a window.
fn office() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin));
    app
}

/// Builds a scene and reports the finished house and the names of its rooms.
fn build(scene: impl Scene) -> (Option<House>, Vec<String>) {
    let mut app = office();
    let id = app.world_mut().spawn_scene(scene).unwrap().id();
    let world = app.world();
    let rooms = world.get::<Children>(id).into_iter().flatten();
    let names = rooms.filter_map(|&room| world.get::<Name>(room));
    (world.get::<House>(id).cloned(), names.map(Name::to_string).collect())
}

fn main() {
    println!("bakery: {:?}", build(bakery(Roof::Slate)));
    println!("manor:  {:?}", build(manor(Roof::Copper)));
    println!("porch:  {:?}", build(with_porch(manor(Roof::Copper))));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bakery_has_five_chimneys() {
        for roof in [Roof::Slate, Roof::Copper] {
            let (house, rooms) = build(bakery(roof));
            assert_eq!(
                house,
                Some(House { floors: 2, chimneys: 5, roof }),
                "a bakery is a family home with 5 chimneys"
            );
            assert_eq!(rooms, ["Kitchen", "Bedroom"], "a bakery has the family home's rooms");
        }
    }

    #[test]
    fn the_manor_keeps_its_roof() {
        for roof in [Roof::Slate, Roof::Copper] {
            let (house, rooms) = build(manor(roof));
            assert_eq!(
                house,
                Some(House { floors: 4, chimneys: 1, roof }),
                "a manor is a family home with 4 floors: same roof, same chimney"
            );
            assert_eq!(rooms, ["Kitchen", "Bedroom", "Ballroom"], "the manor's rooms");
        }
    }

    #[test]
    fn a_porch_fits_any_building() {
        let lighthouse = bsn! {
            House { floors: 9, chimneys: 0, roof: Roof::Copper }
            Children [ #Lamp ]
        };
        let (house, rooms) = build(with_porch(lighthouse));
        assert_eq!(
            house,
            Some(House { floors: 9, chimneys: 0, roof: Roof::Slate }),
            "a porch brings a slate roof, and should not change anything else about the building"
        );
        assert_eq!(rooms, ["Lamp", "Porch"], "the porch comes after the existing rooms");

        let (house, rooms) = build(with_porch(family_home(Roof::Copper)));
        assert_eq!(house, Some(House { floors: 2, chimneys: 1, roof: Roof::Slate }));
        assert_eq!(rooms, ["Kitchen", "Bedroom", "Porch"]);
    }
}
