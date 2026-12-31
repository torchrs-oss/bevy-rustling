//! reflection6 -- "The Sealed Envelope"
//!
//! Evidence goes to the archive in envelopes, as plain text, and may be opened years
//! later by somebody who never saw the case. So the text has to say *what* it
//! describes. The new clerk wrote "(weapon: "rope", ..)", and now nobody knows whether
//! that is a crime, a shopping list or a ship's inventory.
//!
//! Bevy writes such text in RON, "Rusty Object Notation". For a reflected value there
//! are two serializers, which need nothing but `Reflect` and the type registry:
//!
//! ```ignore
//! TypedReflectSerializer::new(&cup, &registry)   // (cracks: 3)
//! ReflectSerializer::new(&cup, &registry)        // {"my_game::Teacup": (cracks: 3)}
//! ```
//!
//! With the second one, the reader can find the type in the registry. What comes back
//! is a *dynamic* value: it has the right fields, but it is not a `Teacup`, so
//! downcasting it fails. The trait `FromReflect` builds the real thing:
//!
//! ```ignore
//! Teacup::from_reflect(&*dynamic)   // Option<Teacup>
//! ```
//!
//! Your mission: seal envelopes that can be opened again, and open them.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/serialization.rs

use bevy::prelude::*;
use bevy::reflect::serde::{ReflectSerializer, TypedReflectSerializer};
use bevy::reflect::TypeRegistry;
use bevy::world_serialization::serialize_ron;

#[derive(Reflect, Debug, PartialEq)]
struct Crime {
    weapon: String,
    hour: u32,
    place: Place,
}

#[derive(Reflect, Debug, PartialEq)]
enum Place {
    Library,
    Garden { bench: u32 },
}

/// Writes any reflected value as RON, together with the name of its type.
fn seal(evidence: &dyn PartialReflect, registry: &TypeRegistry) -> String {
    // TODO: whoever opens this has no idea what it is.
    let serializer = TypedReflectSerializer::new(evidence, registry);
    serialize_ron(serializer).expect("all types inside should be registered")
}

/// Reads an envelope that should contain a `T`. Returns `None` if it does not.
/// (`read_ron`, below the "Do not edit" line, turns the text into a dynamic value.)
fn open<T: FromReflect>(text: &str) -> Option<T> {
    let contents: Box<dyn PartialReflect> = read_ron(text)?;
    // TODO: `contents` is a dynamic value, so taking a `T` out of the box fails.
    contents.try_take::<T>().ok()
}

fn main() {
    let app = App::new();
    let registry = app.world().resource::<AppTypeRegistry>().read();
    let crime = Crime { weapon: "rope".into(), hour: 23, place: Place::Garden { bench: 2 } };
    let envelope = seal(&crime, &registry);
    println!("In the envelope:\n{envelope}");
    println!("Opened again: {:?}", open::<Crime>(&envelope));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----

use bevy::asset::io::memory::{Dir, MemoryAssetReader};
use bevy::asset::io::{AssetSourceBuilder, AssetSourceId};
use bevy::asset::LoadState;
use bevy::world_serialization::{DynamicWorld, WorldSerializationPlugin};
use std::path::Path;

/// The archive's reading machine: RON text in, dynamic value out. In a game with the
/// crates `ron` and `serde` you would use `ReflectDeserializer`. This course has only
/// `bevy`, so we let Bevy's loader for world files read the text, from memory.
fn read_ron(text: &str) -> Option<Box<dyn PartialReflect>> {
    let file = format!("(resources: {{}}, entities: {{ 1: (components: {text}) }})");
    let dir = Dir::default();
    dir.insert_asset_text(Path::new("envelope.scn.ron"), &file);
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: dir.clone() })),
    );
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), WorldSerializationPlugin));
    let handle: Handle<DynamicWorld> = app.world().resource::<AssetServer>().load("envelope.scn.ron");
    loop {
        app.update();
        match app.world().resource::<AssetServer>().load_state(&handle) {
            LoadState::Loaded => break,
            LoadState::Failed(_) => return None,
            _ => std::thread::yield_now(),
        }
    }
    let world = app.world().resource::<Assets<DynamicWorld>>().get(&handle)?;
    world.entities.first()?.components.first()?.to_dynamic().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Reflect, Debug, PartialEq)]
    struct Telegram {
        words: Vec<String>,
        urgent: bool,
    }

    fn seal_it(evidence: &dyn PartialReflect) -> String {
        let app = App::new();
        let registry = app.world().resource::<AppTypeRegistry>().read();
        seal(evidence, &registry)
    }

    #[test]
    fn the_envelope_says_what_is_inside() {
        let text = seal_it(&Crime { weapon: "rope".into(), hour: 23, place: Place::Library });
        assert!(
            text.contains(Crime::type_path()),
            "the envelope should name the type `{}`, but it only says:\n{text}",
            Crime::type_path()
        );
        assert!(text.contains("rope") && text.contains("23"), "the facts are missing:\n{text}");
    }

    #[test]
    fn an_old_envelope_can_be_opened() {
        // Written by hand, long ago, by a clerk who knew what he was doing.
        let text = format!(
            r#"{{ "{}": (weapon: "poker", hour: 4, place: Garden(bench: 7)) }}"#,
            Crime::type_path()
        );
        assert_eq!(
            open::<Crime>(&text),
            Some(Crime { weapon: "poker".into(), hour: 4, place: Place::Garden { bench: 7 } }),
            "`open` should build a real Crime out of the dynamic value"
        );
        assert_eq!(open::<Telegram>(&text), None, "a Crime is not a Telegram");
    }

    #[test]
    fn what_goes_in_comes_out() {
        let telegram = Telegram { words: vec!["come".into(), "at once".into()], urgent: true };
        assert_eq!(
            open::<Telegram>(&seal_it(&telegram)),
            Some(telegram),
            "a sealed value should come back unchanged"
        );
    }
}
