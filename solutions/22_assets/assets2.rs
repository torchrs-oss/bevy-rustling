//! assets2 -- "The Misspelled Masterpiece"
//!
//! The gallery owns one famous painting, and three posters around town show it.
//! Then the restorer finds a spelling mistake in the title. She fixes the original,
//! and every poster in town still has the mistake.
//!
//! A handle is a ticket, and tickets are cheap to copy. `handle.clone()` does not
//! copy the asset: both handles lead to the *same* value in `Assets<T>`. A thousand
//! entities can share one asset, and a change to it is seen by all of them.
//! Calling `add` again, on the other hand, stores another, separate asset.
//!
//! To change a stored asset, use `get_mut`. It returns an `Option`, and what is
//! inside must be bound with `mut`:
//!
//! ```ignore
//! if let Some(mut vase) = vases.get_mut(&handle) {
//!     vase.cracks = 0;
//! }
//! ```
//!
//! Your mission: let the posters share the original, and write the restorer's system.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/asset/alter_mesh.rs

use bevy::prelude::*;

#[derive(Asset, TypePath, Clone)]
struct Painting {
    title: String,
}

#[derive(Component)]
struct Frame(Handle<Painting>);

/// Marks the frame inside the gallery. The other frames are posters around town.
#[derive(Component)]
struct Original;

fn hang_everything(mut commands: Commands, mut paintings: ResMut<Assets<Painting>>) {
    let painting = Painting { title: "The Strom".to_string() };
    let original = paintings.add(painting.clone());
    for _ in 0..3 {
        // Cloning the handle copies the ticket, not the painting.
        commands.spawn(Frame(original.clone()));
    }
    commands.spawn((Original, Frame(original)));
}

/// The restorer visits the original, and only the original.
fn fix_title(original: Single<&Frame, With<Original>>, mut paintings: ResMut<Assets<Painting>>) {
    if let Some(mut painting) = paintings.get_mut(&original.0) {
        painting.title = "The Storm".to_string();
    }
}

fn gallery(app: &mut App) {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Painting>()
        .add_systems(Startup, hang_everything);
}

fn describe(frames: Query<(&Frame, Has<Original>)>, paintings: Res<Assets<Painting>>) {
    for (frame, original) in &frames {
        let title = paintings.get(&frame.0).map(|painting| &painting.title);
        println!("{}: {title:?}", if original { "original" } else { "poster" });
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(gallery).add_systems(Update, (fix_title, describe).chain());
    app.update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn open_gallery() -> App {
        let mut app = App::new();
        app.add_plugins(gallery);
        app.update();
        app
    }

    /// The titles seen in all frames: the original's, and the posters'.
    fn titles(app: &mut App) -> (Vec<String>, Vec<String>) {
        let world = app.world_mut();
        let mut frames = world.query::<(&Frame, Has<Original>)>();
        let paintings = world.resource::<Assets<Painting>>();
        let (mut originals, mut posters) = (Vec::new(), Vec::new());
        for (frame, original) in frames.iter(world) {
            let title = paintings.get(&frame.0).expect("a frame is empty").title.clone();
            if original { originals.push(title) } else { posters.push(title) }
        }
        (originals, posters)
    }

    #[test]
    fn four_frames_share_one_painting() {
        let mut app = open_gallery();
        let (originals, posters) = titles(&mut app);
        assert_eq!((originals.len(), posters.len()), (1, 3), "one original and three posters");
        let stored = app.world().resource::<Assets<Painting>>().len();
        assert_eq!(stored, 1, "all four frames should lead to the same stored painting");
    }

    #[test]
    fn fixing_the_original_fixes_every_poster() {
        let mut app = open_gallery();
        assert_eq!(titles(&mut app).0, ["The Strom"], "the mistake is there before the restorer is");
        let mut paintings = app.world_mut().resource_mut::<Assets<Painting>>();
        let calm = paintings.add(Painting { title: "The Calm".to_string() });

        app.world_mut().run_system_once(fix_title).unwrap();
        let (originals, posters) = titles(&mut app);
        assert_eq!(originals, ["The Storm"], "the restorer should fix the original");
        assert_eq!(posters, ["The Storm"; 3], "the posters should show the fixed title too");
        let calm = &app.world().resource::<Assets<Painting>>().get(&calm).unwrap().title;
        assert_eq!(calm, "The Calm", "another painting in the storeroom: hands off!");
    }
}
