//! ui7 -- "Grand Opening"
//!
//! Tomorrow the first elevator goes into service, and the inspector will test the
//! whole panel *without touching the screen*. Everything from this chapter comes
//! together here, and one last piece: the keyboard focus.
//!
//! The resource `InputFocus` knows which entity has the focus. Keys go there first,
//! and a focused `Button` is activated by Enter. The rest is up to you:
//!
//! * `TabNavigationPlugin` lets Tab move the focus. It is not a default plugin.
//! * Tab only stops at entities with a `TabIndex(i32)`, somewhere below an entity
//!   with a `TabGroup`. It visits the groups by their order, `TabGroup::new(order)`,
//!   and the entities in a group by their index. For equal indices, the order of
//!   the children counts. After the last one, it starts over. Tab does not care
//!   about `InteractionDisabled`: it would stop at a disabled button, too.
//! * An entity spawned with `AutoFocus` grabs the focus right away.
//! * `FocusGained` and `FocusLost` are entity events (with the usual `entity` field)
//!   for the entity in question. They bubble up to its parents.
//!
//! The specification:
//!
//! 1. From top to bottom: the display, a row with the door buttons (Open on the left,
//!    Close on the right), and the floors 4, 3, 2, 1 below each other.
//! 2. An activated floor button adds its floor to `Elevator::stops`, unless it is
//!    already there. The door buttons set `Elevator::doors_open`.
//! 3. The display is one text, `Next: ` and the stops: `Next: 4, 2`. Without any
//!    stops, it is `Next: -`. The part after `Next: ` is a span with `StopList`.
//! 4. Floor 1 has the focus at the start. Tab then goes to 2, 4, Open, Close, and
//!    back to 1. Floor 3 is locked: it cannot be activated, and Tab skips it.
//! 5. The border of the focused button is `AMBER`, that of all others is `STEEL`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ui/widgets/tab_navigation.rs

use bevy::input_focus::{AutoFocus, FocusGained, FocusLost, tab_navigation::*};
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::{Activate, Button};

const AMBER: Color = Color::srgb(1.0, 0.75, 0.0);
const STEEL: Color = Color::srgb(0.4, 0.4, 0.45);

#[derive(Resource, Default)]
struct Elevator {
    stops: Vec<u32>,
    doors_open: bool,
}

#[derive(Component, PartialEq)]
struct FloorButton(u32);

#[derive(Component, PartialEq)]
enum DoorButton {
    Open,
    Close,
}

/// The root of the text on the display.
#[derive(Component)]
struct Display;

/// The span with the list of stops.
#[derive(Component)]
struct StopList;

/// A button in steel, without any function yet.
fn button(label: impl Into<String>) -> impl Bundle {
    (
        Button,
        Node { width: px(100), height: px(60), border: px(4).all(), ..default() },
        BorderColor::all(STEEL),
        children![Text::new(label)],
    )
}

fn build_panel(mut commands: Commands) {
    let panel = commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(10),
            ..default()
        })
        .id();

    commands.spawn((
        Display,
        Text::new("Next: "),
        children![(StopList, TextSpan::new("-"))],
        ChildOf(panel),
    ));
    commands.spawn((
        Node { column_gap: px(10), ..default() },
        TabGroup::new(1),
        ChildOf(panel),
        children![
            (button("Open"), DoorButton::Open, TabIndex(0)),
            (button("Close"), DoorButton::Close, TabIndex(0)),
        ],
    ));
    let floors = commands
        .spawn((
            Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() },
            TabGroup::new(0),
            ChildOf(panel),
        ))
        .id();
    for floor in [4, 3, 2, 1] {
        let mut entity =
            commands.spawn((button(floor.to_string()), FloorButton(floor), ChildOf(floors)));
        if floor == 3 {
            entity.insert(InteractionDisabled);
        } else {
            entity.insert(TabIndex(floor as i32));
        }
        if floor == 1 {
            entity.insert(AutoFocus);
        }
    }
}

