//! scene_parts1 -- "The Best Seat in the House"
//!
//! The Grand Rustling Theatre has hired you to stage its new play. Its first
//! rule is about the audience: whatever the shape of their window, they must see
//! the WHOLE stage, and nothing may look stretched. Tonight they can hardly see
//! the actors at all: every one of them is a speck.
//!
//! A camera is an ordinary entity. `Camera2d` (or `Camera3d`) requires `Camera`,
//! `Transform` and `Projection`. The transform says where the camera is, and the
//! `Projection` says how much of the world fits into the picture:
//!
//! * `Projection::Perspective(..)`: far things look smaller (default in 3D)
//! * `Projection::Orthographic(..)`: distance does not matter (default in 2D)
//!
//! For the orthographic one, `scaling_mode` picks the visible area in world units:
//!
//! | `ScalingMode`                      | what you see                              |
//! |------------------------------------|-------------------------------------------|
//! | `WindowSize`                       | 1 unit per pixel (the default)            |
//! | `Fixed { width, height }`          | exactly this area, stretched to fit       |
//! | `FixedVertical { viewport_height }`| this height; the width follows the window |
//! | `AutoMin { min_width, min_height }`| at least this area, not stretched         |
//! | `AutoMax { max_width, max_height }`| at most this area, not stretched          |
//!
//! To change one field and keep the good 2D defaults for the rest, start from
//! `..OrthographicProjection::default_2d()`.
//!
//! Your mission: give the camera a projection that obeys the first rule.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/camera/projection_zoom.rs

use bevy::camera::{CameraProjection, ScalingMode};
use bevy::prelude::*;

/// The stage is 16 by 9 world units, centred on the origin.
const STAGE: Vec2 = Vec2::new(16.0, 9.0);

fn seat_the_audience(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: STAGE.x,
                min_height: STAGE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, seat_the_audience);
    app.update();
    let mut cameras = app.world_mut().query::<&Projection>();
    let projection = cameras.single(app.world()).unwrap();
    for (w, h) in [(1920.0, 1080.0), (1000.0, 1000.0), (400.0, 900.0)] {
        println!("{w} x {h} window shows {:?}", visible_area(projection, w, h));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----

/// The size of the world area seen through a window of the given size. In a real
/// app, Bevy's renderer calls `update` whenever the window is resized.
fn visible_area(projection: &Projection, width: f32, height: f32) -> Vec2 {
    let mut projection = projection.clone();
    projection.update(width, height);
    match projection {
        Projection::Orthographic(ortho) => ortho.area.size(),
        _ => panic!("a flat 2D stage needs an orthographic projection"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the setup and returns the audience's camera.
    fn seat() -> (Projection, GlobalTransform) {
        let mut app = App::new();
        app.add_systems(Startup, seat_the_audience);
        app.update();
        let mut cameras = app
            .world_mut()
            .query_filtered::<(&Projection, &Transform), With<Camera2d>>();
        let (projection, transform) = cameras
            .single(app.world())
            .expect("there should be exactly one `Camera2d`");
        (projection.clone(), GlobalTransform::from(*transform))
    }

    const WINDOWS: [(f32, f32); 5] = [
        (1920.0, 1080.0),
        (1280.0, 720.0),
        (1000.0, 1000.0),
        (400.0, 900.0),
        (3000.0, 600.0),
    ];

    #[test]
    fn the_whole_stage_is_visible_and_fills_the_picture() {
        let (projection, _) = seat();
        for (w, h) in WINDOWS {
            let seen = visible_area(&projection, w, h);
            assert!(
                seen.x > STAGE.x - 0.01 && seen.y > STAGE.y - 0.01,
                "a {w}x{h} window shows only {seen} units: part of the 16 x 9 stage is cut off"
            );
            assert!(
                seen.x < STAGE.x + 0.01 || seen.y < STAGE.y + 0.01,
                "a {w}x{h} window shows {seen} units: the stage (16 x 9) should fill the \
                 picture in at least one direction, or the actors are just specks"
            );
        }
    }

    #[test]
    fn nothing_is_stretched() {
        let (projection, _) = seat();
        for (w, h) in WINDOWS {
            let seen = visible_area(&projection, w, h);
            assert!(
                (seen.x / seen.y - w / h).abs() < 0.01,
                "a {w}x{h} window shows {seen} units: other proportions, so circles become eggs"
            );
        }
    }

    #[test]
    fn layers_in_front_of_and_behind_the_actors_are_visible() {
        let (mut projection, camera) = seat();
        projection.update(1600.0, 900.0);
        let clip_from_world = projection.get_clip_from_view() * camera.affine().inverse();
        for z in [-50.0, 0.0, 50.0] {
            // The GPU keeps what ends up with a depth between 0 (far) and 1 (near).
            let depth = clip_from_world.project_point3(Vec3::new(0.0, 0.0, z)).z;
            assert!(
                (0.0..=1.0).contains(&depth),
                "a prop at z = {z} is clipped away: 2D scenes use z for layering, so keep \
                 the 2D defaults for `near` and `far`"
            );
        }
    }
}
