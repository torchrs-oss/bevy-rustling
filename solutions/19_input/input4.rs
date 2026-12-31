//! input4 -- "The Control Panel"
//!
//! A previous owner fitted the piano with a motor and a row of switches, then
//! lost the wiring diagram. As it stands, every gadget runs all the time.
//!
//! A system that only does something when a key says so does not need to read
//! the keyboard itself. Bevy ships ready-made run conditions for that, in
//! `bevy::input::common_conditions`:
//!
//! ```ignore
//! fire.run_if(input_just_pressed(KeyCode::KeyF))   // the frame it goes down
//! aim.run_if(input_pressed(MouseButton::Right))    // every frame it is held
//! throw.run_if(input_just_released(KeyCode::KeyG)) // the frame it comes up
//! map.run_if(input_toggle_active(false, KeyCode::KeyM)) // on, off, on, ...
//! ```
//!
//! (`false` is where the toggle starts.) The wiring, as it should be:
//!
//! * Space switches the motor on and off. While on, it turns the roll each frame.
//! * R rewinds the roll, once per press.
//! * The right arrow winds the roll forward for as long as it is held.
//! * The bell rings when Enter is let go.
//!
//! Your mission: wire up the four systems without touching their bodies.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/input/common_conditions/index.html

use bevy::input::InputPlugin;
use bevy::input::common_conditions::{
    input_just_pressed, input_just_released, input_pressed, input_toggle_active,
};
use bevy::prelude::*;

/// How far the paper roll has travelled.
#[derive(Resource, Default)]
struct RollPosition(u32);

/// How often the bell has rung.
#[derive(Resource, Default)]
struct Bell(u32);

fn rewind(mut roll: ResMut<RollPosition>) {
    roll.0 = 0;
}

fn motor(mut roll: ResMut<RollPosition>) {
    roll.0 += 1;
}

fn wind_forward(mut roll: ResMut<RollPosition>) {
    roll.0 += 10;
}

fn ring_bell(mut bell: ResMut<Bell>) {
    bell.0 += 1;
}

fn panel(app: &mut App) {
    app.add_plugins(InputPlugin)
        .init_resource::<RollPosition>()
        .init_resource::<Bell>()
        .add_systems(
            Update,
            (
                rewind.run_if(input_just_pressed(KeyCode::KeyR)),
                motor.run_if(input_toggle_active(false, KeyCode::Space)),
                wind_forward.run_if(input_pressed(KeyCode::ArrowRight)),
                ring_bell.run_if(input_just_released(KeyCode::Enter)),
            )
                .chain(),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(panel);
    for _ in 0..3 {
        app.update();
    }
    println!("With no switch touched, the roll is at {}", app.world().resource::<RollPosition>().0);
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
        app.add_plugins(panel);
        app.update();
        app
    }

    fn frames(app: &mut App, count: usize) {
        for _ in 0..count {
            app.update();
        }
    }

    fn roll(app: &App) -> u32 {
        app.world().resource::<RollPosition>().0
    }

    fn bell(app: &App) -> u32 {
        app.world().resource::<Bell>().0
    }

    #[test]
    fn the_gadgets_do_not_read_the_keyboard() {
        use bevy::ecs::system::RunSystemOnce;
        // No keyboard at all: each gadget, run directly, just does its job.
        let mut world = World::new();
        world.insert_resource(RollPosition(5));
        world.init_resource::<Bell>();
        let rule = "leave the system bodies alone: the run conditions do the listening";
        world.run_system_once(motor).expect(rule);
        assert_eq!(world.resource::<RollPosition>().0, 6, "motor: {rule}");
        world.run_system_once(wind_forward).expect(rule);
        assert_eq!(world.resource::<RollPosition>().0, 16, "wind_forward: {rule}");
        world.run_system_once(rewind).expect(rule);
        assert_eq!(world.resource::<RollPosition>().0, 0, "rewind: {rule}");
        world.run_system_once(ring_bell).expect(rule);
        assert_eq!(world.resource::<Bell>().0, 1, "ring_bell: {rule}");
    }

    #[test]
    fn nothing_happens_by_itself() {
        let mut app = app();
        frames(&mut app, 3);
        assert_eq!(roll(&app), 0, "no switch was touched: the roll should not move");
        assert_eq!(bell(&app), 0, "no switch was touched: the bell should be quiet");
    }

    #[test]
    fn space_switches_the_motor_on_and_off() {
        let mut app = app();
        press(&mut app, KeyCode::Space);
        app.update();
        release(&mut app, KeyCode::Space);
        frames(&mut app, 3);
        assert_eq!(roll(&app), 4, "one tap on Space: the motor stays on");
        press(&mut app, KeyCode::Space);
        frames(&mut app, 3);
        assert_eq!(roll(&app), 4, "a second tap (even a long one) switches the motor off");
    }

    #[test]
    fn r_rewinds_once_per_press() {
        let mut app = app();
        app.world_mut().resource_mut::<RollPosition>().0 = 50;
        press(&mut app, KeyCode::KeyR);
        app.update();
        assert_eq!(roll(&app), 0, "R rewinds");
        app.world_mut().resource_mut::<RollPosition>().0 = 7;
        app.update();
        assert_eq!(roll(&app), 7, "R is only being held: it must not rewind again");
    }

    #[test]
    fn the_arrow_winds_while_held() {
        let mut app = app();
        press(&mut app, KeyCode::ArrowRight);
        frames(&mut app, 3);
        assert_eq!(roll(&app), 30, "held for three frames");
        release(&mut app, KeyCode::ArrowRight);
        frames(&mut app, 2);
        assert_eq!(roll(&app), 30, "the arrow was let go");
    }

    #[test]
    fn the_bell_rings_on_letting_go() {
        let mut app = app();
        press(&mut app, KeyCode::Enter);
        frames(&mut app, 3);
        assert_eq!(bell(&app), 0, "Enter is still down: not yet");
        release(&mut app, KeyCode::Enter);
        frames(&mut app, 3);
        assert_eq!(bell(&app), 1, "one ring, when Enter comes up");
    }
}
