//! assets1 -- "A Bare Nail on the Wall"
//!
//! Opening day at the gallery. The frame hangs on its nail, the visitors lean in,
//! and there is nothing inside it.
//!
//! Big pieces of shared data (images, meshes, sounds, or our paintings) are
//! *assets*. They do not live on entities. All assets of one type `T` live in one
//! resource, `Assets<T>`: the gallery's storeroom. You put a value in, and get back
//! a `Handle<T>`, a small ticket that says which asset you mean:
//!
//! ```ignore
//! let ticket: Handle<Vase> = vases.add(Vase { .. });   // store it
//! let vase: Option<&Vase> = vases.get(&ticket);        // look it up again
//! ```
//!
//! An entity shows an asset by having a component with a handle inside.
//! Bevy's own `Sprite` and `Mesh3d` work just like our `Frame` does here.
//!
//! Two things make a type an asset: `#[derive(Asset, TypePath)]`, and
//! `app.init_asset::<T>()`, which creates the storeroom (`AssetPlugin` comes first).
//! Both are already done below.
//!
//! Your mission: store the painting, and hang its handle in the frame.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/asset/struct.Assets.html

use bevy::prelude::*;

#[derive(Asset, TypePath)]
struct Painting {
    title: String,
}

/// A frame on the wall. It holds a ticket, not the painting itself.
#[derive(Component)]
struct Frame(Handle<Painting>);

fn hang_painting(mut commands: Commands, mut paintings: ResMut<Assets<Painting>>) {
    let painting = Painting { title: "The Storm".to_string() };

    // TODO: put `painting` into the storeroom, and give the frame the handle you get
    // back. A default handle is a ticket for nothing.
    commands.spawn(Frame(Handle::default()));
}

fn gallery(app: &mut App) {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Painting>()
        .add_systems(Startup, hang_painting);
}

fn describe(frames: Query<&Frame>, paintings: Res<Assets<Painting>>) {
    for frame in &frames {
        match paintings.get(&frame.0) {
            Some(painting) => println!("On the wall: \"{}\"", painting.title),
            None => println!("On the wall: an empty frame"),
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(gallery).add_systems(Update, describe);
    app.update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_shows_the_storm() {
        let mut app = App::new();
        app.add_plugins(gallery);
        app.update();

        let world = app.world_mut();
        let mut frames = world.query::<&Frame>();
        let frame = frames.single(world).expect("there should be exactly one Frame");
        assert!(
            frame.0.is_strong(),
            "the frame still has a default handle. Use the one the storeroom gives you"
        );
        let paintings = world.resource::<Assets<Painting>>();
        let painting = paintings
            .get(&frame.0)
            .expect("the frame is empty: its handle does not lead to a painting in the storeroom");
        assert_eq!(painting.title, "The Storm", "that is the wrong painting");
    }

    #[test]
    fn the_painting_is_still_there_later() {
        let mut app = App::new();
        app.add_plugins(gallery);
        for _ in 0..5 {
            app.update();
        }
        let paintings = app.world().resource::<Assets<Painting>>();
        assert_eq!(paintings.len(), 1, "the storeroom should hold exactly one painting");
    }
}
