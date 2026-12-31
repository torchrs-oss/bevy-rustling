//! input1 -- "One Key, One Note"
//!
//! You have bought a player piano at auction. Before it can play by itself it has
//! to work for a human, and right now one finger on C sounds like a woodpecker.
//!
//! `InputPlugin` keeps a resource, `ButtonInput<KeyCode>`, up to date before
//! `Update` runs. You can ask it three different questions about a key:
//!
//! ```text
//! frame:            1     2     3     4     5
//! finger:           up    DOWN  down  down  UP
//! pressed           no    yes   yes   yes   no     is it down right now?
//! just_pressed      no    yes   no    no    no     did it go down this frame?
//! just_released     no    no    no    no    yes    did it come up this frame?
//! ```
//!
//! Your mission: a hammer strikes once when its key goes down, the damper falls
//! once when the key comes up, and the pedal lamp glows for as long as Space is held.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input.rs

use bevy::input::InputPlugin;
use bevy::prelude::*;

/// Which key on the computer keyboard plays which note.
const KEYS: [(KeyCode, &str); 3] = [(KeyCode::KeyA, "C"), (KeyCode::KeyS, "D"), (KeyCode::KeyD, "E")];

/// Everything the strings have done, oldest first.
#[derive(Resource, Default)]
struct Sounds(Vec<String>);

/// The little lamp above the sustain pedal.
#[derive(Resource, Default)]
struct PedalLamp(bool);

fn hammers(keys: Res<ButtonInput<KeyCode>>, mut sounds: ResMut<Sounds>) {
    for (key, note) in KEYS {
        // TODO: one strike per keypress, however long the finger stays.
        if keys.pressed(key) {
            sounds.0.push(format!("strike {note}"));
        }
    }
}

fn dampers(keys: Res<ButtonInput<KeyCode>>, mut sounds: ResMut<Sounds>) {
    for (key, note) in KEYS {
        // TODO: the damper should fall only at the moment the key comes up.
        if !keys.pressed(key) {
            sounds.0.push(format!("damp {note}"));
        }
    }
}

fn pedal(keys: Res<ButtonInput<KeyCode>>, mut lamp: ResMut<PedalLamp>) {
    // TODO: the lamp flickers. It should glow the whole time Space is held.
    lamp.0 = keys.just_pressed(KeyCode::Space);
}

fn piano(app: &mut App) {
    app.add_plugins(InputPlugin)
        .init_resource::<Sounds>()
        .init_resource::<PedalLamp>()
        .add_systems(Update, (hammers, dampers, pedal).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(piano);
    // There is no window here, so nobody is typing. The tests play the keys.
    app.update();
    println!("The piano is ready. Sounds so far: {:?}", app.world().resource::<Sounds>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};

    /// What a real keyboard does: it sends a message. `InputPlugin` does the rest.
    fn key(app: &mut App, key_code: KeyCode, state: ButtonState) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    }

    fn press(app: &mut App, key_code: KeyCode) {
        key(app, key_code, ButtonState::Pressed);
    }

    fn release(app: &mut App, key_code: KeyCode) {
        key(app, key_code, ButtonState::Released);
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(piano);
        app.update();
        app
    }

    fn sounds(app: &App) -> &[String] {
        &app.world().resource::<Sounds>().0
    }

    #[test]
    fn an_untouched_piano_is_silent() {
        let mut app = app();
        app.update();
        app.update();
        assert!(sounds(&app).is_empty(), "nobody touched a key, yet we heard {:?}", sounds(&app));
    }

    #[test]
    fn a_held_key_strikes_only_once() {
        let mut app = app();
        press(&mut app, KeyCode::KeyA);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(sounds(&app), ["strike C"], "holding C for five frames is still one note");
    }

    #[test]
    fn letting_go_damps_the_string_once() {
        let mut app = app();
        press(&mut app, KeyCode::KeyS);
        app.update();
        app.update();
        release(&mut app, KeyCode::KeyS);
        app.update();
        app.update();
        app.update();
        assert_eq!(
            sounds(&app),
            ["strike D", "damp D"],
            "the damper falls once, in the frame the key comes up"
        );

        // A tap so quick that the key goes down and up within one frame.
        press(&mut app, KeyCode::KeyD);
        release(&mut app, KeyCode::KeyD);
        app.update();
        assert_eq!(
            sounds(&app)[2..],
            ["strike E", "damp E"],
            "a quick tap still went down and came up: ask `ButtonInput` about those moments"
        );
    }

    #[test]
    fn the_lamp_glows_as_long_as_the_pedal_is_down() {
        let mut app = app();
        let lamp = |app: &App| app.world().resource::<PedalLamp>().0;
        press(&mut app, KeyCode::Space);
        for frame in 1..=4 {
            app.update();
            assert!(lamp(&app), "Space is held, but the lamp is dark in frame {frame}");
        }
        release(&mut app, KeyCode::Space);
        app.update();
        assert!(!lamp(&app), "the pedal is up, so the lamp should be off");
    }
}
