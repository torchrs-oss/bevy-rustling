//! assets5 -- "The Archivist's Handwriting"
//!
//! The depot sends paintings as text files in the old archivist's own format:
//!
//! ```text
//! title: The Storm
//! artist: R. Vane
//! year: 1887
//! ```
//!
//! Bevy has never seen a `.painting` file. You have to teach it, with a type that
//! implements `AssetLoader`: bytes go in, an asset comes out. Its parts:
//!
//! * `type Asset`: what the loader produces.
//! * `type Settings`: options for a load. We have none, so `()`.
//! * `type Error`: what can go wrong. With `BevyError`, `?` works on any error.
//! * `load`: an `async fn`. It runs in a background task and has no access to the
//!   world. `reader.read_to_end(&mut bytes).await?` reads the file into a `Vec<u8>`.
//! * `extensions`: file endings (without the dot) that belong to this loader. Bevy
//!   needs them when nobody says which type a file has, as in `load_folder`.
//!
//! Finally, the app has to know the loader: `app.init_asset_loader::<L>()`.
//!
//! If `load` returns an error, the game goes on. The asset just never appears, its
//! load state becomes `Failed`, and the error is logged. So return errors, don't panic!
//!
//! Your mission: finish the loader and register it.
//! (The files are in a `Depot` in memory, as before.)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/custom_asset.rs

use bevy::asset::{AssetLoader, LoadContext, io::Reader};
use bevy::prelude::*;
use support::assets::{Depot, run_until};

#[derive(Asset, TypePath, Debug, PartialEq)]
struct Painting {
    title: String,
    artist: String,
    year: u32,
}

/// Reads the archivist's format. This part is done, and it works.
fn parse_painting(text: &str) -> Result<Painting, BevyError> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
            .ok_or(format!("the line `{name}: ...` is missing"))
    };
    Ok(Painting {
        title: field("title")?.to_string(),
        artist: field("artist")?.to_string(),
        year: field("year")?.parse()?,
    })
}

#[derive(Default, TypePath)]
struct PaintingLoader;

impl AssetLoader for PaintingLoader {
    type Asset = Painting;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Painting, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        // Every `?` turns a problem into a failed load instead of a crash.
        let text = String::from_utf8(bytes)?;
        parse_painting(&text)
    }

    fn extensions(&self) -> &[&str] {
        &["painting"]
    }
}

fn gallery(app: &mut App) {
    app.init_asset::<Painting>().init_asset_loader::<PaintingLoader>();
}

fn main() {
    let mut app = App::new();
    let depot = Depot::open(&mut app);
    depot.store("storm.painting", "title: The Storm\nartist: R. Vane\nyear: 1887");
    app.add_plugins(gallery);
    let handle: Handle<Painting> = app.world().resource::<AssetServer>().load("storm.painting");
    run_until(&mut app, "storm.painting is loaded", |world| {
        world.resource::<Assets<Painting>>().contains(&handle)
    });
    println!("{:?}", app.world().resource::<Assets<Painting>>().get(&handle));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::{AssetLoadError, LoadState, LoadedFolder};

    const STORM: &str = "title: The Storm\nartist: R. Vane\nyear: 1887\n";
    const CALM: &str = "year: 1891\nartist: I. Moor\ntitle: The Calm\n";

    fn open_gallery() -> (App, Depot) {
        let mut app = App::new();
        let depot = Depot::open(&mut app);
        app.add_plugins(gallery);
        (app, depot)
    }

    /// Loads one file and runs the app until the load has succeeded or failed.
    fn load(app: &mut App, path: &'static str) -> (Handle<Painting>, LoadState) {
        let server = app.world().resource::<AssetServer>().clone();
        let handle = server.load(path);
        run_until(app, "the load should either succeed or fail", |_| {
            let state = server.load_state(&handle);
            state.is_loaded() || state.is_failed()
        });
        let state = server.load_state(&handle);
        (handle, state)
    }

    #[test]
    fn paintings_can_be_loaded() {
        let (mut app, depot) = open_gallery();
        depot.store("storm.painting", STORM);
        depot.store("calm.painting", CALM);
        for (path, title, artist, year) in [
            ("storm.painting", "The Storm", "R. Vane", 1887),
            ("calm.painting", "The Calm", "I. Moor", 1891),
        ] {
            let (handle, state) = load(&mut app, path);
            if let LoadState::Failed(error) = state {
                panic!("{path} is a perfectly good file, but loading it failed: {error}");
            }
            let expected =
                Painting { title: title.to_string(), artist: artist.to_string(), year };
            let paintings = app.world().resource::<Assets<Painting>>();
            assert_eq!(paintings.get(&handle), Some(&expected), "{path} was read incorrectly");
        }
    }

    #[test]
    fn damaged_files_fail_politely() {
        let (mut app, depot) = open_gallery();
        depot.store("torn.painting", "title: Half a Pai");
        depot.store_bytes("soaked.painting", b"title: \xff\xfe\nartist: R. Vane\nyear: 1887");
        for path in ["torn.painting", "soaked.painting"] {
            let (handle, state) = load(&mut app, path);
            let LoadState::Failed(error) = state else {
                panic!("{path} is damaged, so loading it should fail");
            };
            assert!(
                matches!(*error, AssetLoadError::AssetLoaderError(_)),
                "{path} is damaged: the loader should run and return an error, but: {error}"
            );
            assert!(!app.world().resource::<Assets<Painting>>().contains(&handle));
        }
    }

    #[test]
    fn a_whole_folder_can_be_loaded() {
        let (mut app, depot) = open_gallery();
        depot.store("east_wing/storm.painting", STORM);
        depot.store("east_wing/calm.painting", CALM);

        let server = app.world().resource::<AssetServer>().clone();
        let folder: Handle<LoadedFolder> = server.load_folder("east_wing");
        run_until(&mut app, "the folder east_wing is loaded", |_| {
            if let LoadState::Failed(error) = server.load_state(&folder) {
                panic!("Bevy chooses the loader by file extension here, but: {error}");
            }
            server.is_loaded_with_dependencies(&folder)
        });
        let world = app.world();
        let found = world.resource::<Assets<LoadedFolder>>().get(&folder).unwrap().handles.len();
        assert_eq!(found, 2, "there are 2 paintings in the folder");
        assert_eq!(world.resource::<Assets<Painting>>().len(), 2, "both should be paintings");
    }
}
