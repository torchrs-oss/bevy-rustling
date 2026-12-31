//! scenes2 -- "Rubber Stamps"
//!
//! Drawing every room by hand takes all day. A real architect owns rubber stamps:
//! one stamp says "room", and you fill in the name and the number of windows. Yours
//! seem to have dried out: every room comes out the same, whatever you fill in.
//!
//! A stamp is a plain Rust function that returns `impl Scene`. Its parameters can be
//! used as field values. A plain variable or literal goes in as it is, any bigger
//! expression goes in braces. `@` includes one scene in another:
//!
//! ```ignore
//! fn horse(name: String, age: u32) -> impl Scene {
//!     bsn! {
//!         Name(name)                   // `#Bella` only works for fixed names
//!         Horse { age, teeth: {age * 2} }
//!     }
//! }
//!
//! fn stable(foals: u32) -> impl Scene {
//!     let foals: Vec<_> = (0..foals).map(|n| horse(format!("Foal {n}"), 0)).collect();
//!     bsn! {
//!         Children [
//!             @horse("Bella".to_string(), 9)
//!             --
//!             {foals}                  // a whole list of scenes, one child each
//!         ]
//!     }
//! }
//! ```
//!
//! (Why `String` and not `&str`? The blueprint is used later, after the function has
//! returned, so it has to own its values.)
//!
//! Your mission: refill the `room` stamp, then use it to draw a guesthouse of any size.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/bsn.rs

use bevy::{prelude::*, scene::ScenePlugin};

#[derive(Component, Default, Clone)]
struct House;

#[derive(Component, Default, Clone, Debug, PartialEq)]
struct Room {
    windows: u32,
    /// Every window has a pair of curtains, so two curtains per window.
    curtains: u32,
}

fn room(name: String, windows: u32) -> impl Scene {
    // TODO: use the parameters, and hang two curtains per window.
    bsn! {
        #Room
        Room { windows: 1, curtains: 2 }
    }
}

fn guesthouse(guest_rooms: u32) -> impl Scene {
    // TODO: a guesthouse has a "Hall" with 5 windows, followed by `guest_rooms` rooms
    // with 2 windows each, called "Guest 1", "Guest 2", and so on.
    // Stamp all of them with `room`.
    bsn! {
        House
        Children [
            #Hall Room { windows: 5 }
        ]
    }
}

/// Everything `bsn!` scenes need in an app without a window.
fn office() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin));
    app
}

fn main() {
    let mut app = office();
    app.world_mut().spawn_scene(guesthouse(3)).unwrap();
    let mut rooms = app.world_mut().query::<(&Name, &Room)>();
    for (name, room) in rooms.iter(app.world()) {
        println!("{name}: {room:?}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn describe(world: &World, entity: Entity) -> (String, u32, u32) {
        let name = world.get::<Name>(entity).expect("every room needs a name");
        let room = world.get::<Room>(entity).expect("every child of the house is a room");
        (name.to_string(), room.windows, room.curtains)
    }

    #[test]
    fn the_stamp_can_be_filled_in() {
        let mut app = office();
        for (name, windows) in [("Library", 7), ("Cellar", 0)] {
            let scene = room(name.to_string(), windows);
            let entity = app.world_mut().spawn_scene(scene).unwrap().id();
            assert_eq!(
                describe(app.world(), entity),
                (name.to_string(), windows, windows * 2),
                "room({name:?}, {windows}) should give this (name, windows, curtains)"
            );
        }
    }

    #[test]
    fn the_guesthouse_grows_with_its_guests() {
        let mut app = office();
        for guests in [0, 1, 4] {
            let house = app.world_mut().spawn_scene(guesthouse(guests)).unwrap().id();
            let world = app.world();
            assert!(world.get::<House>(house).is_some(), "the guesthouse should be a `House`");
            let rooms: Vec<_> = world
                .get::<Children>(house)
                .expect("even an empty guesthouse has a hall")
                .iter()
                .map(|child| describe(world, child))
                .collect();

            let mut expected = vec![("Hall".to_string(), 5, 10)];
            expected.extend((1..=guests).map(|n| (format!("Guest {n}"), 2, 4)));
            assert_eq!(
                rooms, expected,
                "guesthouse({guests}) should have a hall, then {guests} guest rooms \
                 (name, windows, curtains)"
            );
        }
    }
}
