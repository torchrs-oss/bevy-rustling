//! scenes6 -- "Out of the Ashes"
//!
//! There was a fire. The house is gone, but its save file survived, so you rebuild it
//! room by room. Then a guest opens the kitchen door and falls into the void: the
//! door still leads to the *old* hall, which burned down.
//!
//! An `Entity` is only an ID, and it means nothing in another world. When a
//! `DynamicWorld` is written into a world, its entities get new IDs. An `EntityHashMap`
//! keeps the books, from old ID to new ID:
//!
//! ```ignore
//! let mut map = EntityHashMap::default();
//! saved.write_to_world(world, &mut map)?;      // spawns, inserts, fills in `map`
//! let new_horse = map[&old_horse];             // `map.values()`: all new entities
//! ```
//!
//! IDs *inside* components need the same translation. Bevy does it for `ChildOf` and
//! `Children`, and for every field of yours that you mark with `#[entities]`:
//!
//! ```ignore
//! #[derive(Component, Reflect)]
//! #[reflect(Component)]
//! struct RiddenBy { #[entities] rider: Entity }
//! ```
//!
//! Loading only ever *adds* to a world. Clearing away what is still standing is your
//! job, or the player ends up with two houses. And resources are saved only if
//! you ask: `.allow_resource::<R>()`, then `.extract_resources()`.
//!
//! Your mission, a complete save game:
//! 1. `save` should also save the `StandingIn` resource.
//! 2. `Door` and `StandingIn` should lead to the new rooms after loading.
//! 3. `load` should replace the current house by the saved one, and mark every entity
//!    it brought back as `Restored`.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/world_serialization.rs

use bevy::{
    asset::io::{
        AssetSourceBuilder,
        memory::{Dir, MemoryAssetReader},
    },
    ecs::entity::{EntityHashMap, MapEntities},
    prelude::*,
    scene::ScenePlugin,
    world_serialization::{DynamicWorldBuilder, WorldSerializationPlugin},
};
use std::path::Path;

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
struct House;

#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
struct Room;

/// A door out of a room. `FromTemplate` (instead of `Default` and `Clone`) lets a
/// `bsn!` scene fill in an `Entity` field with a `#Name` from the same scene.
#[derive(Component, Reflect, FromTemplate)]
#[reflect(Component)]
struct Door {
    #[entities]
    leads_to: Entity,
}

/// The room the player is in. (`Component` knows about `#[entities]` by itself; a
/// `Resource` that wants to use it must derive `MapEntities` as well.)
#[derive(Resource, Reflect, MapEntities)]
#[reflect(Resource)]
struct StandingIn(#[entities] Entity);

/// On every entity that came out of a save file.
#[derive(Component)]
struct Restored;

fn house() -> impl Scene {
    bsn! {
        House
        Children [
            #Hall Room Door { leads_to: #Library }
            --
            #Kitchen Room Door { leads_to: #Hall }
            --
            #Library Room Door { leads_to: #Kitchen }
        ]
    }
}

/// Writes the house, its rooms and the player's position as RON text.
fn save(world: &mut World) -> String {
    let mut query = world.query_filtered::<Entity, Or<(With<House>, With<Room>)>>();
    let entities: Vec<Entity> = query.iter(world).collect();
    let registry = world.resource::<AppTypeRegistry>().read();
    DynamicWorldBuilder::from_world(world, &registry)
        .extract_entities(entities.into_iter())
        .allow_resource::<StandingIn>()
        .extract_resources()
        .build()
        .serialize(&registry)
        .unwrap()
}

/// Replaces the house in `world`, if there is one, by the one from the save file.
fn load(world: &mut World, saved: &DynamicWorld) {
    let mut query = world.query_filtered::<Entity, With<House>>();
    let old_houses: Vec<Entity> = query.iter(world).collect();
    for house in old_houses {
        world.despawn(house);
    }

    let mut map = EntityHashMap::default();
    saved.write_to_world(world, &mut map).unwrap();
    for &entity in map.values() {
        world.entity_mut(entity).insert(Restored);
    }
}

/// The game. `disk` is a pretend disk in memory, served as the asset source `save://`.
fn game(disk: &Dir) -> App {
    let disk = disk.clone();
    let mut app = App::new();
    app.register_asset_source(
        "save",
        AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: disk.clone() })),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default()))
    .add_plugins((ScenePlugin, WorldSerializationPlugin));
    app
}

/// Turns the text on the disk back into a `DynamicWorld`, and loads it.
/// Bevy has an asset loader for files that end in `.scn.ron`.
fn load_from_disk(app: &mut App) {
    let server = app.world().resource::<AssetServer>().clone();
    let handle: Handle<DynamicWorld> = server.load("save://house.scn.ron");
    for _ in 0..500_000 {
        app.update();
        let mut files = app.world_mut().resource_mut::<Assets<DynamicWorld>>();
        if let Some(saved) = files.remove(&handle) {
            load(app.world_mut(), &saved);
            // Let go of the file, so that the next load reads it from the disk again.
            drop(handle);
            app.update();
            return;
        }
        std::thread::yield_now();
    }
    panic!("the save file never finished loading");
}

