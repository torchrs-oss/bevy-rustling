//! Files without a disk, for the chapter about assets.
//!
//! Bevy does not care where files come from. It asks an `AssetReader` for them, and the
//! normal one reads the `assets` folder. A [`Depot`] is another one: its files are kept in
//! memory, and it can make a file arrive as late as a test wants. Everything behind it is
//! the real thing: the `AssetServer`, the background tasks and the loaders.

use std::collections::HashSet;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::asset::io::memory::MemoryAssetReader;
use bevy::asset::io::{
    AssetReader, AssetReaderError, AssetSourceBuilder, AssetSourceId, PathStream, Reader,
};
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use bevy::tasks::{IoTaskPool, block_on, futures_lite::future::yield_now};

/// The depot across town: a place for files that exist only in memory.
///
/// Clones share the same files, so you can keep one while Bevy reads from another.
#[derive(Clone, Default)]
pub struct Depot {
    files: MemoryAssetReader,
    held: Arc<Mutex<HashSet<PathBuf>>>,
}

impl Depot {
    /// Adds `MinimalPlugins` and `AssetPlugin` to the app, and makes a new, empty depot
    /// the place where `asset_server.load("some/path")` looks for files.
    pub fn open(app: &mut App) -> Depot {
        let depot = Depot::default();
        let reader = depot.clone();
        // An asset source has to be registered before `AssetPlugin`.
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(reader.clone())),
        )
        .add_plugins((MinimalPlugins, AssetPlugin::default()));
        depot
    }

    /// Puts a text file into the depot.
    pub fn store(&self, path: &str, text: &str) {
        self.store_bytes(path, text.as_bytes());
    }

    /// Puts any file into the depot, even one that is not proper text.
    pub fn store_bytes(&self, path: &str, bytes: &[u8]) {
        self.files.root.insert_asset(Path::new(path), bytes.to_vec());
    }

    /// The courier with this file is stuck in traffic until [`release`](Self::release).
    /// Until then the file is loading, however many frames go by.
    pub fn hold(&self, path: &str) {
        self.held.lock().unwrap().insert(path.into());
    }

    /// The courier with this file may drive on.
    pub fn release(&self, path: &str) {
        self.held.lock().unwrap().remove(Path::new(path));
    }
}

type Reading<T> = Result<T, AssetReaderError>;

/// Bevy calls these from its background tasks. Apart from the waiting in `read`, all the
/// work is done by Bevy's own `MemoryAssetReader`.
impl AssetReader for Depot {
    async fn read<'a>(&'a self, path: &'a Path) -> Reading<impl Reader + 'a> {
        while self.held.lock().unwrap().contains(path) {
            std::thread::sleep(Duration::from_millis(1));
            yield_now().await; // Let the other tasks of this thread have a go.
        }
        self.files.read(path).await
    }
    async fn read_meta<'a>(&'a self, path: &'a Path) -> Reading<impl Reader + 'a> {
        self.files.read_meta(path).await
    }
    async fn read_directory<'a>(&'a self, path: &'a Path) -> Reading<Box<PathStream>> {
        self.files.read_directory(path).await
    }
    async fn is_directory<'a>(&'a self, path: &'a Path) -> Reading<bool> {
        self.files.is_directory(path).await
    }
}

/// How many frames [`run_until`] is willing to wait.
const PATIENCE: usize = 500;

/// Runs frames until `done` returns true. If that does not happen, panics with a message
/// that names the broken `rule`.
///
/// Files are read by background threads, so nobody can say in which frame they arrive. But
/// all files are in memory: a few frames are plenty, as long as those threads get to work.
/// So this waits for them after each frame, and can give up early (in about a second)
/// without ever giving up on a slow computer.
#[track_caller]
pub fn run_until(app: &mut App, rule: &str, mut done: impl FnMut(&mut World) -> bool) {
    for _ in 0..PATIENCE {
        app.update();
        if done(app.world_mut()) {
            return;
        }
        // This little task queues up behind all the loading that has been started so far.
        block_on(IoTaskPool::get().spawn(async {}));
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("waited for {PATIENCE} frames, but this never happened: {rule}");
}

/// A ready-made loader for assets that are made from the whole text of a file. Any asset
/// type that implements `From<String>` can use it:
/// `app.init_asset_loader::<TextLoader<Painting>>()`.
///
/// (Spoiler warning: writing a loader like this one is what `assets5` is about.)
#[derive(TypePath)]
pub struct TextLoader<A: TypePath>(PhantomData<fn() -> A>);

impl<A: TypePath> Default for TextLoader<A> {
    fn default() -> Self {
        TextLoader(PhantomData)
    }
}

impl<A: Asset + From<String>> AssetLoader for TextLoader<A> {
    type Asset = A;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _load_context: &mut LoadContext<'_>,
    ) -> Result<A, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        Ok(A::from(String::from_utf8(bytes)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Asset, TypePath, Debug, PartialEq)]
    struct Note(String);

    impl From<String> for Note {
        fn from(text: String) -> Self {
            Note(text)
        }
    }

    fn open() -> (App, Depot, AssetServer) {
        let mut app = App::new();
        let depot = Depot::open(&mut app);
        app.init_asset::<Note>().init_asset_loader::<TextLoader<Note>>();
        let server = app.world().resource::<AssetServer>().clone();
        (app, depot, server)
    }

    #[test]
    fn stored_files_can_be_loaded() {
        let (mut app, depot, server) = open();
        depot.store("wing/a.note", "hello");
        let note: Handle<Note> = server.load("wing/a.note");
        run_until(&mut app, "the note is loaded", |_| server.is_loaded(&note));
        let notes = app.world().resource::<Assets<Note>>();
        assert_eq!(notes.get(&note), Some(&Note("hello".to_string())));
    }

    #[test]
    fn missing_and_garbled_files_fail() {
        let (mut app, depot, server) = open();
        depot.store_bytes("garbled.note", b"\xff\xfe");
        for path in ["missing.note", "garbled.note"] {
            let note: Handle<Note> = server.load(path);
            run_until(&mut app, "the load fails", |_| server.load_state(&note).is_failed());
        }
    }

    #[test]
    fn a_held_file_arrives_after_its_release_and_not_before() {
        let (mut app, depot, server) = open();
        for path in ["held.note", "free.note"] {
            depot.store(path, path);
        }
        depot.hold("held.note");
        let held: Handle<Note> = server.load("held.note");
        let free: Handle<Note> = server.load("free.note");
        run_until(&mut app, "the other file overtakes", |_| server.is_loaded(&free));
        for _ in 0..20 {
            app.update();
            assert!(server.load_state(&held).is_loading());
        }
        depot.release("held.note");
        run_until(&mut app, "the held file arrives", |_| server.is_loaded(&held));
    }

    #[test]
    #[should_panic(expected = "this never happened: pigs fly")]
    fn run_until_gives_up() {
        let (mut app, _depot, _server) = open();
        run_until(&mut app, "pigs fly", |_| false);
    }
}
