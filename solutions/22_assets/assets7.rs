//! assets7 -- "Opening Night"
//!
//! The big night: a whole exhibition arrives from the depot. A `.show` file has its
//! title in the first line, and the path of one painting in every other line:
//!
//! ```text
//! Weather in Oil
//! storm.painting
//! calm.painting
//! ```
//!
//! An `Exhibition` is an asset that needs other assets: its *dependencies*.
//!
//! * In a loader, `load_context.load(path)` works like `asset_server.load`. It returns
//!   a handle at once and records that asset as a dependency of this one.
//! * An asset that was built in code has no loader to record anything. There, Bevy
//!   looks at the handles in the fields marked with `#[dependency]`. Always mark them.
//!
//! "Is it loaded?" now has more than one answer. For the exhibition's handle:
//!
//! * `asset_server.is_loaded(..)`: the `.show` file is here. The paintings? Who knows.
//! * `asset_server.is_loaded_with_dependencies(..)`: everything is here.
//! * `asset_server.recursive_dependency_load_state(..).is_failed()`: the exhibition
//!   itself, or anything it needs, could not be loaded.
//!
//! The rules of the night:
//! 1. The loader reads the title and starts loading the paintings, in the order of
//!    the file. A file without a first line is an error.
//! 2. The doors stay `Closed` until the exhibition and all its paintings are here.
//!    Then they are `Open` with the titles of the paintings, in order.
//! 3. If any part of the exhibition fails to load, the night is `Cancelled`.
//! 4. All of this also holds for a private show that was put together in code.
//!
//! Your mission: complete the asset, the loader and the doors.
//! (`Depot` and `TextLoader` are the same helpers as in assets4.)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/multi_asset_sync.rs

use bevy::asset::{AssetLoader, LoadContext, io::Reader};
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

#[derive(Asset, TypePath)]
struct Exhibition {
    title: String,
    #[dependency]
    paintings: Vec<Handle<Painting>>,
}

#[derive(Default, TypePath)]
struct ExhibitionLoader;

impl AssetLoader for ExhibitionLoader {
    type Asset = Exhibition;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        load_context: &mut LoadContext<'_>,
    ) -> Result<Exhibition, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let text = String::from_utf8(bytes)?;
        let mut lines = text.lines();
        let title = lines.next().ok_or("the exhibition has no title")?.to_string();
        // `load` only starts the loading, so there is nothing to await here.
        let paintings = lines.map(|path| load_context.load(path.to_string())).collect();
        Ok(Exhibition { title, paintings })
    }

    fn extensions(&self) -> &[&str] {
        &["show"]
    }
}

/// Tonight's exhibition.
#[derive(Resource)]
struct Tonight(Handle<Exhibition>);

#[derive(Resource, Default, Debug, PartialEq)]
enum Doors {
    #[default]
    Closed,
    /// The titles of all paintings, in the order of the exhibition.
    Open(Vec<String>),
    Cancelled,
}

/// Runs in every frame while the doors are closed.
fn watch_doors(
    tonight: Res<Tonight>,
    asset_server: Res<AssetServer>,
    exhibitions: Res<Assets<Exhibition>>,
    paintings: Res<Assets<Painting>>,
    mut doors: ResMut<Doors>,
) {
    if asset_server.recursive_dependency_load_state(&tonight.0).is_failed() {
        *doors = Doors::Cancelled;
        return;
    }
    if !asset_server.is_loaded_with_dependencies(&tonight.0) {
        return;
    }
    let Some(exhibition) = exhibitions.get(&tonight.0) else {
        return;
    };
    let titles = exhibition
        .paintings
        .iter()
        .filter_map(|handle| paintings.get(handle))
        .map(|painting| painting.title.clone())
        .collect();
    *doors = Doors::Open(titles);
}

fn gallery(app: &mut App) {
    app.init_asset::<Painting>()
        .init_asset::<Exhibition>()
        .init_asset_loader::<TextLoader<Painting>>()
        .init_asset_loader::<ExhibitionLoader>()
        .init_resource::<Doors>()
        .add_systems(
            Update,
            watch_doors.run_if(resource_exists::<Tonight>).run_if(resource_equals(Doors::Closed)),
        );
}

