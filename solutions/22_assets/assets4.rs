//! assets4 -- "The Courier Is Still on the Road"
//!
//! Two paintings are ordered from the depot across town. The gallery director pulls
//! the curtains aside at once, and the visitors applaud politely: a blank wall.
//!
//! Most assets come from files. The `AssetServer` resource loads them:
//!
//! ```ignore
//! let handle: Handle<Vase> = asset_server.load("ming.vase");
//! ```
//!
//! `load` returns *immediately*. You get a valid handle, but the file is read by a
//! background task, and the asset turns up in `Assets<T>` some frames later. Until
//! then `get` returns `None`. Nobody can say how many frames it will take, so do
//! not wait for a number of frames, and never block: look again in every frame.
//!
//! * `paintings.get(&handle)` is `Some(..)` once the asset is there.
//! * `asset_server.is_loaded(&handle)` answers the same question without the asset.
//!
//! The rules:
//! 1. A curtain stays closed while its painting is still on the road.
//! 2. When a painting has arrived, its curtain is replaced by `Unveiled(title)`.
//!    Paintings do not wait for each other.
//!
//! Your mission: fix `unveil`, and the schedule it runs in.
//!
//! There are no real files in this course. The `Depot` from the course's `support` crate
//! keeps them in memory. Its `TextLoader` turns the text of a file into a `Painting`; in
//! the next exercise you will write such a loader yourself. The tests can `hold` a file
//! back, so that it does not arrive until they `release` it.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/asset_loading.rs

use bevy::prelude::*;
use support::assets::{Depot, TextLoader, run_until};

#[derive(Asset, TypePath)]
struct Painting {
    title: String,
}

/// The whole text of a `.painting` file is the title.
impl From<String> for Painting {
    fn from(title: String) -> Self {
        Painting { title }
    }
}

#[derive(Component)]
struct Frame(Handle<Painting>);

/// The frame is still hidden from the visitors.
#[derive(Component)]
struct Curtain;

/// The visitors see the painting with this title.
#[derive(Component, Debug, PartialEq)]
struct Unveiled(String);

fn order_paintings(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Curtain, Frame(asset_server.load("storm.painting"))));
    commands.spawn((Curtain, Frame(asset_server.load("calm.painting"))));
}

fn unveil(
    mut commands: Commands,
    frames: Query<(Entity, &Frame), With<Curtain>>,
    paintings: Res<Assets<Painting>>,
) {
    for (entity, frame) in &frames {
        // Not here yet? Leave the curtain closed, and look again in the next frame.
        let Some(painting) = paintings.get(&frame.0) else {
            continue;
        };
        let title = painting.title.clone();
        commands.entity(entity).remove::<Curtain>().insert(Unveiled(title));
    }
}

fn gallery(app: &mut App) {
    app.init_asset::<Painting>()
        .init_asset_loader::<TextLoader<Painting>>()
        .add_systems(Startup, order_paintings)
        // The courier may arrive in any frame, so we have to look in every frame.
        .add_systems(Update, unveil);
}

fn main() {
    let mut app = App::new();
    let depot = Depot::open(&mut app);
    depot.store("storm.painting", "The Storm");
    depot.store("calm.painting", "The Calm");
    app.add_plugins(gallery);
    run_until(&mut app, "both paintings are unveiled", |world| {
        world.query::<&Unveiled>().iter(world).count() == 2
    });
    println!("Both paintings are on show!");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// The gallery has just opened, and both couriers are stuck in traffic.
    fn open_gallery() -> (App, Depot) {
        let mut app = App::new();
        let depot = Depot::open(&mut app);
        for (path, title) in [("storm.painting", "The Storm"), ("calm.painting", "The Calm")] {
            depot.store(path, title);
            depot.hold(path);
        }
        app.add_plugins(gallery);
        (app, depot)
    }

    /// All unveiled titles, sorted.
    fn unveiled(world: &mut World) -> Vec<String> {
        let mut titles: Vec<_> =
            world.query::<&Unveiled>().iter(world).map(|u| u.0.clone()).collect();
        titles.sort();
        titles
    }

    fn curtains(world: &mut World) -> usize {
        world.query_filtered::<(), With<Curtain>>().iter(world).count()
    }

    #[test]
    fn rule_1_the_curtain_waits_for_the_painting() {
        let (mut app, depot) = open_gallery();
        for _ in 0..20 {
            app.update();
            let seen = unveiled(app.world_mut());
            assert!(seen.is_empty(), "no painting has arrived yet, but the visitors saw {seen:?}");
            assert_eq!(curtains(app.world_mut()), 2, "both curtains should still be closed");
        }
        depot.release("storm.painting");
        depot.release("calm.painting");
    }

    #[test]
    fn rule_2_each_painting_is_unveiled_when_it_arrives() {
        let (mut app, depot) = open_gallery();
        depot.release("calm.painting");
        run_until(&mut app, "The Calm is unveiled while The Storm is on the road", |world| {
            unveiled(world) == ["The Calm"]
        });
        assert_eq!(curtains(app.world_mut()), 1, "The Storm should still be behind its curtain");

        depot.release("storm.painting");
        run_until(&mut app, "The Storm is unveiled as well", |world| {
            unveiled(world) == ["The Calm", "The Storm"]
        });
        assert_eq!(curtains(app.world_mut()), 0, "all curtains should be gone");
    }
}