fn main() {
    let disk = Dir::default();
    let mut app = game(&disk);
    app.world_mut().spawn_scene(house()).unwrap();
    let text = save(app.world_mut());
    println!("{text}");
    disk.insert_asset_text(Path::new("house.scn.ron"), &text);
    load_from_disk(&mut app);
    let mut doors = app.world_mut().query::<(&Name, &Door)>();
    for (name, door) in doors.iter(app.world()) {
        println!("{name} -> {:?}", app.world().get::<Name>(door.leads_to));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn name(world: &World, entity: Entity) -> String {
        match world.get::<Name>(entity) {
            Some(name) => name.to_string(),
            None => "the void".to_string(),
        }
    }

    /// Builds a house, with the player in the library, and saves it to the disk.
    fn play_and_save(disk: &Dir) -> App {
        let mut app = game(disk);
        let world = app.world_mut();
        world.spawn_scene(house()).unwrap();
        let mut rooms = world.query_filtered::<(Entity, &Name), With<Room>>();
        let library = rooms.iter(world).find(|(_, n)| n.as_str() == "Library").unwrap().0;
        world.insert_resource(StandingIn(library));
        disk.insert_asset_text(Path::new("house.scn.ron"), &save(world));
        app
    }

    /// Starts the game again and loads the save.
    fn restart(disk: &Dir) -> App {
        let mut app = game(disk);
        // This world has used other IDs than the first one.
        for _ in 0..10 {
            app.world_mut().spawn(Name::new("a passer-by"));
        }
        load_from_disk(&mut app);
        app
    }

    /// Checks that there is exactly one house, with three rooms that belong to it.
    fn check_house(world: &mut World) {
        let houses: Vec<Entity> =
            world.query_filtered::<Entity, With<House>>().iter(world).collect();
        assert_eq!(houses.len(), 1, "after loading there should be exactly one house");
        let mut rooms: Vec<String> = world
            .query_filtered::<(&Name, &ChildOf), With<Room>>()
            .iter(world)
            .filter(|(_, child_of)| child_of.parent() == houses[0])
            .map(|(name, _)| name.to_string())
            .collect();
        rooms.sort();
        assert_eq!(rooms, ["Hall", "Kitchen", "Library"], "the rooms inside the loaded house");
        assert_eq!(
            world.query_filtered::<(), With<Room>>().iter(world).count(),
            3,
            "there should be no rooms left over from another house"
        );
    }

    fn check_doors(world: &mut World) {
        let mut query = world.query_filtered::<(&Name, &Door), With<Room>>();
        let mut doors: Vec<_> = query
            .iter(world)
            .map(|(from, door)| format!("{from} -> {}", name(world, door.leads_to)))
            .collect();
        doors.sort();
        assert_eq!(
            doors,
            ["Hall -> Library", "Kitchen -> Hall", "Library -> Kitchen"],
            "every door should lead to the loaded copy of the right room"
        );
    }

    #[test]
    fn the_house_is_rebuilt() {
        let disk = Dir::default();
        play_and_save(&disk);
        check_house(restart(&disk).world_mut());
    }

    #[test]
    fn doors_lead_to_the_new_rooms() {
        let disk = Dir::default();
        play_and_save(&disk);
        let mut app = restart(&disk);
        check_house(app.world_mut());
        check_doors(app.world_mut());
    }

    #[test]
    fn bevy_can_translate_the_ids() {
        let mut world = World::new();
        let (old, new) = (world.spawn_empty().id(), world.spawn_empty().id());
        let (mut door, mut standing_in) = (Door { leads_to: old }, StandingIn(old));
        <Door as Component>::map_entities(&mut door, &mut (old, new));
        standing_in.map_entities(&mut (old, new));
        assert_eq!(door.leads_to, new, "`Door` should mark its field with `#[entities]`");
        assert_eq!(standing_in.0, new, "`StandingIn` should mark its field with `#[entities]`");
    }

    #[test]
    fn the_player_wakes_up_in_the_library() {
        let disk = Dir::default();
        play_and_save(&disk);
        let app = restart(&disk);
        let standing_in = app
            .world()
            .get_resource::<StandingIn>()
            .expect("`StandingIn` was not in the save file, or was not loaded");
        assert_eq!(name(app.world(), standing_in.0), "Library", "the player saved in the library");
    }

    #[test]
    fn loading_replaces_the_current_house() {
        let disk = Dir::default();
        let mut app = play_and_save(&disk);
        for _ in 0..2 {
            // The kitchen burns down, but the rest of the house is still standing.
            let world = app.world_mut();
            let mut rooms = world.query_filtered::<(Entity, &Name), With<Room>>();
            let kitchen = rooms.iter(world).find(|(_, n)| n.as_str() == "Kitchen");
            let kitchen = kitchen.expect("the loaded house should have a kitchen").0;
            world.despawn(kitchen);

            load_from_disk(&mut app);
            check_house(app.world_mut());
            check_doors(app.world_mut());
        }
    }

    #[test]
    fn only_loaded_entities_are_marked() {
        let disk = Dir::default();
        play_and_save(&disk);
        let mut app = restart(&disk);
        let world = app.world_mut();
        let mut query = world.query_filtered::<Has<Restored>, Or<(With<House>, With<Room>)>>();
        let marks: Vec<bool> = query.iter(world).collect();
        assert_eq!(marks, [true; 4], "the house and its three rooms should be `Restored`");
        let mut query = world.query_filtered::<(), With<Restored>>();
        assert_eq!(query.iter(world).count(), 4, "nothing else came out of the save file");

        // Another save file, with neither a house nor a room in it.
        let ghost = world.spawn(Name::new("a ghost")).id();
        let registry = world.resource::<AppTypeRegistry>().read();
        let saved = DynamicWorldBuilder::from_world(world, &registry).extract_entity(ghost).build();
        drop(registry);
        load(world, &saved);
        let mut query = world.query_filtered::<&Name, With<Restored>>();
        let names: Vec<&str> = query.iter(world).map(Name::as_str).collect();
        assert_eq!(names, ["a ghost"], "mark whatever came out of the file, not only houses and rooms");
    }
}
