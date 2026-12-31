//! render_world1 -- "The Other Side of the Screen"
//!
//! A shadow-puppet theatre is really two places. On the STAGE the puppeteers move
//! their puppets about. On the SCREEN there are only shadows. The audience never
//! sees the stage, and the screen knows nothing about strings and glue.
//!
//! Bevy's renderer is built the same way. An `App` can own extra `SubApp`s, and
//! each one has its own `World`: its own entities, resources and schedules. The
//! world you have used so far is called the MAIN world.
//!
//! ```ignore
//! let mut sub = SubApp::new();
//! sub.init_resource::<Dust>().add_systems(Sweep, sweep_floor);
//! app.insert_sub_app(Backstage, sub);     // `Backstage` is an `AppLabel`
//! ```
//!
//! A fresh sub-app is very passive. It belongs to no app until somebody inserts it
//! under a label (an `AppLabel`). And it has no `Main` schedule to call all the
//! others: on each `app.update()` it runs exactly ONE schedule, the one named in
//! its `update_schedule` field. By default that is `None`, so nothing runs at all.
//!
//! Your mission: install the screen in the theatre, and make it flicker once per
//! frame.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/app/struct.SubApp.html

use bevy::app::{AppLabel, SubApp};
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

/// The name tag of the sub-app.
#[derive(AppLabel, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct ScreenApp;

/// The screen's own schedule. It plays the part `Update` plays on the stage.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Cast;

/// Lives in the screen world only.
#[derive(Resource, Default)]
struct Flickers(u32);

fn flicker(mut flickers: ResMut<Flickers>) {
    flickers.0 += 1;
}

fn build_screen() -> SubApp {
    let mut screen = SubApp::new();
    screen.init_resource::<Flickers>().add_systems(Cast, flicker);
    // TODO: tell the sub-app which schedule to run on every update.
    // (The field wants an interned label: `SomeLabel.intern()`.)
    screen
}

fn theatre(app: &mut App) {
    let screen = build_screen();
    // TODO: hand `screen` over to `app`, under the label `ScreenApp`.
}

fn main() {
    let mut app = App::new();
    app.add_plugins(theatre);
    app.update();
    let screen = app.sub_app(ScreenApp);
    println!("flickers: {}", screen.world().resource::<Flickers>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component)]
    struct Puppet;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(theatre);
        app
    }

    fn screen(app: &mut App) -> &mut World {
        app.get_sub_app_mut(ScreenApp)
            .expect("the theatre has no sub-app labelled `ScreenApp`")
            .world_mut()
    }

    #[test]
    fn the_screen_is_installed() {
        let mut app = build();
        let flickers = screen(&mut app).resource::<Flickers>().0;
        assert_eq!(flickers, 0, "nothing should run before the first frame");
    }

    #[test]
    fn the_screen_flickers_once_per_frame() {
        let mut app = build();
        assert_eq!(
            app.sub_app(ScreenApp).update_schedule,
            Some(Cast.intern()),
            "the sub-app should know that `Cast` is the schedule to run on every update"
        );
        for frame in 1..=3 {
            app.update();
            let flickers = screen(&mut app).resource::<Flickers>().0;
            assert_eq!(flickers, frame, "the `Cast` schedule should run once per frame");
        }
    }

    #[test]
    fn the_two_worlds_are_separate() {
        let mut app = build();
        app.world_mut().spawn(Puppet);
        app.update();

        assert!(
            !app.world().contains_resource::<Flickers>(),
            "`Flickers` belongs to the screen, not to the main world"
        );
        let screen = screen(&mut app);
        let puppets = screen.query::<&Puppet>().iter(screen).count();
        assert_eq!(puppets, 0, "a puppet on the stage does not exist in the screen world");
    }
}
