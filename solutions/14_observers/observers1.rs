//! observers1 -- "The Pressure Plate"
//!
//! A long, dark corridor. Every flagstone looks the same, except the one that
//! goes *click*. Darts should fly the instant somebody steps on it, but the
//! dungeon's builder never connected the plate to the dart launcher.
//!
//! An `Event` is something that *happens*. You define it as a struct and
//! `trigger` it. An observer is a system that runs in answer. Its first
//! parameter is `On<E>`, which gives you the event's fields:
//!
//! ```ignore
//! #[derive(Event)]
//! struct BellRung { loudness: u32 }
//!
//! fn wake_guard(bell: On<BellRung>) { println!("{}!", bell.loudness); }
//!
//! commands.trigger(BellRung { loudness: 3 });
//! ```
//!
//! An observer is not part of a schedule like `Update`: you hand it to the app
//! with `app.add_observer(..)`, and it runs once for every matching trigger. If
//! nobody observes an event, triggering it silently does nothing.
//!
//! Your mission: connect the plate to the launcher.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs

use bevy::prelude::*;

/// How heavy an adventurer is.
#[derive(Component)]
struct Weight(u32);

/// Happens when somebody steps on the pressure plate.
#[derive(Event)]
struct PlatePressed {
    weight: u32,
}

#[derive(Resource, Default)]
struct DartsFired(u32);

/// Everybody walks over the plate, one after another.
fn walk_over_plate(adventurers: Query<&Weight>, mut commands: Commands) {
    for weight in &adventurers {
        commands.trigger(PlatePressed { weight: weight.0 });
    }
}

/// The launcher: one dart per 10 units of weight.
fn fire_darts(plate: On<PlatePressed>, mut darts: ResMut<DartsFired>) {
    let volley = plate.weight / 10;
    println!("Click! {volley} darts whistle through the corridor.");
    darts.0 += volley;
}

/// The whole trap, as a plugin.
fn dart_trap(app: &mut App) {
    app.init_resource::<DartsFired>()
        // An observer belongs to the app, not to a schedule.
        .add_observer(fire_darts)
        .add_systems(Update, walk_over_plate);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(dart_trap);
    app.world_mut().spawn(Weight(80));
    app.update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_on_the_plate_fires_darts() {
        let mut app = App::new();
        app.add_plugins(dart_trap);
        app.world_mut().spawn(Weight(80));
        app.update();
        assert_eq!(
            app.world().resource::<DartsFired>().0,
            8,
            "an adventurer weighing 80 pressed the plate: 8 darts should have been fired"
        );
    }

    #[test]
    fn every_step_fires_its_own_volley() {
        let mut app = App::new();
        app.add_plugins(dart_trap);
        app.world_mut().spawn(Weight(80));
        app.world_mut().spawn(Weight(30));
        app.update();
        assert_eq!(
            app.world().resource::<DartsFired>().0,
            11,
            "the observer should run once per trigger, with that trigger's weight"
        );
    }

    #[test]
    fn any_press_of_the_plate_fires_the_launcher() {
        let mut app = App::new();
        app.add_plugins(dart_trap);
        app.update();
        assert_eq!(app.world().resource::<DartsFired>().0, 0, "nobody pressed the plate");

        // Somebody else presses the plate: no adventurer, no system, just the event.
        app.world_mut().trigger(PlatePressed { weight: 50 });
        assert_eq!(
            app.world().resource::<DartsFired>().0,
            5,
            "triggering `PlatePressed` should be enough: `fire_darts` must observe it"
        );
    }
}
