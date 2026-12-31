//! render_world4 -- "The Self-Tracing Lamp"
//!
//! Most extraction is dull: "copy this component to my partner, every frame". Bevy
//! writes such systems for you. Derive the trait, name the target sub-app, and add
//! the matching plugin to the main app:
//!
//! ```ignore
//! #[derive(Component, Clone, ExtractComponent)]
//! #[extract_app(MyApp)]
//! struct Hat(u32);
//!
//! app.add_plugins(ExtractComponentPlugin::<Hat, MyApp>::default());
//! ```
//!
//! That also makes `Hat` require `SyncToSubWorld<MyApp>`, and takes the copy off the
//! partner when the original is removed. `ExtractResource` and
//! `ExtractResourcePlugin` do the same for a resource, copying it when it changed.
//! (But a resource removed from the main world stays behind in the sub world.)
//!
//! One trap: these plugins add a system to the sub-app while they are being built.
//! If there is no such sub-app yet, they carry on without it, and a component plugin
//! does not even complain. That is deliberate: a game without a GPU has no render
//! world, and its plugins should still load.
//!
//! Your mission: the puppets' `Pose` is set up for extraction, yet never arrives.
//! Find out why. Then get the `LampColor` across too.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/extract/extract_component/struct.ExtractComponentPlugin.html

use bevy::app::AppLabel;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::extract::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::extract::extract_resource::{ExtractResource, ExtractResourcePlugin};
use bevy::extract::sync_world::MainEntity;
use bevy::extract::ExtractPlugin;
use bevy::prelude::*;

#[derive(AppLabel, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct ScreenApp;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Cast;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CastSystems {
    ApplyExtracted,
    Cleanup,
}

fn cast_schedule() -> Schedule {
    let mut schedule = Schedule::new(Cast);
    schedule.configure_sets((CastSystems::ApplyExtracted, CastSystems::Cleanup).chain());
    schedule
}

#[derive(Component, Clone, Debug, PartialEq, ExtractComponent)]
#[extract_app(ScreenApp)]
enum Pose {
    Bowing,
    Dancing,
}

// TODO: make this resource extractable to the `ScreenApp`. It should cross over when it
// changed, and only then.
#[derive(Resource, Clone, Debug, PartialEq)]
struct LampColor(&'static str);

/// Builds the screen sub-app, with its schedule.
fn screen_plugin(app: &mut App) {
    app.add_plugins(ExtractPlugin::<ScreenApp>::new(
        |_stage, _screen| {},
        cast_schedule,
        Cast.intern(),
        CastSystems::ApplyExtracted.intern(),
        CastSystems::Cleanup.intern(),
    ));
    app.sub_app_mut(ScreenApp).update_schedule = Some(Cast.intern());
}

fn theatre(app: &mut App) {
    app.insert_resource(LampColor("amber"));
    // TODO: `Pose` never reaches the screen. What is wrong here?
    // TODO: extract `LampColor` as well.
    app.add_plugins((
        ExtractComponentPlugin::<Pose, ScreenApp>::default(),
        screen_plugin,
    ));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(theatre);
    app.world_mut().spawn(Pose::Dancing);
    app.update();
    let screen = app.sub_app_mut(ScreenApp).world_mut();
    let pose = screen.query::<&Pose>().single(screen);
    println!("on the screen: {pose:?}");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(theatre);
        app
    }

    /// The pose of `puppet`'s partner. Outer `None`: it has no partner at all.
    fn pose_on_screen(app: &mut App, puppet: Entity) -> Option<Option<Pose>> {
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let mut query = screen.query::<(&MainEntity, Option<&Pose>)>();
        query
            .iter(screen)
            .find(|(main, _)| main.id() == puppet)
            .map(|(_, pose)| pose.cloned())
    }

    fn lamp_on_screen(app: &App) -> Option<LampColor> {
        app.sub_app(ScreenApp).world().get_resource::<LampColor>().cloned()
    }

    #[test]
    fn poses_reach_the_screen() {
        let mut app = build();
        let fox = app.world_mut().spawn(Pose::Bowing).id();
        app.update();
        assert_eq!(
            pose_on_screen(&mut app, fox),
            Some(Some(Pose::Bowing)),
            "the fox should have a partner (outer `Some`) with its pose (inner `Some`)"
        );

        *app.world_mut().get_mut::<Pose>(fox).unwrap() = Pose::Dancing;
        app.update();
        assert_eq!(pose_on_screen(&mut app, fox), Some(Some(Pose::Dancing)), "the fox dances now");
    }

    #[test]
    fn a_removed_pose_leaves_the_screen_too() {
        let mut app = build();
        let fox = app.world_mut().spawn(Pose::Bowing).id();
        app.update();
        assert_eq!(pose_on_screen(&mut app, fox), Some(Some(Pose::Bowing)), "the fox bows");

        app.world_mut().entity_mut(fox).remove::<Pose>();
        app.update();
        assert_eq!(
            pose_on_screen(&mut app, fox),
            Some(None),
            "the partner should remain, without its pose"
        );
    }

    #[test]
    fn the_lamp_color_reaches_the_screen() {
        let mut app = build();
        app.update();
        assert_eq!(
            lamp_on_screen(&app),
            Some(LampColor("amber")),
            "the screen world should have its own copy of `LampColor`"
        );
        let copied_at = |app: &App| {
            let screen = app.sub_app(ScreenApp).world();
            screen.get_resource_ref::<LampColor>().unwrap().last_changed()
        };
        let first_copy = copied_at(&app);
        app.update();
        assert_eq!(copied_at(&app), first_copy, "same color as before, so nothing to copy");

        app.insert_resource(LampColor("blue"));
        app.update();
        assert_eq!(lamp_on_screen(&app), Some(LampColor("blue")), "the lamp was changed to blue");
    }
}
