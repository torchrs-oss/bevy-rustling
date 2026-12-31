//! ui5 -- "A Proper Button"
//!
//! Complaints from the test building: the elevator leaves as soon as a finger
//! *touches* a button, even if it slides away again. The locked third floor (the
//! boss's rooftop pool) is open to everyone. And the buttons ignore the keyboard.
//!
//! You could fix all that with a pile of observers. Or you use a *widget* from
//! `bevy::ui_widgets`: components that bring the behaviour, and leave the looks to
//! you. With `Button` on an entity, Bevy will
//!
//! * trigger `Activate { entity }` on it for a complete click, but not if the
//!   pointer has left the button before it was released,
//! * do the same for Enter and Space, if the button has the keyboard focus,
//! * keep the marker `bevy::ui::Pressed` on it while it is held down,
//! * and do nothing at all while it has the marker `bevy::ui::InteractionDisabled`.
//!
//! Your code only listens to `Activate`, and does not care how it came about.
//!
//! Watch out: this `Button` is not in the prelude. If you forget to import it, the
//! compiler "cannot find value `Button`", and only mentions a type alias of that name,
//! which is a deprecated leftover. The one you want is `bevy::ui_widgets::Button`.
//!
//! Your mission: make these real buttons, and lock floor 3.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ui/widgets/button.rs

use bevy::prelude::*;
// TODO: import what you need from `bevy::ui` and `bevy::ui_widgets`.

#[derive(Component, PartialEq)]
struct FloorButton(u32);

/// The floors that were called, in order.
#[derive(Resource, Default)]
struct Calls(Vec<u32>);

const LOCKED_FLOOR: u32 = 3;

/// A steel plate that fills the screen, with everything in the centre.
fn plate() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        flex_direction: FlexDirection::ColumnReverse,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: px(10),
        ..default()
    }
}

fn build_panel(mut commands: Commands) {
    let panel = commands.spawn(plate()).id();
    for floor in 1..=4 {
        // TODO: make each of them a button widget, and disable the one for `LOCKED_FLOOR`.
        commands
            .spawn((
                FloorButton(floor),
                Node { width: px(100), height: px(60), ..default() },
                children![Text::new(format!("Floor {floor}"))],
                ChildOf(panel),
            ))
            .observe(call_floor);
    }
}

// TODO: call the floor when the button is activated, not when it is touched.
fn call_floor(
    press: On<PointerPress>,
    buttons: Query<&FloorButton>,
    mut calls: ResMut<Calls>,
) {
    if let Ok(button) = buttons.get(press.entity) {
        calls.0.push(button.0);
    }
}

fn panel_plugin(app: &mut App) {
    app.init_resource::<Calls>().add_systems(Startup, build_panel);
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_plugins(panel_plugin);
    app.update();
    for (floor, y) in [(1, 405.), (2, 335.), (3, 265.), (4, 195.)] {
        support::ui::click(&mut app, Vec2::new(200., y));
        println!("Clicked {floor}, calls: {:?}", app.world().resource::<Calls>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::{FocusCause, InputFocus};
    use support::ui::{self, click, find, move_to, press, rect, release, tap};

    fn panel() -> App {
        let mut app = ui::app(400, 600);
        app.add_plugins(panel_plugin);
        app.update();
        app
    }

    /// The middle of the button for this floor.
    fn button_at(app: &mut App, floor: u32) -> Vec2 {
        let button = find(app, FloorButton(floor));
        rect(app, button).center()
    }

    fn calls(app: &App) -> &[u32] {
        &app.world().resource::<Calls>().0
    }

    #[test]
    fn a_complete_click_calls_the_floor() {
        let mut app = panel();
        let button = button_at(&mut app, 2);
        press(&mut app, button);
        assert!(calls(&app).is_empty(), "the button was only touched, not released yet");
        release(&mut app, button);
        assert_eq!(calls(&app), [2], "the button was clicked once");
    }

    #[test]
    fn sliding_off_the_button_cancels_the_call() {
        let mut app = panel();
        let (button, other) = (button_at(&mut app, 2), button_at(&mut app, 4));
        press(&mut app, button);
        move_to(&mut app, other);
        release(&mut app, other);
        assert!(calls(&app).is_empty(), "the finger slid off before it was released");
        click(&mut app, other);
        assert_eq!(calls(&app), [4], "a normal click still works afterwards");
    }

    #[test]
    fn the_focused_button_answers_to_the_keyboard() {
        let mut app = panel();
        let button = find(&mut app, FloorButton(1));
        app.world_mut().resource_mut::<InputFocus>().set(button, FocusCause::Navigated);
        tap(&mut app, KeyCode::Enter);
        tap(&mut app, KeyCode::Space);
        assert_eq!(calls(&app), [1, 1], "Enter and Space should each activate the button once");

        // Neither a pointer nor a key: a screen reader, for example.
        app.world_mut().trigger(bevy::ui_widgets::Activate { entity: button });
        assert_eq!(calls(&app), [1, 1, 1], "listen to `Activate`, however it came about");
    }

    #[test]
    fn the_locked_floor_stays_locked() {
        let mut app = panel();
        let position = button_at(&mut app, LOCKED_FLOOR);
        click(&mut app, position);
        assert!(calls(&app).is_empty(), "nobody may go to the locked floor");

        // The boss turns the key.
        let button = find(&mut app, FloorButton(LOCKED_FLOOR));
        app.world_mut().entity_mut(button).remove::<bevy::ui::InteractionDisabled>();
        click(&mut app, position);
        assert_eq!(
            calls(&app),
            [LOCKED_FLOOR],
            "without `InteractionDisabled` it should be a button like any other"
        );
    }
}
