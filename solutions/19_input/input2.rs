//! input2 -- "The Paper Roll"
//!
//! Now for the clever part: a paper roll with holes punched in it, turning one row
//! per frame, so that the piano plays with nobody on the bench.
//!
//! Where do key presses come from? A window backend *writes a message*,
//! `KeyboardInput`, for every key that goes down or up. In `PreUpdate`,
//! `InputPlugin`'s systems (the set `InputSystems`) first forget last frame's
//! `just_pressed`, then read those messages into `ButtonInput<KeyCode>`.
//!
//! So anything can play the keys by writing the same message, and everything
//! downstream is fooled: this piano, a replay, a bot, a test with no keyboard.
//! (Calling `press()` on the resource is not the same: do it before `InputSystems`
//! and `just_pressed` is wiped before `Update` ever sees it.)
//!
//! ```ignore
//! KeyboardInput { key_code, logical_key, state: ButtonState::Pressed,
//!                 text: None, repeat: false, window: Entity::PLACEHOLDER }
//! ```
//!
//! Your mission: make the roll press the keys, in time: what a row says must be
//! heard in the very frame that row is turned.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input_events.rs

use std::collections::VecDeque;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::{ButtonState, InputPlugin, InputSystems};
use bevy::prelude::*;

/// The paper roll. Each row lists the keys that move in one frame.
#[derive(Resource, Default)]
struct Roll(VecDeque<Vec<(KeyCode, ButtonState)>>);

/// What the listener in the parlour has heard, oldest first.
#[derive(Resource, Default)]
struct Heard(Vec<String>);

/// The symbol printed on a key (the "logical" key, which depends on the layout).
fn keycap(key_code: KeyCode) -> Key {
    let symbol = match key_code {
        KeyCode::KeyA => "a",
        KeyCode::KeyS => "s",
        _ => "?",
    };
    Key::Character(symbol.into())
}

/// The strings. They cannot tell a finger from a paper roll.
fn listen(keys: Res<ButtonInput<KeyCode>>, mut heard: ResMut<Heard>) {
    for (key, note) in [(KeyCode::KeyA, "C"), (KeyCode::KeyS, "D")] {
        if keys.just_pressed(key) {
            heard.0.push(format!("strike {note}"));
        }
        if keys.just_released(key) {
            heard.0.push(format!("damp {note}"));
        }
    }
}

fn turn_roll(mut roll: ResMut<Roll>, mut keyboard: MessageWriter<KeyboardInput>) {
    let Some(row) = roll.0.pop_front() else {
        return;
    };
    for (key_code, state) in row {
        keyboard.write(KeyboardInput {
            key_code,
            logical_key: keycap(key_code),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }
}

fn player_piano(app: &mut App) {
    app.add_plugins(InputPlugin)
        .init_resource::<Roll>()
        .init_resource::<Heard>()
        .add_systems(PreUpdate, turn_roll.before(InputSystems))
        .add_systems(Update, listen);
}

fn main() {
    use ButtonState::{Pressed, Released};
    let mut app = App::new();
    app.add_plugins(player_piano);
    app.world_mut().resource_mut::<Roll>().0 = VecDeque::from([
        vec![(KeyCode::KeyA, Pressed)],
        vec![(KeyCode::KeyA, Released), (KeyCode::KeyS, Pressed)],
        vec![(KeyCode::KeyS, Released)],
    ]);
    for _ in 0..3 {
        app.update();
    }
    println!("From the parlour: {:?}", app.world().resource::<Heard>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
    use ButtonState::{Pressed, Released};

    /// Every key message that was really sent.
    #[derive(Resource, Default)]
    struct Wire(Vec<(KeyCode, ButtonState)>);

    fn tap_the_wire(mut messages: MessageReader<KeyboardInput>, mut wire: ResMut<Wire>) {
        wire.0.extend(messages.read().map(|m| (m.key_code, m.state)));
    }

    fn app(rows: &[&[(KeyCode, ButtonState)]]) -> App {
        let mut app = App::new();
        app.add_plugins(player_piano)
            .init_resource::<Wire>()
            .add_systems(Last, tap_the_wire);
        app.world_mut().resource_mut::<Roll>().0 = rows.iter().map(|row| row.to_vec()).collect();
        app
    }

    fn heard(app: &App) -> &[String] {
        &app.world().resource::<Heard>().0
    }

    #[test]
    fn a_row_is_heard_in_the_frame_it_turns() {
        let mut app = app(&[&[(KeyCode::KeyA, Pressed)], &[(KeyCode::KeyA, Released)]]);
        app.update();
        assert_eq!(heard(&app), ["strike C"], "after frame 1 the first row should have sounded");
        app.update();
        assert_eq!(heard(&app), ["strike C", "damp C"], "frame 2 lets go of the key");
    }

    #[test]
    fn the_same_note_twice_and_a_chord() {
        let a = KeyCode::KeyA;
        let s = KeyCode::KeyS;
        let mut app = app(&[
            &[(a, Pressed)],
            &[(a, Released)],
            &[(a, Pressed), (s, Pressed)],
            &[],
            &[(a, Released), (s, Released)],
        ]);
        for _ in 0..7 {
            app.update();
        }
        assert_eq!(
            heard(&app),
            ["strike C", "damp C", "strike C", "strike D", "damp C", "damp D"],
        );
    }

    #[test]
    fn the_roll_plays_through_the_keyboard_messages() {
        let mut app = app(&[&[(KeyCode::KeyS, Pressed)], &[(KeyCode::KeyS, Released)]]);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Wire>().0,
            [(KeyCode::KeyS, Pressed), (KeyCode::KeyS, Released)],
            "each hole should be sent once, as a `KeyboardInput` message"
        );
    }

    #[test]
    fn the_timing_is_not_left_to_luck() {
        let mut app = app(&[]);
        let mut schedule = app.world_mut().resource_mut::<Schedules>().remove(PreUpdate).unwrap();
        schedule.set_build_settings(ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            ..default()
        });
        assert!(
            schedule.initialize(app.world_mut()).is_ok(),
            "nothing guarantees whether your roll turns before or after the input systems read"
        );
    }
}
