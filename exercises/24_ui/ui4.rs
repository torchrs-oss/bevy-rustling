//! ui4 -- "Please Do Not Lean on the Panel"
//!
//! The panel counts how often people poke the bare steel instead of a button. It
//! is a great success: 100% of all clicks miss. Even those on a button.
//!
//! *Picking* finds out what is under the pointer (a mouse, or a finger). When a
//! node is clicked, Bevy triggers a `PointerClick` on it. That is an entity event,
//! so you can `observe` it on a single entity. Two rules decide who gets it:
//!
//! * The pointer hits the *topmost* node. It blocks everything below it, even if
//!   it is transparent. `Pickable::IGNORE` makes a node invisible to the pointer.
//!   On top are the children of a node, and among siblings, the one that came last.
//! * Pointer events *bubble*: from the node that was hit to its parent, and so on.
//!   `click.entity` is the current stop, and `click.original_event_target()` is
//!   the node that was hit. `click.propagate(false)` ends the journey.
//!
//! So a click on the letters of a label also reaches the button around them, with
//! `click.entity` being the button. That is usually what you want. That it also
//! reaches the panel around the button is sometimes not.
//!
//! Your mission:
//! 1. Clicks should go through the protective glass, which covers everything.
//! 2. A click anywhere on a button, label included, calls that floor.
//! 3. A click on a button is not a miss. A click next to it still is.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/picking/simple_picking.rs

use bevy::prelude::*;

#[derive(Component, PartialEq)]
struct FloorButton(u32);

/// The floors that were called, in order.
#[derive(Resource, Default)]
struct Calls(Vec<u32>);

/// The number of clicks on the bare steel.
#[derive(Resource, Default)]
struct Misses(u32);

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
    let panel = commands.spawn(plate()).observe(count_miss).id();
    for floor in 1..=4 {
        commands
            .spawn((
                FloorButton(floor),
                Node { width: px(100), height: px(60), ..default() },
                children![Text::new(format!("Floor {floor}"))],
                ChildOf(panel),
            ))
            .observe(call_floor);
    }

    // TODO: the pointer should not notice the glass.
    commands.spawn((
        Name::new("Protective glass"),
        Node {
            position_type: PositionType::Absolute, // on top of its siblings, not beside them
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::srgba(0.8, 0.9, 1.0, 0.1)),
        ChildOf(panel),
    ));
}

/// Observes every floor button.
fn call_floor(click: On<PointerClick>, buttons: Query<&FloorButton>, mut calls: ResMut<Calls>) {
    // TODO: not every click that arrives here has hit the button itself. And where
    // does the click go afterwards?
    let Ok(button) = buttons.get(click.original_event_target()) else {
        return;
    };
    calls.0.push(button.0);
}

/// Observes the panel.
fn count_miss(_click: On<PointerClick>, mut misses: ResMut<Misses>) {
    misses.0 += 1;
}

fn panel_plugin(app: &mut App) {
    app.init_resource::<Calls>()
        .init_resource::<Misses>()
        .add_systems(Startup, build_panel);
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_plugins(panel_plugin);
    app.update();
    support::ui::click(&mut app, Vec2::new(200., 300.)); // between floors 2 and 3
    support::ui::click(&mut app, Vec2::new(200., 340.)); // on floor 2
    println!("Calls: {:?}", app.world().resource::<Calls>().0);
    println!("Misses: {}", app.world().resource::<Misses>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use support::ui::{self, click, find, rect};

    fn panel() -> App {
        let mut app = ui::app(400, 600);
        app.add_plugins(panel_plugin);
        app.update();
        app
    }

    #[track_caller]
    fn assert_counts(app: &App, calls: &[u32], misses: u32, clicked: &str) {
        let world = app.world();
        assert_eq!(world.resource::<Calls>().0, calls, "calls after a click on {clicked}");
        assert_eq!(world.resource::<Misses>().0, misses, "misses after a click on {clicked}");
    }

    #[test]
    fn the_glass_is_still_there() {
        let mut app = panel();
        let glass = find(&mut app, Name::new("Protective glass"));
        let size = rect(&app, glass).size();
        assert_eq!(size, Vec2::new(400., 600.), "the glass should cover the whole panel");
        let visible = app.world().get::<InheritedVisibility>(glass).unwrap().get();
        assert!(visible, "the glass should be seen, just not be noticed by the pointer");

        let buttons = [1, 2, 3, 4].map(|floor| find(&mut app, FloorButton(floor)));
        let layer = |node| app.world().get::<bevy::ui::ComputedStackIndex>(node).unwrap().0;
        assert!(
            buttons.iter().all(|button| layer(*button) < layer(glass)),
            "the glass should protect the buttons, so it has to stay on top of them"
        );
    }

    #[test]
    fn a_click_on_a_button_calls_the_floor() {
        let mut app = panel();
        let mut called = Vec::new();
        for floor in [2, 4, 1] {
            let button = find(&mut app, FloorButton(floor));
            let corner = rect(&app, button).max - 3.0; // far away from the label
            click(&mut app, corner);
            called.push(floor);
            assert_counts(&app, &called, 0, "the corner of a button");
        }
    }

    #[test]
    fn a_click_on_the_label_calls_the_floor() {
        let mut app = panel();
        let button = find(&mut app, FloorButton(3));
        let label = app.world().get::<Children>(button).unwrap()[0];
        let letters = rect(&app, label);
        click(&mut app, letters.min + Vec2::new(5., 12.));
        assert_counts(&app, &[3], 0, "the letters of a label");
    }

    #[test]
    fn a_click_on_the_steel_is_a_miss() {
        let mut app = panel();
        click(&mut app, Vec2::new(20., 20.));
        assert_counts(&app, &[], 1, "the bare steel");
        click(&mut app, Vec2::new(380., 300.));
        assert_counts(&app, &[], 2, "the bare steel again");
    }
}
