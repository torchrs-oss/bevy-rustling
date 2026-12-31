//! scene_parts6 -- "Opening Night"
//!
//! Everything comes together: a stage, a star, a spotlight and two cameras. The
//! audience gets one picture, the stage manager another. On the floor under the
//! star there is a strip of tape, so she knows where to stand. The stage manager
//! must see it, and the audience must not.
//!
//! `Visibility` cannot do that: it hides a thing from everybody. `RenderLayers`
//! can. A camera draws an entity only if they have at least ONE layer in common:
//!
//! ```ignore
//! RenderLayers::layer(3)             // on layer 3 only
//! RenderLayers::from_layers(&[0, 3]) // on both
//! // no `RenderLayers` component:       layer 0
//! ```
//!
//! Lights are components as well. A `SpotLight` shines along its transform's forward
//! direction, so you aim it with `looking_at`, like a camera. Its cone is
//! `outer_angle` wide, in radians, measured from the MIDDLE of the beam to its edge:
//!
//! ```text
//!   lamp *--------------- distance ---------------+ target
//!          `--.  ) outer_angle                    |
//!                `--.                             | radius
//!                     `---.                       |
//!                           `---------------------+
//! ```
//!
//! (A `PointLight` shines in all directions; a `DirectionalLight` is a sun.)
//!
//! Your mission: write `set_the_stage` according to the prompt book below.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/split_screen.rs
//! and https://github.com/bevyengine/bevy/blob/v0.20.1/examples/3d/spotlight.rs

use bevy::camera::visibility::{RenderLayers, VisibleEntities};
use bevy::prelude::*;

#[derive(Component)]
struct Floor;
#[derive(Component)]
struct Star;
#[derive(Component)]
struct TapeMark;
#[derive(Component)]
struct AudienceCamera;
#[derive(Component)]
struct ManagerCamera;

/// Where the star stands, and the middle of her body.
const MARK: Vec3 = Vec3::new(2.0, 0.0, 0.0);
const STAR_CENTRE: Vec3 = Vec3::new(2.0, 1.0, 0.0);
/// Where the lamp hangs, and how wide a circle it should light around the star.
const LAMP: Vec3 = Vec3::new(-4.0, 6.0, 8.0);
const LIT_RADIUS: f32 = 1.5;
/// The render layer for things that are none of the audience's business.
const BACKSTAGE: usize = 1;