fn on_activate(
    activate: On<Activate>,
    floors: Query<&FloorButton>,
    doors: Query<&DoorButton>,
    mut elevator: ResMut<Elevator>,
) {
    if let Ok(&FloorButton(floor)) = floors.get(activate.entity)
        && !elevator.stops.contains(&floor)
    {
        elevator.stops.push(floor);
    }
    if let Ok(door) = doors.get(activate.entity) {
        elevator.doors_open = *door == DoorButton::Open;
    }
}

fn update_display(elevator: Res<Elevator>, mut list: Single<&mut TextSpan, With<StopList>>) {
    list.0 = if elevator.stops.is_empty() {
        "-".to_string()
    } else {
        let stops: Vec<_> = elevator.stops.iter().map(u32::to_string).collect();
        stops.join(", ")
    };
}

fn light_up(focus: On<FocusGained>, mut borders: Query<&mut BorderColor, With<Button>>) {
    if let Ok(mut border) = borders.get_mut(focus.entity) {
        *border = BorderColor::all(AMBER);
    }
}

fn go_dark(focus: On<FocusLost>, mut borders: Query<&mut BorderColor, With<Button>>) {
    if let Ok(mut border) = borders.get_mut(focus.entity) {
        *border = BorderColor::all(STEEL);
    }
}

