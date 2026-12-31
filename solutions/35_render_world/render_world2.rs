//! render_world2 -- "Let There Be Light"
//!
//! The screen flickers nicely, but it stays blank: the two worlds cannot see each
//! other. Something has to carry the puppets' outlines across. In the theatre that
//! is the lamp. In Bevy it is EXTRACTION.
//!
//! A sub-app may have one extract function. It is the only moment when both worlds
//! are in the same room:
//!
//! ```ignore
//! sub_app.set_extract(|main_world, sub_world| { /* copy things across */ });
//! ```
//!
//! `app.update()` then does this: 1. run the main world's schedules, 2. call the
//! extract function, 3. run the sub-app's schedule. Afterwards the worlds are strangers
//! again, so a renderer can draw frame 1 while the game already simulates frame 2.
//!
//! Beware: the sub world is an ordinary world. It KEEPS everything you put into it.
//! An extract function that only ever spawns leaves yesterday's shadows hanging next
//! to today's. The simplest cure is to wipe the shadows first and redraw them all.
//! (Wipe only the shadows. The screen has furniture of its own, and resources are
//! stored on entities too, so `World::clear_entities` would sweep those out as well.)
//!
//! Your mission: write `cast_light` and install it. Each frame the screen shows one
//! `Shadow` per `Puppet`, as tall as the puppet times the lamp's `zoom`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/app/struct.SubApp.html#method.set_extract

use bevy::app::{AppLabel, SubApp};
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

#[derive(AppLabel, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct ScreenApp;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Cast;

// ---- on the stage (main world) ----

#[derive(Component)]
struct Puppet {
    height: u32,
}

#[derive(Resource)]
struct Lamp {
    zoom: u32,
}

// ---- on the screen (sub world) ----

#[derive(Component)]
struct Shadow {
    height: u32,
}

/// The wooden frame around the screen. There is one, and it stays.
#[derive(Component)]
struct WoodenFrame;

/// What the audience sees: the height of the tallest shadow.
#[derive(Resource, Default)]
struct Tallest(u32);

fn measure(shadows: Query<&Shadow>, mut tallest: ResMut<Tallest>) {
    tallest.0 = shadows.iter().map(|shadow| shadow.height).max().unwrap_or(0);
}

fn cast_light(stage: &mut World, screen: &mut World) {
    screen.despawn_all::<With<Shadow>>();

    let zoom = stage.resource::<Lamp>().zoom;
    for puppet in stage.query::<&Puppet>().iter(stage) {
        screen.spawn(Shadow { height: puppet.height * zoom });
    }
}

fn theatre(app: &mut App) {
    app.insert_resource(Lamp { zoom: 2 });

    let mut screen = SubApp::new();
    screen.update_schedule = Some(Cast.intern());
    screen.init_resource::<Tallest>().add_systems(Cast, measure);
    screen.world_mut().spawn(WoodenFrame);
    screen.set_extract(cast_light);
    app.insert_sub_app(ScreenApp, screen);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(theatre);
    app.world_mut().spawn(Puppet { height: 3 });
    app.update();
    let screen = app.sub_app(ScreenApp).world();
    println!("tallest shadow: {}", screen.resource::<Tallest>().0);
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

    /// The heights of all shadows, smallest first.
    fn shadows(app: &mut App) -> Vec<u32> {
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let mut query = screen.query::<&Shadow>();
        let mut heights: Vec<u32> = query.iter(screen).map(|s| s.height).collect();
        heights.sort();
        heights
    }

    #[test]
    fn every_puppet_casts_a_shadow() {
        let mut app = build();
        app.world_mut().spawn(Puppet { height: 3 });
        app.world_mut().spawn(Puppet { height: 5 });
        app.update();
        assert_eq!(shadows(&mut app), [6, 10], "puppets of 3 and 5, lamp zoom 2");

        let tallest = app.sub_app(ScreenApp).world().resource::<Tallest>().0;
        assert_eq!(tallest, 10, "`measure` should see the shadows of this very frame");
    }

    #[test]
    fn no_ghosts_from_earlier_frames() {
        let mut app = build();
        let dragon = app.world_mut().spawn(Puppet { height: 9 }).id();
        app.world_mut().spawn(Puppet { height: 1 });
        app.update();
        app.update();
        assert_eq!(shadows(&mut app), [2, 18], "two frames, but still only two puppets");

        app.world_mut().resource_mut::<Lamp>().zoom = 3;
        app.update();
        assert_eq!(shadows(&mut app), [3, 27], "the lamp's zoom is now 3");

        app.world_mut().despawn(dragon);
        app.update();
        assert_eq!(shadows(&mut app), [3], "the dragon left the stage, so must its shadow");
    }

    #[test]
    fn nothing_else_is_disturbed() {
        let mut app = build();
        #[derive(Component)]
        struct Carving;
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let frame = screen.query_filtered::<Entity, With<WoodenFrame>>().single(screen).unwrap();
        screen.entity_mut(frame).insert(Carving);
        app.world_mut().spawn(Puppet { height: 4 });
        app.update();
        app.update();

        let stage = app.world_mut();
        let puppets = stage.query::<&Puppet>().iter(stage).count();
        assert_eq!(puppets, 1, "extraction copies: the puppet stays on the stage");

        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let frames = screen.query::<(&WoodenFrame, &Carving)>().iter(screen).count();
        assert_eq!(frames, 1, "the wooden frame should survive, and not be replaced by a new one");
        assert!(screen.contains_resource::<Tallest>(), "the screen lost a resource");
    }
}
