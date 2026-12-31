//! input5 -- "The Grand Recital"
//!
//! Tonight is the recital, and the pianist wants her own keys, a mouse button for
//! the pedal, and no rewiring of the strings every time she changes her mind.
//!
//! The trick is a layer in between. One system translates raw input into your own
//! message saying what the player *means*; the game reads only that message:
//!
//! ```text
//! keyboard --\
//!             >-- read_controls --> Action --> perform --> Sounds, Pedal
//! mouse -----/         ^                 ^
//!                   Bindings        replays, bots and tests can write it too
//! ```
//!
//! Your mission:
//!
//! 1. `read_controls`: for every `(binding, control)` in `Bindings`, write
//!    `Action::Press(control)` when the bound button goes down and
//!    `Action::Release(control)` when it comes up.
//! 2. `perform`: obey every `Action`. A note pushes `"strike C"` on press and
//!    `"damp C"` on release (with its own name); the pedal sets `Pedal` to `true`
//!    on press and `false` on release.
//! 3. Connect it all up. A key must sound in the same frame it goes down.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/keyboard_input.rs

use bevy::input::InputPlugin;
use bevy::prelude::*;

/// A physical button that can be bound to something.
#[derive(Debug, Clone, Copy)]
enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
}

/// A part of the piano that can be worked.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Control {
    Note(char),
    Pedal,
}

/// What the player means, whichever device said it.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
enum Action {
    Press(Control),
    Release(Control),
}

#[derive(Resource)]
struct Bindings(Vec<(Binding, Control)>);

impl Default for Bindings {
    fn default() -> Self {
        Bindings(vec![
            (Binding::Key(KeyCode::KeyA), Control::Note('C')),
            (Binding::Key(KeyCode::KeyS), Control::Note('D')),
            (Binding::Mouse(MouseButton::Left), Control::Pedal),
        ])
    }
}

#[derive(Resource, Default)]
struct Sounds(Vec<String>);

/// Is the sustain pedal down?
#[derive(Resource, Default)]
struct Pedal(bool);

fn read_controls(
    bindings: Res<Bindings>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut actions: MessageWriter<Action>,
) {
    for &(binding, control) in &bindings.0 {
        let (down, up) = match binding {
            Binding::Key(key) => (keys.just_pressed(key), keys.just_released(key)),
            Binding::Mouse(button) => (mouse.just_pressed(button), mouse.just_released(button)),
        };
        if down {
            actions.write(Action::Press(control));
        }
        if up {
            actions.write(Action::Release(control));
        }
    }
}

fn perform(
    mut actions: MessageReader<Action>,
    mut sounds: ResMut<Sounds>,
    mut pedal: ResMut<Pedal>,
) {
    for action in actions.read() {
        match *action {
            Action::Press(Control::Note(note)) => sounds.0.push(format!("strike {note}")),
            Action::Release(Control::Note(note)) => sounds.0.push(format!("damp {note}")),
            Action::Press(Control::Pedal) => pedal.0 = true,
            Action::Release(Control::Pedal) => pedal.0 = false,
        }
    }
}

fn recital(app: &mut App) {
    app.add_plugins(InputPlugin)
        .add_message::<Action>()
        .init_resource::<Bindings>()
        .init_resource::<Sounds>()
        .init_resource::<Pedal>()
        .add_systems(Update, (read_controls, perform).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(recital);
    app.world_mut().write_message(Action::Press(Control::Note('C')));
    app.update();
    println!("The recital begins: {:?}", app.world().resource::<Sounds>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel};
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
    use bevy::input::mouse::MouseButtonInput;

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

    fn click(app: &mut App, state: ButtonState) {
        let button = MouseButton::Left;
        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(MouseButtonInput { button, state, window });
    }

    /// Every `Action` that was written.
    #[derive(Resource, Default)]
    struct Score(Vec<Action>);

    fn take_notes(mut actions: MessageReader<Action>, mut score: ResMut<Score>) {
        score.0.extend(actions.read().copied());
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(recital)
            .init_resource::<Score>()
            .add_systems(Last, take_notes);
        app.update();
        app
    }

    fn sounds(app: &App) -> &[String] {
        &app.world().resource::<Sounds>().0
    }

    fn pedal(app: &App) -> bool {
        app.world().resource::<Pedal>().0
    }

    #[test]
    fn keys_play_in_the_same_frame() {
        let mut app = app();
        press(&mut app, KeyCode::KeyA);
        app.update();
        assert_eq!(sounds(&app), ["strike C"], "the note should sound as the key goes down");
        app.update();
        app.update();
        release(&mut app, KeyCode::KeyA);
        app.update();
        assert_eq!(sounds(&app), ["strike C", "damp C"], "one strike, one damp");
        let c = Control::Note('C');
        assert_eq!(
            app.world().resource::<Score>().0,
            [Action::Press(c), Action::Release(c)],
            "the keyboard should be translated into these `Action`s, once each"
        );
    }

    #[test]
    fn the_mouse_works_the_pedal() {
        let mut app = app();
        click(&mut app, ButtonState::Pressed);
        app.update();
        app.update();
        assert!(pedal(&app), "the left button is held: the pedal is down");
        click(&mut app, ButtonState::Released);
        app.update();
        assert!(!pedal(&app), "the button came up: so does the pedal");
    }

    #[test]
    fn the_pianist_may_rebind() {
        let mut app = app();
        app.world_mut().resource_mut::<Bindings>().0 = vec![
            (Binding::Key(KeyCode::KeyZ), Control::Note('G')),
            (Binding::Key(KeyCode::Space), Control::Pedal),
        ];
        press(&mut app, KeyCode::KeyA);
        click(&mut app, ButtonState::Pressed);
        app.update();
        assert!(sounds(&app).is_empty(), "A is not bound any more");
        assert!(!pedal(&app), "neither is the mouse button");
        press(&mut app, KeyCode::KeyZ);
        press(&mut app, KeyCode::Space);
        app.update();
        assert_eq!(sounds(&app), ["strike G"], "Z now plays G");
        assert!(pedal(&app), "Space now works the pedal");
    }

    #[test]
    fn the_strings_obey_actions_not_devices() {
        let mut app = app();
        app.world_mut().write_message(Action::Press(Control::Note('F')));
        app.world_mut().write_message(Action::Press(Control::Pedal));
        app.update();
        app.world_mut().write_message(Action::Release(Control::Note('F')));
        app.update();
        app.update();
        assert_eq!(sounds(&app), ["strike F", "damp F"], "a replay with no keyboard at all");
        assert!(pedal(&app));
    }

    #[test]
    fn the_order_is_not_left_to_luck() {
        fn check(label: impl ScheduleLabel + Clone) {
            let mut app = App::new();
            app.add_plugins(recital);
            let mut schedules = app.world_mut().resource_mut::<Schedules>();
            let Some(mut schedule) = schedules.remove(label) else {
                return;
            };
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
            if let Err(error) = schedule.initialize(app.world_mut()) {
                panic!(
                    "some of your systems have no guaranteed order\n{}",
                    error.to_string(schedule.graph(), app.world())
                );
            }
        }
        check(PreUpdate);
        check(Update);
    }
}
