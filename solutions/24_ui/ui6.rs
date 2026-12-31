//! ui6 -- "The Widget Proposes, You Dispose"
//!
//! Two luxuries for the cabin: a slider that dims the lamp, and a checkbox that
//! holds the doors open. Both are acting up. The slider springs back as soon as
//! you let go of it. And the doors, once held open, can never be closed again.
//!
//! A `Slider` and a `Checkbox` do *not* change their own value. When the user
//! touches one, it triggers an event on itself, which is only a proposal:
//!
//! ```ignore
//! ValueChange<T> { source: Entity, value: T, is_final: bool }
//! ```
//!
//! `T` is `f32` for a slider and `bool` for a checkbox. `is_final` is `false` while
//! a slider is still being dragged. It is up to you to accept the proposal, by
//! changing the component from which the widget reads its current value:
//!
//! * `SliderValue(f32)` is immutable, so you replace it with `insert`.
//! * `Checked` is a marker: insert it for `true`, remove it for `false`.
//!
//! A checkbox that never becomes `Checked` will propose `true` forever.
//!
//! If you agree with everything, there are ready-made observers for the job:
//! `slider_self_update` and `checkbox_self_update`. But here, there are rules:
//!
//! 1. The slider follows the finger, but never goes below `MIN_LIGHT`.
//! 2. The motor of the dimmer is slow. It only gets the *final* value of a drag.
//! 3. The checkbox shows whether the doors are held, and can be switched both ways.
//!
//! (Drawing the thumb and the tick is up to you as well. We left them out here.)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ui/widgets/standard_widgets.rs

use bevy::prelude::*;
use bevy::ui::Checked;
use bevy::ui_widgets::{Checkbox, Slider, SliderRange, SliderStep, SliderValue, ValueChange};

const MIN_LIGHT: f32 = 20.0;

/// All values that were sent to the motor of the dimmer.
#[derive(Resource, Default)]
struct DimmerMotor(Vec<f32>);

#[derive(Resource, Default)]
struct DoorsHeld(bool);

fn build_panel(mut commands: Commands) {
    let panel = commands
        .spawn(Node { flex_direction: FlexDirection::Column, ..default() })
        .id();
    commands
        .spawn((
            Slider::default(),
            SliderRange::new(0.0, 100.0),
            SliderValue(50.0),
            SliderStep(10.0), // for the arrow keys
            Node { width: px(200), height: px(40), ..default() },
            ChildOf(panel),
        ))
        .observe(dim_lamp);
    commands
        .spawn((Checkbox, Node { width: px(40), height: px(40), ..default() }, ChildOf(panel)))
        .observe(hold_doors);
}

fn dim_lamp(
    change: On<ValueChange<f32>>,
    mut commands: Commands,
    mut motor: ResMut<DimmerMotor>,
) {
    let light = change.value.max(MIN_LIGHT);
    commands.entity(change.source).insert(SliderValue(light));
    if change.is_final {
        motor.0.push(light);
    }
}

fn hold_doors(
    change: On<ValueChange<bool>>,
    mut commands: Commands,
    mut doors: ResMut<DoorsHeld>,
) {
    doors.0 = change.value;
    let mut checkbox = commands.entity(change.source);
    if change.value {
        checkbox.insert(Checked);
    } else {
        checkbox.remove::<Checked>();
    }
}

fn panel_plugin(app: &mut App) {
    app.init_resource::<DimmerMotor>()
        .init_resource::<DoorsHeld>()
        .add_systems(Startup, build_panel);
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_plugins(panel_plugin);
    app.update();
    for click in 1..=3 {
        support::ui::click(&mut app, Vec2::new(20., 60.));
        println!("Click {click}: doors held = {}", app.world().resource::<DoorsHeld>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::{FocusCause, InputFocus};
    use support::ui::{self, click, move_to, press, rect, release, tap};

    /// The app, and the entity with the widget `W`.
    fn panel<W: Component>() -> (App, Entity) {
        let mut app = ui::app(400, 600);
        app.add_plugins(panel_plugin);
        app.update();
        let world = app.world_mut();
        let widget = world.query_filtered::<Entity, With<W>>().single(world).unwrap();
        (app, widget)
    }

    fn shown(app: &App, slider: Entity) -> f32 {
        app.world().get::<SliderValue>(slider).unwrap().0
    }

    fn motor(app: &App) -> &[f32] {
        &app.world().resource::<DimmerMotor>().0
    }

    // The slider is 200 pixels wide and goes up to 100, so 2 pixels are 1 unit.

    #[test]
    fn the_slider_follows_the_finger() {
        let (mut app, slider) = panel::<Slider>();
        let start = rect(&app, slider).center();
        press(&mut app, start);
        for (pixels, value) in [(20., 60.), (60., 80.), (-20., 40.)] {
            move_to(&mut app, start + Vec2::X * pixels);
            assert_eq!(shown(&app, slider), value, "the slider was dragged from 50 to {value}");
        }
        release(&mut app, start + Vec2::X * -20.);
        assert_eq!(shown(&app, slider), 40., "the slider was released at 40");
    }

    #[test]
    fn the_motor_only_gets_the_final_value() {
        let (mut app, slider) = panel::<Slider>();
        let start = rect(&app, slider).center();
        press(&mut app, start);
        for pixels in [10., 20., 40.] {
            move_to(&mut app, start + Vec2::X * pixels);
        }
        assert!(motor(&app).is_empty(), "the slider is still being dragged");
        release(&mut app, start + Vec2::X * 40.);
        assert_eq!(motor(&app), [70.], "the slider was dragged from 50 to 70 and released");
    }

    #[test]
    fn it_never_gets_too_dark() {
        let (mut app, slider) = panel::<Slider>();
        let start = rect(&app, slider).center();
        press(&mut app, start);
        move_to(&mut app, start - Vec2::X * 90.);
        assert_eq!(shown(&app, slider), MIN_LIGHT, "the slider was dragged far to the left");
        release(&mut app, start - Vec2::X * 90.);
        assert_eq!(motor(&app), [MIN_LIGHT], "the motor should respect the minimum, too");
    }

    #[test]
    fn the_slider_works_with_the_arrow_keys() {
        let (mut app, slider) = panel::<Slider>();
        app.world_mut().resource_mut::<InputFocus>().set(slider, FocusCause::Navigated);
        tap(&mut app, KeyCode::ArrowRight);
        tap(&mut app, KeyCode::ArrowRight);
        assert_eq!(shown(&app, slider), 70., "two steps of 10 to the right, starting at 50");
        assert_eq!(motor(&app), [60., 70.], "every key press is final");
    }

    #[test]
    fn the_doors_can_be_held_and_released() {
        let (mut app, checkbox) = panel::<Checkbox>();
        let position = rect(&app, checkbox).center();
        for (clicks, held) in [(1, true), (2, false), (3, true)] {
            click(&mut app, position);
            let doors = app.world().resource::<DoorsHeld>().0;
            assert_eq!(doors, held, "are the doors held after {clicks} click(s)?");
            let checked = app.world().get::<Checked>(checkbox).is_some();
            assert_eq!(checked, held, "is the box checked after {clicks} click(s)?");
        }
        app.world_mut().trigger(ValueChange { source: checkbox, value: true, is_final: true });
        let doors = app.world().resource::<DoorsHeld>().0;
        assert!(doors, "`true` was proposed again: accept the proposed value, do not just toggle");
    }
}
