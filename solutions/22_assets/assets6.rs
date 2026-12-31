//! assets6 -- "The Plaque Painter"
//!
//! Below every frame is a brass plaque with the painting's title. The plaque painter
//! is diligent: he repaints every plaque in every single frame of the game. The
//! gallery is running out of paint.
//!
//! He only has to work when a painting changes. `Changed<Frame>` does not help: the
//! handle in the frame stays the same, while the asset behind it changes. But
//! `Assets<T>` reports what happens to it, with messages of type `AssetEvent<T>`:
//!
//! | message                         | sent when the asset ...                    |
//! |---------------------------------|--------------------------------------------|
//! | `Added { id }`                  | was put into `Assets<T>`                   |
//! | `Modified { id }`               | was changed through `get_mut`, or replaced |
//! | `Removed { id }`                | was taken out of `Assets<T>`               |
//! | `Unused { id }`                 | lost its last strong handle                |
//! | `LoadedWithDependencies { id }` | was loaded, and all it needs is there too  |
//!
//! You read them with a normal `MessageReader<AssetEvent<Painting>>`. The `id` is an
//! `AssetId`; compare it with `frame.0.id()`. The messages are sent in `PostUpdate`,
//! so a system in `Update` sees them one frame later.
//!
//! The painter's rules:
//! 1. When a painting is added or modified, its plaques are repainted with its title,
//!    even if that is still the same.
//! 2. When a painting is removed, its plaques say "On loan".
//! 3. Each repainted plaque costs one pot of paint. No message about its painting
//!    means no paint, even if a visitor has scribbled on the plaque.
//!
//! Your mission: make the painter listen to `AssetEvent`s.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/asset/enum.AssetEvent.html

use bevy::prelude::*;

#[derive(Asset, TypePath)]
struct Painting {
    title: String,
}

#[derive(Component)]
#[require(Plaque)]
struct Frame(Handle<Painting>);

#[derive(Component, Default, Debug)]
struct Plaque(String);

/// How many pots of paint have been used so far.
#[derive(Resource, Default)]
struct PotsUsed(u32);

fn paint_plaques(
    mut events: MessageReader<AssetEvent<Painting>>,
    mut plaques: Query<(&Frame, &mut Plaque)>,
    paintings: Res<Assets<Painting>>,
    mut pots: ResMut<PotsUsed>,
) {
    for event in events.read() {
        // Only three of the messages are interesting for a plaque.
        let (AssetEvent::Added { id } | AssetEvent::Modified { id } | AssetEvent::Removed { id }) =
            event
        else {
            continue;
        };
        for (frame, mut plaque) in &mut plaques {
            if frame.0.id() != *id {
                continue;
            }
            plaque.0 = match paintings.get(*id) {
                Some(painting) => painting.title.clone(),
                None => "On loan".to_string(),
            };
            pots.0 += 1;
        }
    }
}

fn gallery(app: &mut App) {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Painting>()
        .init_resource::<PotsUsed>()
        .add_systems(Update, paint_plaques);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(gallery);
    let storm = Painting { title: "The Storm".to_string() };
    let handle = app.world_mut().resource_mut::<Assets<Painting>>().add(storm);
    let frame = app.world_mut().spawn(Frame(handle)).id();
    for _ in 0..100 {
        app.update();
    }
    println!("{:?}", app.world().get::<Plaque>(frame));
    println!("Pots used in 100 frames: {}", app.world().resource::<PotsUsed>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    struct Gallery {
        app: App,
        storm: Handle<Painting>,
        /// Two frames show The Storm, the third one shows The Calm.
        frames: [Entity; 3],
    }

    impl Gallery {
        fn open() -> Self {
            let mut app = App::new();
            app.add_plugins(gallery);
            let mut paintings = app.world_mut().resource_mut::<Assets<Painting>>();
            let storm = paintings.add(Painting { title: "The Storm".to_string() });
            let calm = paintings.add(Painting { title: "The Calm".to_string() });
            let frames = [storm.clone(), storm.clone(), calm]
                .map(|painting| app.world_mut().spawn(Frame(painting)).id());
            let mut gallery = Gallery { app, storm, frames };
            gallery.a_few_frames_later();
            gallery
        }

        fn a_few_frames_later(&mut self) {
            for _ in 0..4 {
                self.app.update();
            }
        }

        fn paintings(&mut self) -> Mut<'_, Assets<Painting>> {
            self.app.world_mut().resource_mut::<Assets<Painting>>()
        }

        fn plaques(&self) -> [&str; 3] {
            self.frames.map(|frame| self.app.world().get::<Plaque>(frame).unwrap().0.as_str())
        }

        fn scribble_on_all_plaques(&mut self) {
            for frame in self.frames {
                self.app.world_mut().get_mut::<Plaque>(frame).unwrap().0 = "Bob was here".into();
            }
        }

        fn pots(&self) -> u32 {
            self.app.world().resource::<PotsUsed>().0
        }
    }

    #[test]
    fn rule_1_new_and_modified_paintings() {
        let mut gallery = Gallery::open();
        assert_eq!(
            gallery.plaques(),
            ["The Storm", "The Storm", "The Calm"],
            "all paintings were added, so all plaques should have a title"
        );
        let storm = gallery.storm.clone();
        gallery.paintings().get_mut(&storm).unwrap().title = "The Tempest".to_string();
        gallery.a_few_frames_later();
        assert_eq!(
            gallery.plaques(),
            ["The Tempest", "The Tempest", "The Calm"],
            "The Storm was renamed, and two frames show it"
        );
    }

    #[test]
    fn rule_2_removed_paintings() {
        let mut gallery = Gallery::open();
        let storm = gallery.storm.clone();
        gallery.paintings().remove(&storm);
        gallery.a_few_frames_later();
        assert_eq!(
            gallery.plaques(),
            ["On loan", "On loan", "The Calm"],
            "The Storm was removed, and two frames showed it"
        );
    }

    #[test]
    fn rule_3_no_message_no_paint() {
        let mut gallery = Gallery::open();
        assert_eq!(gallery.pots(), 3, "three new plaques cost three pots");

        gallery.scribble_on_all_plaques();
        gallery.a_few_frames_later();
        assert_eq!(gallery.pots(), 3, "no painting changed, so no paint should be used");
        assert_eq!(
            gallery.plaques(),
            ["Bob was here"; 3],
            "without a message, the painter should not even notice the scribbles"
        );

        let storm = gallery.storm.clone();
        // The second time, the title stays the same. The painting is `Modified` anyway.
        for pots in [5, 7] {
            gallery.scribble_on_all_plaques();
            gallery.paintings().get_mut(&storm).unwrap().title = "The Tempest".to_string();
            gallery.a_few_frames_later();
            assert_eq!(gallery.pots(), pots, "two frames show the modified painting: two more pots");
            assert_eq!(
                gallery.plaques(),
                ["The Tempest", "The Tempest", "Bob was here"],
                "exactly the plaques of the modified painting should be repainted"
            );
        }
    }
}