// The prompt book:
//
//  1. `Floor` (done): a 12 x 0.2 x 8 block. Its top is at y = 0.
//  2. `Star`: a `Capsule3d` mesh, 2 units tall in total (that is the default size),
//     centred at `STAR_CENTRE`.
//  3. `TapeMark`: a mesh made from `Cuboid::new(0.5, 0.01, 0.1)`, placed at `MARK`.
//     Only on the `BACKSTAGE` layer.
//  4. A `SpotLight` at `LAMP`, aimed at `STAR_CENTRE`. At that distance, the edge of
//     its cone is exactly `LIT_RADIUS` away from the middle of the beam. The star
//     should cast a shadow, so turn on `shadow_maps_enabled`.
//  5. `AudienceCamera` (nearly done): the seats are far away, so give the audience
//     opera glasses: a `PerspectiveProjection` with an `fov` of 30 degrees (Bevy
//     wants radians), wrapped in a `Projection::Perspective(..)`.
//  6. `ManagerCamera`: a second `Camera3d` at (0, 15, 0) looking straight down at the
//     origin, with the back of the stage (-Z) at the top of the picture. It sees
//     what the audience sees AND what is backstage. Two cameras with the same
//     `order` fight over the window, so set `order` to 1 in its `Camera`.
//
// (There is no material on the meshes, because materials belong to the renderer.)
fn set_the_stage(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.spawn((
        Floor,
        Mesh3d(meshes.add(Cuboid::new(12.0, 0.2, 8.0))),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));

    commands.spawn((
        Star,
        Mesh3d(meshes.add(Capsule3d::default())),
        Transform::from_translation(STAR_CENTRE),
    ));

    commands.spawn((
        TapeMark,
        Mesh3d(meshes.add(Cuboid::new(0.5, 0.01, 0.1))),
        Transform::from_translation(MARK),
        RenderLayers::layer(BACKSTAGE),
    ));

    commands.spawn((
        SpotLight {
            outer_angle: (LIT_RADIUS / LAMP.distance(STAR_CENTRE)).atan(),
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_translation(LAMP).looking_at(STAR_CENTRE, Vec3::Y),
    ));

    commands.spawn((
        AudienceCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 30_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(0.0, 3.0, 20.0).looking_at(Vec3::Y, Vec3::Y),
    ));

    commands.spawn((
        ManagerCamera,
        Camera3d::default(),
        Camera { order: 1, ..default() },
        RenderLayers::from_layers(&[0, BACKSTAGE]),
        Transform::from_xyz(0.0, 15.0, 0.0).looking_at(Vec3::ZERO, Vec3::NEG_Z),
    ));
}

/// All that Bevy needs to work out what each camera can see, without drawing it.
fn headless_theatre(app: &mut App) {
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        bevy::mesh::MeshPlugin,
        bevy::camera::CameraPlugin,
    ))
    .add_systems(Startup, set_the_stage);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(headless_theatre);
    app.update();
    let mut cameras = app.world_mut().query::<(&Camera, &VisibleEntities)>();
    for (camera, visible) in cameras.iter(app.world()) {
        let count = visible.len(std::any::TypeId::of::<Mesh3d>());
        println!("the camera with order {} sees {count} meshes", camera.order);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::primitives::Aabb;
    use std::any::{TypeId, type_name};

    fn theatre() -> App {
        let mut app = App::new();
        app.add_plugins(headless_theatre);
        app.update();
        app.update();
        app
    }

    #[track_caller]
    fn the<C: Component>(app: &mut App) -> Entity {
        let mut query = app.world_mut().query_filtered::<Entity, With<C>>();
        let name = type_name::<C>().rsplit("::").next().unwrap();
        query
            .single(app.world())
            .unwrap_or_else(|_| panic!("there should be exactly one entity with `{name}`"))
    }

    fn get<C: Component + Clone>(app: &App, entity: Entity) -> C {
        let name = type_name::<C>().rsplit("::").next().unwrap();
        let value = app.world().get::<C>(entity).cloned();
        value.unwrap_or_else(|| panic!("a `{name}` component is missing"))
    }

    /// Does the camera draw the mesh of this entity?
    fn sees(app: &App, camera: Entity, entity: Entity) -> bool {
        let visible = app.world().get::<VisibleEntities>(camera).unwrap();
        visible.get(TypeId::of::<Mesh3d>()).contains(&entity)
    }

    /// The corners of the box around the entity's mesh, in the world.
    fn bounds(app: &App, entity: Entity) -> (Vec3, Vec3) {
        let place = get::<GlobalTransform>(app, entity).translation();
        let aabb = get::<Aabb>(app, entity);
        (place + Vec3::from(aabb.min()), place + Vec3::from(aabb.max()))
    }

    #[test]
    fn the_star_stands_on_her_mark() {
        let mut app = theatre();
        let star = the::<Star>(&mut app);
        let (min, max) = bounds(&app, star);
        assert!(min.distance(Vec3::new(1.5, 0.0, -0.5)) < 0.01, "her box starts at {min}");
        assert!(max.distance(Vec3::new(2.5, 2.0, 0.5)) < 0.01, "her box ends at {max}");

        let tape = the::<TapeMark>(&mut app);
        let (min, max) = bounds(&app, tape);
        assert!(((min + max) / 2.0).distance(MARK) < 0.01, "the tape is not at `MARK`");
        assert!((max - min).distance(Vec3::new(0.5, 0.01, 0.1)) < 0.001, "wrong size of tape");
    }

    #[test]
    fn the_audience_does_not_see_the_tape() {
        let mut app = theatre();
        let audience = the::<AudienceCamera>(&mut app);
        let (floor, star) = (the::<Floor>(&mut app), the::<Star>(&mut app));
        let tape = the::<TapeMark>(&mut app);
        assert!(sees(&app, audience, floor), "the audience should see the floor");
        assert!(sees(&app, audience, star), "the audience should see the star");
        assert!(!sees(&app, audience, tape), "the audience can see the tape on the floor");
    }

    #[test]
    fn the_stage_manager_sees_everything() {
        let mut app = theatre();
        let manager = the::<ManagerCamera>(&mut app);
        let (floor, star) = (the::<Floor>(&mut app), the::<Star>(&mut app));
        let tape = the::<TapeMark>(&mut app);
        assert!(sees(&app, manager, floor), "the stage manager should see the floor");
        assert!(sees(&app, manager, star), "the stage manager should see the star");
        assert!(sees(&app, manager, tape), "the stage manager should see the tape");

        let place = get::<GlobalTransform>(&app, manager);
        assert!(place.translation().distance(Vec3::Y * 15.0) < 0.01, "hang it at (0, 15, 0)");
        assert!(place.forward().dot(Vec3::NEG_Y) > 0.999, "it should look straight down");
        assert!(place.up().dot(Vec3::NEG_Z) > 0.999, "-Z should be at the top of its picture");
        let order = |camera| get::<Camera>(&app, camera).order;
        assert_eq!(order(manager), 1, "the stage manager's camera should have order 1");
    }

    #[test]
    fn the_audience_has_opera_glasses() {
        let mut app = theatre();
        let audience = the::<AudienceCamera>(&mut app);
        let Projection::Perspective(lens) = get::<Projection>(&app, audience) else {
            panic!("the audience needs a perspective projection");
        };
        let degrees = lens.fov.to_degrees();
        assert!((degrees - 30.0).abs() < 0.01, "the fov should be 30 degrees, not {degrees}");
        assert_eq!(get::<Camera>(&app, audience).order, 0, "leave the audience's order at 0");
    }

    #[test]
    fn the_spotlight_is_on_the_star() {
        let mut app = theatre();
        let lamp = the::<SpotLight>(&mut app);
        let (light, place) = (get::<SpotLight>(&app, lamp), get::<GlobalTransform>(&app, lamp));
        assert!(place.translation().distance(LAMP) < 0.01, "the lamp should hang at `LAMP`");

        let to_star = STAR_CENTRE - LAMP;
        assert!(place.forward().dot(to_star.normalize()) > 0.999, "the beam misses the star");
        let radius = light.outer_angle.tan() * to_star.length();
        assert!(
            (radius - LIT_RADIUS).abs() < 0.001,
            "the lit circle should have a radius of {LIT_RADIUS}, but it is {radius}"
        );
        assert!(light.range > to_star.length(), "the light does not reach the star");
        assert!(light.intensity > 0.0, "the lamp is off");
        assert!(light.shadow_maps_enabled, "the star casts no shadow");
    }
}