fn panel_plugin(app: &mut App) {
    app.init_resource::<Elevator>().add_systems(Startup, build_panel);
    app.add_plugins(TabNavigationPlugin)
        .add_observer(on_activate)
        .add_observer(light_up)
        .add_observer(go_dark)
        .add_systems(Update, update_display);
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_plugins(panel_plugin);
    app.update();
    for key in [KeyCode::Tab, KeyCode::Tab, KeyCode::Enter, KeyCode::Tab, KeyCode::Enter] {
        support::ui::tap(&mut app, key);
    }
    let elevator = app.world().resource::<Elevator>();
    println!("Stops: {:?}, doors open: {}", elevator.stops, elevator.doors_open);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input_focus::InputFocus;
    use support::ui::{self, click, find, rect, tap};

    fn panel() -> App {
        let mut app = ui::app(400, 600);
        app.add_plugins(panel_plugin);
        app.update();
        app
    }

    fn floor(app: &mut App, floor: u32) -> Entity {
        find(app, FloorButton(floor))
    }

    fn elevator(app: &App) -> &Elevator {
        app.world().resource::<Elevator>()
    }

    const LABELS: [&str; 5] = ["floor 1", "floor 2", "floor 4", "Open", "Close"];

    /// The entities that Tab should visit, in order.
    fn tab_stops(app: &mut App) -> [Entity; 5] {
        let [one, two, four] = [1, 2, 4].map(|number| floor(app, number));
        [one, two, four, find(app, DoorButton::Open), find(app, DoorButton::Close)]
    }

    #[test]
    fn rule_1_everything_is_in_its_place() {
        let mut app = panel();
        let world = app.world_mut();
        let display = world.query_filtered::<Entity, With<Display>>().single(world).unwrap();
        let [open, close] = [DoorButton::Open, DoorButton::Close].map(|door| find(&mut app, door));
        let floors = [4, 3, 2, 1].map(|number| floor(&mut app, number));

        let column = [display, open, floors[0], floors[1], floors[2], floors[3]];
        for pair in column.windows(2) {
            let (upper, lower) = (rect(&app, pair[0]), rect(&app, pair[1]));
            assert!(
                upper.max.y <= lower.min.y,
                "from top to bottom: display, doors, 4, 3, 2, 1 (got {upper:?} above {lower:?})"
            );
        }
        let (open, close) = (rect(&app, open), rect(&app, close));
        assert_eq!(open.min.y, close.min.y, "the door buttons should be in one row");
        assert!(open.max.x <= close.min.x, "Open should be on the left of Close");
    }

    #[test]
    fn rule_2_the_buttons_work() {
        let mut app = panel();
        let locked = floor(&mut app, 3);
        app.world_mut().entity_mut(locked).observe(|_: On<bevy::ui_widgets::Activate>| {
            panic!("floor 3 is locked: its button should not even send an `Activate`");
        });
        for (number, stops) in [(4, &[4][..]), (2, &[4, 2]), (4, &[4, 2]), (3, &[4, 2])] {
            let button = floor(&mut app, number);
            let position = rect(&app, button).center();
            click(&mut app, position);
            assert_eq!(elevator(&app).stops, stops, "the stops after a click on floor {number}");
        }
        for (door, open) in [(DoorButton::Open, true), (DoorButton::Close, false)] {
            let button = find(&mut app, door);
            let position = rect(&app, button).center();
            click(&mut app, position);
            assert_eq!(elevator(&app).doors_open, open, "are the doors open?");
        }
    }

    #[test]
    fn rule_3_the_display_lists_the_stops() {
        let mut app = panel();
        for (stops, expected) in [(vec![], "-"), (vec![4], "4"), (vec![4, 1, 2], "4, 1, 2")] {
            app.world_mut().resource_mut::<Elevator>().stops = stops;
            app.update();
            let world = app.world_mut();
            let mut spans = world.query_filtered::<(&TextSpan, &ChildOf), With<StopList>>();
            let (span, child_of) = spans.single(world).ok().expect("there should be one `StopList`, below the `Display`");
            assert_eq!(span.0, expected, "the list of stops on the display");
            let root = world.entity(child_of.parent());
            assert!(root.contains::<Display>(), "the span should be a child of the `Display`");
            assert_eq!(root.get::<Text>().unwrap().0, "Next: ", "the text before the span");
        }
    }

    #[test]
    fn rule_4_tab_visits_the_buttons_in_order() {
        let mut app = panel();
        let stops = tab_stops(&mut app);
        let locked = floor(&mut app, 3);
        for (presses, expected) in LABELS.iter().chain(&LABELS).enumerate() {
            let focus = app.world().resource::<InputFocus>().get();
            let actual = match stops.iter().position(|stop| Some(*stop) == focus) {
                Some(index) => LABELS[index],
                None if focus == Some(locked) => "floor 3, which is locked",
                None => "none of the buttons",
            };
            assert_eq!(
                actual,
                *expected,
                "who has the focus after pressing Tab {presses} times?"
            );
            tap(&mut app, KeyCode::Tab);
        }

        // Back at floor 1. Floor 2 is closed for repairs now.
        app.world_mut().entity_mut(stops[1]).remove::<TabIndex>();
        tap(&mut app, KeyCode::Tab);
        let focus = app.world().resource::<InputFocus>().get();
        assert_eq!(focus, Some(stops[2]), "floor 2 lost its `TabIndex`, so Tab should go to 4");
    }

    #[test]
    fn rule_5_only_the_focused_button_lights_up() {
        let mut app = panel();
        let stops = tab_stops(&mut app);
        for (focused, label) in stops.into_iter().zip(LABELS) {
            let world = app.world_mut();
            let mut buttons = world.query_filtered::<(Entity, &BorderColor), With<Button>>();
            assert_eq!(buttons.iter(world).count(), 6, "the panel should have six buttons");
            for (button, border) in buttons.iter(world) {
                if button == focused {
                    let amber = *border == BorderColor::all(AMBER);
                    assert!(amber, "after rule 4, it is the turn of {label}, but its border is not `AMBER`");
                } else {
                    let steel = *border == BorderColor::all(STEEL);
                    assert!(steel, "only {label} should light up, but another button does, too");
                }
            }
            tap(&mut app, KeyCode::Tab);
        }
    }

    #[test]
    fn the_inspector_is_happy() {
        let mut app = panel();
        // Floor 1, floor 4, open the doors, then around again to floor 2.
        for (tabs, stops, doors_open) in
            [(0, &[1][..], false), (2, &[1, 4], false), (1, &[1, 4], true), (3, &[1, 4, 2], true)]
        {
            for _ in 0..tabs {
                tap(&mut app, KeyCode::Tab);
            }
            tap(&mut app, KeyCode::Enter);
            assert_eq!(elevator(&app).stops, stops, "the stops, using only the keyboard");
            assert_eq!(elevator(&app).doors_open, doors_open, "are the doors open?");
        }
    }
}
