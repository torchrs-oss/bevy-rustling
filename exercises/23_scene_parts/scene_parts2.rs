//! scene_parts2 -- "Follow the Pointer"
//!
//! The follow spot is a circle of light that chases the actors. Its operator
//! points at the picture with a mouse, and the light should land there. Instead it
//! swings off into the wings, because two coordinate systems are being mixed up:
//!
//! * The pointer is in VIEWPORT coordinates: pixels, (0, 0) in the top left corner,
//!   y grows DOWNWARDS. `window.cursor_position()` returns it as an `Option<Vec2>`
//!   (`None` while the pointer is outside the window).
//! * The light is in WORLD coordinates: units, y grows UPWARDS, and what a pixel
//!   means depends on where the camera is, how it is turned and how far it is zoomed.
//!
//! The camera knows how to translate, given its own `GlobalTransform`:
//!
//! ```ignore
//! camera.world_to_viewport(camera_transform, world_point)?    // Vec3 -> Vec2
//! camera.viewport_to_world_2d(camera_transform, pixel)?       // Vec2 -> Vec2
//! camera.viewport_to_world(camera_transform, pixel)?          // Vec2 -> a 3D ray
//! ```
//!
//! They return a `Result`, since a camera that has not drawn anything yet cannot
//! know the answer. A system may return Bevy's `Result` too, so `?` works in it.
//!
//! A `Window` is just a component on an entity, and the main one carries the marker
//! `PrimaryWindow`. That is why this puzzle can run without a screen.
//!
//! Your mission: put the light where the operator points.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/2d/2d_viewport_to_world.rs

use bevy::camera::{CameraProjection, RenderTargetInfo};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

#[derive(Component)]
struct FollowSpot;

fn aim_follow_spot(
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut spot: Single<&mut Transform, With<FollowSpot>>,
) -> Result {
    let (camera, camera_transform) = *camera;

    let Some(pointer) = window.cursor_position() else {
        return Ok(()); // The operator is on a break: leave the light alone.
    };

    // TODO: `pointer` is in pixels, but the light needs a place in the world. Let
    // the camera translate, and keep the light's `z` as it is.
    spot.translation.x = pointer.x;
    spot.translation.y = pointer.y;
    Ok(())
}

/// Nothing to fix here. In a real app the renderer tells each camera how big its
/// picture is. This course has no renderer, so this small system stands in for it.
fn stand_in_for_the_renderer(
    window: Single<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Camera, &mut Projection)>,
) {
    for (mut camera, mut projection) in &mut cameras {
        projection.update(window.width(), window.height());
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: window.physical_size(),
            scale_factor: window.scale_factor(),
        });
    }
}

fn lighting_desk(app: &mut App) {
    app.add_plugins(TransformPlugin)
        .add_systems(First, stand_in_for_the_renderer)
        .add_systems(Update, aim_follow_spot);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighting_desk);
    let mut window = Window { resolution: (800, 600).into(), ..default() };
    window.set_cursor_position(Some(Vec2::new(400.0, 300.0)));
    app.world_mut().spawn((window, PrimaryWindow));
    app.world_mut().spawn(Camera2d);
    let spot = app.world_mut().spawn((FollowSpot, Transform::default())).id();
    app.update();
    let place = app.world().get::<Transform>(spot).unwrap().translation;
    println!("pointing at the middle of the window lights up {place}");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    struct Theatre { app: App, window: Entity, spot: Entity }

    impl Theatre {
        /// An 800 x 600 window, and a camera that shows `zoom` units per pixel.
        fn new(camera: Transform, zoom: f32) -> Self {
            let mut app = App::new();
            app.add_plugins(lighting_desk);
            let window = Window { resolution: (800, 600).into(), ..default() };
            let window = app.world_mut().spawn((window, PrimaryWindow)).id();
            app.world_mut().spawn((
                Camera2d,
                camera,
                Projection::Orthographic(OrthographicProjection {
                    scale: zoom,
                    ..OrthographicProjection::default_2d()
                }),
            ));
            let spot = Transform::from_xyz(7.0, 7.0, 5.0);
            let spot = app.world_mut().spawn((FollowSpot, spot)).id();
            app.update(); // Computes the camera's `GlobalTransform`.
            Theatre { app, window, spot }
        }

        /// Moves the pointer, runs a frame and returns the place of the light.
        fn point_at(&mut self, pointer: Option<Vec2>) -> Vec3 {
            let mut window = self.app.world_mut().get_mut::<Window>(self.window).unwrap();
            window.set_cursor_position(pointer);
            self.app.update();
            self.app.world().get::<Transform>(self.spot).unwrap().translation
        }
    }

    #[track_caller]
    fn assert_lit(got: Vec3, want: Vec3, what: &str) {
        assert!(got.distance(want) < 0.01, "{what}: expected {want}, but the light is at {got}");
    }

    #[test]
    fn the_light_lands_under_the_pointer() {
        let mut theatre = Theatre::new(Transform::default(), 1.0);
        let lit = theatre.point_at(Some(Vec2::new(400.0, 300.0)));
        assert_lit(lit, Vec3::new(0.0, 0.0, 5.0), "middle of the window");
        let lit = theatre.point_at(Some(Vec2::new(0.0, 0.0)));
        assert_lit(lit, Vec3::new(-400.0, 300.0, 5.0), "top left corner");
        let lit = theatre.point_at(Some(Vec2::new(600.0, 500.0)));
        assert_lit(lit, Vec3::new(200.0, -200.0, 5.0), "right of and below the middle");
    }

    #[test]
    fn a_moved_zoomed_or_turned_camera_is_taken_into_account() {
        let mut theatre = Theatre::new(Transform::from_xyz(50.0, -20.0, 0.0), 0.1);
        let lit = theatre.point_at(Some(Vec2::new(400.0, 300.0)));
        assert_lit(lit, Vec3::new(50.0, -20.0, 5.0), "middle, camera at (50, -20)");
        let lit = theatre.point_at(Some(Vec2::new(700.0, 100.0)));
        assert_lit(lit, Vec3::new(80.0, 0.0, 5.0), "upper right, camera zoomed in ten times");

        // Now the camera lies on its left side: its "up" is the world's "left".
        let camera = Transform::from_rotation(Quat::from_rotation_z(90_f32.to_radians()));
        let lit = Theatre::new(camera, 1.0).point_at(Some(Vec2::new(500.0, 300.0)));
        assert_lit(lit, Vec3::new(0.0, 100.0, 5.0), "right of the middle, camera turned by 90 degrees");
    }

    #[test]
    fn the_light_rests_while_the_pointer_is_outside() {
        let mut theatre = Theatre::new(Transform::default(), 1.0);
        let lit = theatre.point_at(None);
        assert_lit(lit, Vec3::new(7.0, 7.0, 5.0), "pointer outside the window");
    }
}
