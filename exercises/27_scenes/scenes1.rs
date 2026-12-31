//! scenes1 -- "The Room That Ate the House"
//!
//! You have inherited an architect's office, and a drawer full of blueprints. The
//! first client is upset: the cottage was ordered with three rooms, and the builders
//! delivered a single room with all the names scratched out but one.
//!
//! A `Scene` is a blueprint: it describes an entity, its components and its children,
//! but spawns nothing by itself. You draw one with the `bsn!` macro (Bevy Scene
//! Notation) and build it with `spawn_scene`, on `World` or on `Commands`:
//!
//! ```ignore
//! world.spawn_scene(bsn! {
//!     #Barn                            // adds `Name::new("Barn")`
//!     Barn { doors: 2 }                // other fields keep their default values
//!     Painted                          // a component with only default values
//!     Children [
//!         #Stable Horse { legs: 4 }    // first child: a Name and a Horse
//!         --
//!         #Loft Children [ Owl ]       // second child, with a child of its own
//!     ]
//! })?;
//! ```
//!
//! Whitespace (a newline is no different from a space) separates *components of the
//! same entity*. Two dashes `--` separate *entities*. Components used in `bsn!` like
//! this need `Default` and `Clone`.
//!
//! Your mission: correct the cottage's blueprint.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/prelude/macro.bsn.html

use bevy::{prelude::*, scene::ScenePlugin};

#[derive(Component, Clone, Debug, PartialEq)]
struct House {
    floors: u32,
    chimneys: u32,
}

impl Default for House {
    fn default() -> Self {
        House { floors: 1, chimneys: 1 }
    }
}

#[derive(Component, Default, Clone)]
struct Room {
    /// Square metres.
    area: u32,
}

#[derive(Component, Default, Clone)]
struct Fireplace;

fn cottage() -> impl Scene {
    bsn! {
        #Cottage
        // TODO: the cottage has 2 floors.
        House
        // TODO: the client ordered three rooms, but the builders delivered only one.
        Children [
            #Kitchen
            Room { area: 12 }
            // TODO: there is a `Fireplace` inside the kitchen, as an entity of its own.
            #Bedroom
            Room { area: 9 }
            #Bathroom
            Room { area: 4 }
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
    app.world_mut().spawn_scene(cottage()).unwrap();
    let mut rooms = app.world_mut().query::<(&Name, &Room)>();
    for (name, room) in rooms.iter(app.world()) {
        println!("{name}: {} square metres", room.area);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Builds the cottage: the house, and `(entity, name, area)` of each child.
    fn build() -> (App, Entity, Vec<(Entity, String, u32)>) {
        let mut app = office();
        let house = app.world_mut().spawn_scene(cottage()).unwrap().id();
        let world = app.world();
        let rooms = world
            .get::<Children>(house)
            .expect("the cottage should have rooms as its children")
            .iter()
            .map(|child| {
                let name = world.get::<Name>(child).map(|n| n.to_string());
                let area = world.get::<Room>(child).map_or(0, |r| r.area);
                (child, name.unwrap_or_default(), area)
            })
            .collect();
        (app, house, rooms)
    }

    #[test]
    fn three_rooms_were_ordered() {
        let (_, _, rooms) = build();
        let rooms: Vec<_> = rooms.iter().map(|(_, n, a)| (n.as_str(), *a)).collect();
        assert_eq!(
            rooms,
            [("Kitchen", 12), ("Bedroom", 9), ("Bathroom", 4)],
            "the cottage should have three separate rooms (name, area), in this order"
        );
    }

    #[test]
    fn the_house_has_an_upper_floor() {
        let usual = House { floors: 1, chimneys: 1 };
        assert_eq!(House::default(), usual, "change this blueprint, not the default for all houses");
        let (app, house, _) = build();
        assert_eq!(
            app.world().get::<House>(house),
            Some(&House { floors: 2, chimneys: 1 }),
            "the cottage should have two floors, and the usual single chimney"
        );
    }

    #[test]
    fn the_fireplace_is_inside_the_kitchen() {
        let (mut app, _, rooms) = build();
        let world = app.world_mut();
        let mut fires = world.query_filtered::<Option<&ChildOf>, With<Fireplace>>();
        let parents: Vec<_> = fires.iter(world).map(|c| c.map(|c| c.parent())).collect();
        assert_eq!(parents.len(), 1, "there should be exactly one fireplace");
        let room = rooms.iter().find(|(id, ..)| Some(*id) == parents[0]);
        assert_eq!(
            room.map(|(_, name, _)| name.as_str()),
            Some("Kitchen"),
            "the fireplace should be a child entity of the kitchen"
        );
    }
}