fn main() {
    let mut app = App::new();
    let depot = Depot::open(&mut app);
    depot.store("weather.show", "Weather in Oil\nstorm.painting\ncalm.painting\n");
    depot.store("storm.painting", "The Storm");
    depot.store("calm.painting", "The Calm");
    app.add_plugins(gallery);
    let show = app.world().resource::<AssetServer>().load("weather.show");
    app.insert_resource(Tonight(show));
    run_until(&mut app, "the doors open", |world| *world.resource::<Doors>() != Doors::Closed);
    println!("The doors: {:?}", app.world().resource::<Doors>());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    const PATHS: [&str; 3] = ["storm.painting", "calm.painting", "fog.painting"];

    fn open_gallery() -> (App, Depot, AssetServer) {
        let mut app = App::new();
        let depot = Depot::open(&mut app);
        depot.store("weather.show", "Weather in Oil\nstorm.painting\ncalm.painting\nfog.painting\n");
        for (path, title) in PATHS.into_iter().zip(["The Storm", "The Calm", "The Fog"]) {
            depot.store(path, title);
        }
        app.add_plugins(gallery);
        let server = app.world().resource::<AssetServer>().clone();
        (app, depot, server)
    }

    fn doors(world: &World) -> &Doors {
        world.resource::<Doors>()
    }

    fn all_open() -> Doors {
        Doors::Open(["The Storm", "The Calm", "The Fog"].map(String::from).to_vec())
    }

    /// Waits until the exhibition itself is loaded, whatever its paintings do.
    fn wait_for_exhibition(app: &mut App, server: &AssetServer, show: &Handle<Exhibition>) {
        run_until(app, "the exhibition itself is loaded", |_| {
            if let bevy::asset::LoadState::Failed(error) = server.load_state(show) {
                panic!("the exhibition could not be loaded: {error}");
            }
            server.is_loaded(show)
        });
    }

    fn stays_closed(app: &mut App, why: &str) {
        for _ in 0..20 {
            app.update();
            assert_eq!(*doors(app.world()), Doors::Closed, "{why}");
        }
    }

    #[test]
    fn rule_1_the_loader_reads_the_show_file() {
        let (mut app, _depot, server) = open_gallery();
        let show = server.load("weather.show");
        wait_for_exhibition(&mut app, &server, &show);
        let exhibition = app.world().resource::<Assets<Exhibition>>().get(&show).unwrap();
        assert_eq!(exhibition.title, "Weather in Oil");
        let paths: Vec<String> = exhibition
            .paintings
            .iter()
            .map(|handle| handle.path().expect("load the paintings by their path").to_string())
            .collect();
        assert_eq!(paths, PATHS, "one handle per line, in the order of the file");
    }

    #[test]
    fn rule_2_the_doors_wait_for_every_painting() {
        let (mut app, depot, server) = open_gallery();
        depot.hold("calm.painting");
        let show: Handle<Exhibition> = server.load("weather.show");
        app.insert_resource(Tonight(show.clone()));
        wait_for_exhibition(&mut app, &server, &show);
        stays_closed(&mut app, "The Calm has not arrived yet, so the doors must stay closed");

        depot.release("calm.painting");
        run_until(&mut app, "all paintings are here, so the doors open", |world| {
            *doors(world) != Doors::Closed
        });
        assert_eq!(*doors(app.world()), all_open());
    }

    #[test]
    fn rule_3_a_missing_painting_cancels_the_night() {
        let (mut app, depot, server) = open_gallery();
        depot.store("stolen.show", "Lost Works\nstorm.painting\nstolen.painting\n");
        app.insert_resource(Tonight(server.load("stolen.show")));
        run_until(&mut app, "stolen.painting does not exist, so the night is cancelled", |world| {
            *doors(world) != Doors::Closed
        });
        assert_eq!(*doors(app.world()), Doors::Cancelled, "stolen.painting does not exist");
    }

    #[test]
    fn rule_3_a_broken_show_file_cancels_the_night() {
        let (mut app, depot, server) = open_gallery();
        depot.store("empty.show", "");
        app.insert_resource(Tonight(server.load("empty.show")));
        run_until(&mut app, "empty.show has no title, so the night is cancelled", |world| {
            *doors(world) != Doors::Closed
        });
        assert_eq!(*doors(app.world()), Doors::Cancelled, "empty.show does not even have a title");
    }

    #[test]
    fn rule_4_a_private_show_waits_for_its_paintings_too() {
        let (mut app, depot, server) = open_gallery();
        depot.hold("fog.painting");
        // No file and no loader: this exhibition is put together right here.
        let show = server.add(Exhibition {
            title: "Private View".to_string(),
            paintings: PATHS.map(|path| server.load(path)).to_vec(),
        });
        app.insert_resource(Tonight(show.clone()));
        wait_for_exhibition(&mut app, &server, &show);
        stays_closed(&mut app, "The Fog has not arrived yet. Does Bevy know it is a dependency?");
        assert!(
            !server.is_loaded_with_dependencies(&show),
            "Bevy thinks the private show is complete, but The Fog is not here. Is the field marked?"
        );

        depot.release("fog.painting");
        run_until(&mut app, "all paintings are here, so the doors open", |world| {
            *doors(world) != Doors::Closed
        });
        assert_eq!(*doors(app.world()), all_open());
    }
}
