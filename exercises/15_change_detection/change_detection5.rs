//! change_detection5 -- "The Slow Alarm"
//!
//! A thief lifted the Star Diamond off its cushion. The alarm did go off, one
//! frame later, which is exactly how long a good thief needs.
//!
//! "Changed" always means "changed since *this system* last ran". Each system
//! keeps its own bookmark. A change is never lost just because the detector ran
//! first: the detector finds it on its *next* run.
//!
//! ```ignore
//! frame 3:  detector (sees nothing yet)  ->  writer (changes it)
//! frame 4:  detector (sees it now)       ->  writer
//! ```
//!
//! When the reaction has to happen in the same frame, order the writer before
//! the detector.
//!
//! Your mission: make the alarm ring in the very frame of the theft.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs

use bevy::prelude::*;

/// Where the diamond is: 0 is its cushion.
#[derive(Component)]
struct Position(i32);

/// Set to `true` when the thief is about to strike.
#[derive(Resource, Default)]
struct ThiefIsHere(bool);

/// How many times the alarm has rung.
#[derive(Resource, Default)]
struct Alarm(u32);

fn sound_alarm(diamonds: Query<Ref<Position>, Changed<Position>>, mut alarm: ResMut<Alarm>) {
    for position in &diamonds {
        // Putting the diamond on display is not a theft.
        if !position.is_added() {
            alarm.0 += 1;
        }
    }
}

fn thief(mut here: ResMut<ThiefIsHere>, mut diamonds: Query<&mut Position>) {
    if here.0 {
        for mut position in &mut diamonds {
            position.0 += 10;
        }
        here.0 = false;
    }
}

fn night_at_the_museum(app: &mut App) {
    app.init_resource::<ThiefIsHere>()
        .init_resource::<Alarm>()
        // TODO: the alarm is a frame late.
        .add_systems(Update, (sound_alarm, thief).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(night_at_the_museum);
    app.world_mut().spawn(Position(0));
    app.update();
    app.world_mut().resource_mut::<ThiefIsHere>().0 = true;
    app.update();
    println!("alarm rang {} time(s)", app.world().resource::<Alarm>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    fn alarm(app: &App) -> u32 {
        app.world().resource::<Alarm>().0
    }

    #[test]
    fn the_alarm_rings_in_the_frame_of_the_theft() {
        let mut app = App::new();
        app.add_plugins(night_at_the_museum)
            // Leaving the order to luck is an error.
            .edit_schedule(Update, |schedule| {
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            });
        let diamond = app.world_mut().spawn(Position(0)).id();

        app.update();
        app.update();
        assert_eq!(alarm(&app), 0, "a quiet night must stay quiet");

        app.world_mut().resource_mut::<ThiefIsHere>().0 = true;
        app.update();
        assert_eq!(
            app.world().get::<Position>(diamond).unwrap().0,
            10,
            "the thief should have struck"
        );
        assert_eq!(alarm(&app), 1, "the alarm must ring in the same frame as the theft");

        app.update();
        app.update();
        assert_eq!(alarm(&app), 1, "one theft, one ring");
    }
}
