//! scenes4 -- "The Impatient Inspector"
//!
//! A house may only be lived in once the inspector has counted its rooms and nailed
//! a certificate to the door. This inspector turns up the moment a site is reserved,
//! sees an empty field, certifies "a house with 0 rooms", and goes for lunch.
//!
//! `spawn_scene` builds at once, but it fails if the blueprint needs assets that are
//! still loading. `queue_spawn_scene` is the patient version: it hands you the
//! (still empty) root entity right away, and fills it in when all is ready. That is
//! in the `SpawnScene` schedule, between `Update` and `PostUpdate`: this very frame if
//! there is nothing to wait for, or many frames later if there is.
//!
//! So do not guess when it will be done, let the scene tell you. When an entity and
//! all of its descendants are finished, Bevy triggers the entity event `Ready` on it
//! (children first, the root last). `on(..)` puts an observer in the blueprint, and it
//! will watch the entity it is written on:
//!
//! ```ignore
//! bsn! {
//!     Stable
//!     on(ring_the_bell)
//!     Children [ Horse -- Horse ]
//! }
//!
//! fn ring_the_bell(ready: On<Ready>, stables: Query<&Children>) {
//!     // `ready.entity` is the stable, and both horses are inside.
//! }
//! ```
//!
//! Your mission: make the inspection part of every house's blueprint, so that it
//! happens when that house is finished. Rooms may be added to a blueprint later, so the
//! certificate has to state what was counted, not what was ordered.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/scene/struct.Ready.html

use bevy::{
    prelude::*,
    scene::{Ready, ScenePlugin},
};

#[derive(Component, Default, Clone)]
struct House;

#[derive(Component, Default, Clone)]
struct Room;

/// Nailed to the door of an inspected house.
#[derive(Component, Debug, PartialEq)]
struct Certificate {
    rooms: usize,
}

fn house(rooms: usize) -> impl Scene {
    let rooms: Vec<_> = (0..rooms).map(|_| bsn! { Room }).collect();
    bsn! {
        // TODO: the inspection belongs to the blueprint of every house.
        House
        Children [ {rooms} ]
    }
}

/// Marks the spot where a house has been ordered.
#[derive(Component)]
struct BuildingSite;

// TODO: turn this system into an observer that inspects a house when it is `Ready`.
fn inspect(
    sites: Query<(Entity, Option<&Children>), (With<BuildingSite>, Without<Certificate>)>,
    mut commands: Commands,
) {
    for (house, rooms) in &sites {
        let rooms = rooms.map_or(0, |children| children.len());
        commands.entity(house).insert(Certificate { rooms });
    }
}

fn order_houses(mut commands: Commands) {
    commands.queue_spawn_scene(house(3)).insert(BuildingSite);
    commands.queue_spawn_scene(house(5)).insert(BuildingSite);
}

fn building_site(app: &mut App) {
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin))
        .add_systems(Startup, order_houses)
        // TODO: this is too early. Is a system still needed at all?
        .add_systems(Update, inspect);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(building_site);
    app.update();
    let mut houses = app.world_mut().query::<(&Certificate, Option<&Children>)>();
    for (certificate, rooms) in houses.iter(app.world()) {
        println!("{certificate:?}, really {}", rooms.map_or(0, |r| r.len()));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificates_tell_the_truth() {
        let mut app = App::new();
        app.add_plugins(building_site);
        app.update();

        let world = app.world_mut();
        let mut houses = world.query_filtered::<Option<&Certificate>, With<House>>();
        let mut certified: Vec<_> = houses
            .iter(world)
            .map(|c| c.expect("a finished house has no certificate").rooms)
            .collect();
        certified.sort();
        assert_eq!(certified, [3, 5], "rooms on the certificates of the two ordered houses");
        assert_eq!(
            world.query::<&Certificate>().iter(world).count(),
            2,
            "only houses get a certificate, not their rooms"
        );
    }

    #[test]
    fn the_inspection_is_part_of_the_blueprint() {
        // No `building_site` here, and no `update`: just the blueprint.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), ScenePlugin));
        let id = app.world_mut().spawn_scene(house(7)).unwrap().id();
        app.world_mut().flush();
        assert_eq!(
            app.world().get::<Certificate>(id),
            Some(&Certificate { rooms: 7 }),
            "a house built from the `house` blueprint should be inspected when it is Ready, \
             without help from any system"
        );

        // A variation of the blueprint: `house(2)` does not know about the third room.
        let extended = bsn! { @house(2) Children [ Room ] };
        let id = app.world_mut().spawn_scene(extended).unwrap().id();
        app.world_mut().flush();
        assert_eq!(
            app.world().get::<Certificate>(id),
            Some(&Certificate { rooms: 3 }),
            "a house for 2 rooms was built with 1 extra: the inspector should count the rooms \
             that are really there when the house is `Ready`, not copy the number ordered"
        );
    }
}
