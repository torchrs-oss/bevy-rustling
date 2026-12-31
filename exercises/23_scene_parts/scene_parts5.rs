//! scene_parts5 -- "Cardboard and Paint"
//!
//! Tonight: Jack and the Beanstalk, in cardboard. The beanstalk grows into the
//! cellar, and when the giant turns around, his speech bubble is mirrored too.
//!
//! A `Sprite` is a flat picture. How it is drawn is decided by its own fields:
//!
//! * `image`: a `Handle<Image>`, and `color`: a tint for it
//! * `custom_size`: `Some(size)` in world units, or `None` for the size of the image
//! * `flip_x`, `flip_y`: mirror the picture
//!
//! There is also `Anchor`, a separate component. It says which point of the picture
//! sits at the entity's `Transform`. The default is `Anchor::CENTER`. With
//! `Anchor::TOP_LEFT`, say, the picture hangs to the right of and below that point.
//!
//! These change the picture ONLY. The `Transform` also applies to every child.
//!
//! Your mission: root the beanstalk to the floor, and turn the giant's picture
//! around without mirroring what is attached to him.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/sprite_flipping.rs

use bevy::prelude::*;
use bevy::sprite::Anchor;

#[derive(Component)]
struct Beanstalk;
#[derive(Component)]
struct Giant;
#[derive(Component)]
struct Jack;
#[derive(Component)]
struct SpeechBubble;

fn set_the_stage(mut commands: Commands) {
    // The floor is at y = 0.
    // TODO: the bottom edge of the beanstalk should be on the floor, and stay there
    // when it grows. Its `Transform` is right: that is where it was planted.
    commands.spawn((
        Beanstalk,
        Sprite::from_color(Color::srgb(0.2, 0.7, 0.2), Vec2::new(1.0, 2.0)),
        Transform::from_xyz(3.0, 0.0, 0.0),
    ));

    commands.spawn((Jack, Sprite::sized(Vec2::new(1.0, 2.0)), Transform::from_xyz(-5.0, 1.0, 0.0)));

    // The giant's picture was painted looking to the RIGHT.
    commands.spawn((
        Giant,
        Sprite::sized(Vec2::new(4.0, 6.0)),
        Transform::from_xyz(0.0, 3.0, 0.0),
        children![
            (SpeechBubble, Text2d::new("Fee-fi-fo-fum!"), Transform::from_xyz(2.0, 4.0, 1.0)),
        ],
    ));
}

/// The beanstalk gets one unit taller every frame.
fn grow(mut beanstalks: Query<&mut Sprite, With<Beanstalk>>) {
    for mut sprite in &mut beanstalks {
        if let Some(size) = &mut sprite.custom_size {
            size.y += 1.0;
        }
    }
}

// TODO: a negative scale mirrors the giant AND his speech bubble. Mirror only the
// picture. (You will need another component than `Transform`.)
fn giant_faces_jack(
    jack: Single<&Transform, (With<Jack>, Without<Giant>)>,
    mut giant: Single<&mut Transform, With<Giant>>,
) {
    let jack_is_left = jack.translation.x < giant.translation.x;
    giant.scale.x = if jack_is_left { -1.0 } else { 1.0 };
}

fn pantomime(app: &mut App) {
    app.add_plugins(TransformPlugin)
        .add_systems(Startup, set_the_stage)
        .add_systems(Update, (grow, giant_faces_jack));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(pantomime).update();
    let mut sprites = app.world_mut().query::<(&Sprite, &Anchor)>();
    for (sprite, anchor) in sprites.iter(app.world()) {
        println!("size {:?}, {anchor:?}, mirrored: {}", sprite.custom_size, sprite.flip_x);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn theatre() -> App {
        let mut app = App::new();
        app.add_plugins(pantomime).update();
        app
    }

    fn the<C: Component>(app: &mut App) -> Entity {
        let mut query = app.world_mut().query_filtered::<Entity, With<C>>();
        query.single(app.world()).expect("somebody is missing on the stage")
    }

    /// Asks Bevy whether the picture of `entity` covers this point of the world.
    fn covers(app: &App, entity: Entity, point: Vec2) -> bool {
        let entity = app.world().entity(entity);
        let transform = entity.get::<GlobalTransform>().unwrap();
        let local = transform.affine().inverse().transform_point3(point.extend(0.0));
        let (sprite, anchor) = entity.components::<(&Sprite, &Anchor)>();
        let (images, atlases) = (Assets::default(), Assets::default());
        sprite.compute_pixel_space_point(local.truncate(), *anchor, &images, &atlases).is_ok()
    }

    #[test]
    fn the_beanstalk_is_rooted_to_the_floor() {
        let mut app = theatre();
        let stalk = the::<Beanstalk>(&mut app);
        for height in [3.0, 4.0, 5.0] {
            let covers = |y: f32| covers(&app, stalk, Vec2::new(3.0, y));
            assert!(!covers(-0.1), "at height {height}, the beanstalk sticks into the cellar");
            assert!(covers(0.1), "at height {height}, the beanstalk hovers above the floor");
            assert!(covers(height - 0.1), "the beanstalk should reach up to y = {height}");
            assert!(!covers(height + 0.1), "the beanstalk should end at y = {height}");
            app.update();
        }
        for x in [2.6, 3.4] {
            assert!(covers(&app, stalk, Vec2::new(x, 1.0)), "the stalk should be centred on x = 3");
        }
        let planted = app.world().get::<Transform>(stalk).unwrap().translation;
        assert_eq!(planted, Vec3::X * 3.0, "leave it planted at x = 3, move only its picture");
    }

    #[test]
    fn the_giant_always_faces_jack() {
        let mut app = theatre();
        let (jack, giant) = (the::<Jack>(&mut app), the::<Giant>(&mut app));
        for (x, giant_x, mirrored) in
            [(-5.0, 0.0, true), (5.0, 0.0, false), (5.0, 8.0, true), (-1.0, -4.0, false)]
        {
            for (who, x) in [(jack, x), (giant, giant_x)] {
                app.world_mut().get_mut::<Transform>(who).unwrap().translation.x = x;
            }
            app.update();
            let flipped = app.world().get::<Sprite>(giant).unwrap().flip_x;
            assert_eq!(flipped, mirrored, "Jack is at x = {x}, the giant at {giant_x}: is he mirrored?");
        }
    }

    #[test]
    fn the_speech_bubble_stays_readable() {
        let mut app = theatre();
        let bubble = the::<SpeechBubble>(&mut app);
        let place = app.world().get::<GlobalTransform>(bubble).unwrap();
        assert_eq!(place.scale(), Vec3::ONE, "the speech bubble is mirrored or resized");
        assert!(place.right().x > 0.0, "the audience sees the bubble from behind");
        assert_eq!(place.translation(), Vec3::new(2.0, 7.0, 1.0), "the speech bubble moved");
    }
}
