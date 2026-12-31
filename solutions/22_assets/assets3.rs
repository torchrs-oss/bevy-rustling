//! assets3 -- "The Overzealous Janitor"
//!
//! Every night a janitor clears the storeroom. His rule: a painting nobody holds a
//! ticket for is rubbish. And yet The Storm, whose frame came down a week ago, is still
//! in the storeroom. Somebody is holding on to it.
//!
//! The handle you get from `Assets::add` is a *strong* handle. Bevy counts these:
//! while at least one exists, the asset stays. When the last one is dropped (its
//! entity is despawned, say), the asset is removed in the next frame.
//!
//! Sometimes you want to point at an asset without keeping it alive. That is an
//! `AssetId<T>`: get one with `handle.id()`. It is `Copy`, it is not counted, and
//! looking it up gives `None` once the asset is gone.
//!
//! |              | keeps the asset | looking it up            |
//! |--------------|-----------------|--------------------------|
//! | `Handle<T>`  | yes             | `paintings.get(&handle)` |
//! | `AssetId<T>` | no              | `paintings.get(id)`      |
//!
//! The gallery's rules:
//! 1. A painting stays as long as a frame shows it.
//! 2. When its frame is taken down, the painting leaves the storeroom, unless
//!    somebody else still has a handle to it.
//! 3. The catalogue lists every painting, but never keeps one in the building.
//!
//! Your mission: somebody mixed up who holds the handles. Put it right.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/asset/enum.Handle.html

use bevy::prelude::*;

#[derive(Asset, TypePath)]
struct Painting {
    title: String,
}

/// The frame owns its painting: a strong handle.
#[derive(Component)]
struct Frame(Handle<Painting>);

/// The catalogue only knows about the paintings: ids do not keep anything alive.
#[derive(Resource, Default)]
struct Catalogue(Vec<AssetId<Painting>>);

fn hang_paintings(
    mut commands: Commands,
    mut paintings: ResMut<Assets<Painting>>,
    mut catalogue: ResMut<Catalogue>,
) {
    for title in ["The Storm", "The Calm"] {
        let painting = paintings.add(Painting { title: title.to_string() });
        catalogue.0.push(painting.id());
        commands.spawn((Name::new(title), Frame(painting)));
    }
}

/// Goes through the catalogue and returns the titles that are still in the building.
fn still_here(catalogue: Res<Catalogue>, paintings: Res<Assets<Painting>>) -> Vec<String> {
    let mut titles = Vec::new();
    for entry in &catalogue.0 {
        if let Some(painting) = paintings.get(*entry) {
            titles.push(painting.title.clone());
        }
    }
    titles
}

fn gallery(app: &mut App) {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Painting>()
        .init_resource::<Catalogue>()
        .add_systems(Startup, hang_paintings);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(gallery)
        .add_systems(Update, still_here.pipe(|titles: In<Vec<String>>| println!("{:?}", *titles)));
    app.update();
    app.update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// Lets a few nights pass, then reads the catalogue.
    fn next_morning(app: &mut App) -> Vec<String> {
        for _ in 0..3 {
            app.update();
        }
        app.world_mut().run_system_once(still_here).unwrap()
    }

    fn take_down(app: &mut App, title: &str) {
        let world = app.world_mut();
        let mut frames = world.query_filtered::<(Entity, &Name), With<Frame>>();
        let (frame, _) = frames
            .iter(world)
            .find(|(_, name)| name.as_str() == title)
            .expect("every painting should have a frame with its name");
        world.despawn(frame);
    }

    #[test]
    fn rule_1_paintings_on_the_wall_stay() {
        let mut app = App::new();
        app.add_plugins(gallery);
        assert_eq!(
            next_morning(&mut app),
            ["The Storm", "The Calm"],
            "both paintings hang on the wall, so the janitor must not touch them"
        );
        take_down(&mut app, "The Storm");
        assert!(
            next_morning(&mut app).contains(&"The Calm".to_string()),
            "The Calm still hangs on the wall"
        );
    }

    #[test]
    fn rule_3_the_catalogue_points_at_its_paintings() {
        let mut app = App::new();
        app.add_plugins(gallery);
        next_morning(&mut app);
        // A visitor holds handles to a painting of her own, and to The Calm, which gets
        // a new title.
        let mut paintings = app.world_mut().resource_mut::<Assets<Painting>>();
        let _hers = paintings.add(Painting { title: "Not in the catalogue".to_string() });
        let calm = paintings.iter().find(|(_, p)| p.title == "The Calm").unwrap().0;
        let _ticket = paintings.get_strong_handle(calm).unwrap();
        paintings.get_mut(calm).unwrap().title = "The Quiet".to_string();
        take_down(&mut app, "The Calm");
        assert_eq!(
            next_morning(&mut app),
            ["The Storm", "The Quiet"],
            "the catalogue should find exactly its own paintings, by id, as long as anybody \
             (here: a visitor) has a handle to them"
        );
    }

    #[test]
    fn rules_2_and_3_a_painting_leaves_with_its_frame() {
        let mut app = App::new();
        app.add_plugins(gallery);
        next_morning(&mut app);

        take_down(&mut app, "The Storm");
        assert_eq!(
            next_morning(&mut app),
            ["The Calm"],
            "The Storm was taken down. Who is still holding a handle to it?"
        );
        take_down(&mut app, "The Calm");
        next_morning(&mut app);
        let stored = app.world().resource::<Assets<Painting>>().len();
        assert_eq!(stored, 0, "all frames are gone, so the storeroom should be empty");
        assert_eq!(
            app.world().resource::<Catalogue>().0.len(),
            2,
            "the catalogue should still list both paintings, even though they are gone"
        );
    }
}
