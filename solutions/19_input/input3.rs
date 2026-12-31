//! input3 -- "Lever and Wheel"
//!
//! The piano has a brass tempo lever and a volume wheel. You work both with the
//! mouse, and at the moment both are rusted solid.
//!
//! Mouse buttons are a `ButtonInput<MouseButton>`, with the same questions as
//! keys. Movement and scrolling are not buttons: they are amounts. Each frame,
//! `InputPlugin` adds up everything that arrived into two resources (both in
//! `bevy::input::mouse`), which drop back to zero when nothing happens:
//!
//! ```text
//! AccumulatedMouseMotion.delta : Vec2   how far the mouse travelled this frame
//! AccumulatedMouseScroll.delta : Vec2   how far the wheel turned (y is up/down)
//! ```
//!
//! The rules of the machine:
//!
//! * Drag: while the left button is held, every unit the mouse moves to the right
//!   adds 1 to the tempo (leftwards subtracts). Without the button, nothing moves.
//! * The tempo stays between 40 and 200. A right click sets it back to 100, once.
//! * Each line scrolled up adds 1 to the volume, which stays between 0 and 10.
//!
//! Your mission: write the two systems.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/input/mouse_input.rs

use bevy::input::InputPlugin;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::prelude::*;

/// Beats per minute.
#[derive(Resource)]
struct Tempo(f32);

#[derive(Resource)]
struct Volume(f32);

fn tempo_lever(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut tempo: ResMut<Tempo>,
) {
    if buttons.pressed(MouseButton::Left) {
        tempo.0 = (tempo.0 + motion.delta.x).clamp(40.0, 200.0);
    }
    if buttons.just_pressed(MouseButton::Right) {
        tempo.0 = 100.0;
    }
}

fn volume_wheel(scroll: Res<AccumulatedMouseScroll>, mut volume: ResMut<Volume>) {
    volume.0 = (volume.0 + scroll.delta.y).clamp(0.0, 10.0);
}

fn controls(app: &mut App) {
    app.add_plugins(InputPlugin)
        .insert_resource(Tempo(100.0))
        .insert_resource(Volume(5.0))
        .add_systems(Update, (tempo_lever, volume_wheel));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(controls);
    app.update();
    let world = app.world();
    println!("Tempo {}, volume {}", world.resource::<Tempo>().0, world.resource::<Volume>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::ButtonState;
    use bevy::input::mouse::{MouseButtonInput, MouseMotion, MouseScrollUnit, MouseWheel};
    use bevy::input::touch::TouchPhase;

    fn button(app: &mut App, button: MouseButton, state: ButtonState) {
        let window = Entity::PLACEHOLDER;
        app.world_mut().write_message(MouseButtonInput { button, state, window });
    }

    fn drag(app: &mut App, x: f32, y: f32) {
        app.world_mut().write_message(MouseMotion { delta: Vec2::new(x, y) });
    }

    fn scroll(app: &mut App, lines: f32) {
        app.world_mut().write_message(MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: lines,
            window: Entity::PLACEHOLDER,
            phase: TouchPhase::Moved,
        });
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(controls);
        app.update();
        app
    }

    fn tempo(app: &App) -> f32 {
        app.world().resource::<Tempo>().0
    }

    fn volume(app: &App) -> f32 {
        app.world().resource::<Volume>().0
    }

    #[test]
    fn moving_without_grabbing_does_nothing() {
        let mut app = app();
        drag(&mut app, 30.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 100.0, "the left button is up: the lever must not move");
    }

    #[test]
    fn dragging_moves_the_lever() {
        let mut app = app();
        button(&mut app, MouseButton::Left, ButtonState::Pressed);
        drag(&mut app, 10.0, 50.0);
        drag(&mut app, 5.0, -2.0);
        app.update();
        assert_eq!(tempo(&app), 115.0, "two movements to the right in one frame: 10 + 5");
        app.update();
        assert_eq!(tempo(&app), 115.0, "a mouse that rests must not keep pushing the lever");
        drag(&mut app, -25.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 90.0, "the button is still held, so dragging left slows down");
        button(&mut app, MouseButton::Left, ButtonState::Released);
        app.update();
        drag(&mut app, 40.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 90.0, "the lever was let go");
    }

    #[test]
    fn the_lever_has_end_stops() {
        let mut app = app();
        button(&mut app, MouseButton::Left, ButtonState::Pressed);
        drag(&mut app, 999.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 200.0, "200 is the fastest");
        drag(&mut app, -999.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 40.0, "40 is the slowest");
    }

    #[test]
    fn a_right_click_resets_once() {
        let mut app = app();
        app.world_mut().resource_mut::<Tempo>().0 = 170.0;
        button(&mut app, MouseButton::Right, ButtonState::Pressed);
        app.update();
        assert_eq!(tempo(&app), 100.0, "right click means back to 100");
        button(&mut app, MouseButton::Left, ButtonState::Pressed);
        drag(&mut app, 20.0, 0.0);
        app.update();
        assert_eq!(tempo(&app), 120.0, "a right button still held should not keep resetting");
    }

    #[test]
    fn the_wheel_sets_the_volume() {
        let mut app = app();
        scroll(&mut app, 2.0);
        scroll(&mut app, 1.0);
        app.update();
        app.update();
        assert_eq!(volume(&app), 8.0, "three lines up from 5, counted once");
        scroll(&mut app, 30.0);
        app.update();
        assert_eq!(volume(&app), 10.0, "10 is the loudest");
        scroll(&mut app, -30.0);
        app.update();
        assert_eq!(volume(&app), 0.0, "0 is silence");
    }
}
