//! world_access1 -- "The Whole Stage to Yourself"
//!
//! You are the stage manager. While the curtain is down you have seconds to clear
//! away the old scenery, push on the new, and write the number of pieces on stage
//! into the stage book. The book is always wrong: it is filled in while the
//! stagehands are still holding your *orders*, before anything has moved.
//!
//! `Commands` are orders for later. A system may instead ask for the world itself:
//!
//!     fn blackout(world: &mut World) {
//!         let lamp = world.spawn(Lamp).id();     // exists on the very next line
//!         world.despawn(lamp);                   // and now it does not
//!         world.resource_mut::<Dimmer>().0 = 0;
//!     }
//!
//! This is an **exclusive system**. You schedule it like any other, and everything
//! it does happens at once. The price: `&mut World` covers *everything*, so it cannot
//! be combined with `Query` or `Res` parameters, and no other system can run at the
//! same time. Use it when you need the power, not by default.
//!
//! You make queries by hand: `world.query::<D>()` or `world.query_filtered::<D, F>()`
//! gives you a query state, and `.iter(world)` runs it. While you iterate, the world
//! is borrowed, so `collect()` the entities before you despawn any of them.
//!
//! Your mission: turn `change_scene` into an exclusive system, so the book is right.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html

use bevy::prelude::*;

#[derive(Component)]
struct Scenery;

/// Scenery that is screwed to the floor stays for the whole evening.
#[derive(Component)]
struct BoltedDown;

/// The stage book: how many pieces of scenery stand on stage?
#[derive(Resource, Default)]
struct StageBook {
    pieces: usize,
}

// TODO: take `&mut World` as the only parameter, and do the same three steps
// directly on the world.
fn change_scene(
    mut commands: Commands,
    old: Query<Entity, (With<Scenery>, Without<BoltedDown>)>,
    all: Query<&Scenery>,
    mut book: ResMut<StageBook>,
) {
    // 1. Clear away everything that is not bolted down.
    for piece in &old {
        commands.entity(piece).despawn();
    }

    // 2. Push on the new scenery.
    commands.spawn((Scenery, Name::new("castle wall")));
    commands.spawn((Scenery, Name::new("throne")));

    // 3. Count what is on stage now.
    book.pieces = all.iter().count();
}

fn main() {
    let mut app = App::new();
    app.init_resource::<StageBook>()
        .add_systems(Update, change_scene);
    app.world_mut().spawn((Scenery, Name::new("cardboard tree")));
    app.update();
    let book = app.world().resource::<StageBook>();
    println!("The stage book says: {} pieces on stage.", book.pieces);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::System;

    /// Wherever a throne appears, a footstool follows.
    fn bring_footstool(new: On<Add<Scenery>>, names: Query<&Name>, mut commands: Commands) {
        if names.get(new.entity).is_ok_and(|name| name.as_str() == "throne") {
            commands.spawn((Scenery, Name::new("footstool")));
        }
    }

    fn theatre(trees: usize, chandeliers: usize) -> App {
        let mut app = App::new();
        app.init_resource::<StageBook>()
            .add_systems(Update, change_scene)
            .add_observer(bring_footstool);
        for _ in 0..chandeliers {
            app.world_mut()
                .spawn((Scenery, BoltedDown, Name::new("chandelier")));
        }
        for _ in 0..trees {
            app.world_mut().spawn((Scenery, Name::new("tree")));
        }
        app
    }

    fn on_stage(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut pieces = world.query_filtered::<&Name, With<Scenery>>();
        let mut names: Vec<String> = pieces.iter(world).map(|n| n.to_string()).collect();
        names.sort();
        names
    }

    #[test]
    fn the_stage_book_matches_the_stage() {
        for (trees, chandeliers) in [(0, 1), (1, 0), (6, 3)] {
            let mut app = theatre(trees, chandeliers);
            app.update();
            let mut expected = vec!["castle wall"];
            expected.extend(vec!["chandelier"; chandeliers]);
            expected.extend(["footstool", "throne"]);
            assert_eq!(
                on_stage(&mut app),
                expected,
                "the trees should go, chandeliers should stay, the wall and the throne (which \
                 brings a footstool) should arrive"
            );
            assert_eq!(
                app.world().resource::<StageBook>().pieces,
                3 + chandeliers,
                "with {trees} trees and {chandeliers} chandeliers before the change: the book should count the pieces \
                 that really stand on stage *after* the change, footstool included"
            );
        }
    }

    #[test]
    fn the_stage_manager_works_alone() {
        let mut world = World::new();
        world.init_resource::<StageBook>();
        let access = IntoSystem::into_system(change_scene).initialize(&mut world);
        assert!(
            access.is_exclusive(),
            "`change_scene` should be an exclusive system: ask for `&mut World`"
        );
    }
}
