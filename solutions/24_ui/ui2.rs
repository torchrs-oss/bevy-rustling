//! ui2 -- "A Box of Buttons"
//!
//! All parts of the panel have arrived, and they have the right sizes. But somebody
//! just tipped them out: everything sits in one row, squeezed together at the top
//! left. Nobody can find floor 1 in there.
//!
//! You rarely give a node a position. Instead, the *parent* arranges its children,
//! following the rules of CSS flexbox:
//!
//! * `flex_direction` is the *main axis*, along which the children are lined up:
//!   `FlexDirection::Row` (the default), `Column`, `RowReverse`, `ColumnReverse`.
//! * `justify_content` places them along the main axis: `JustifyContent::Center`,
//!   `SpaceBetween` (first and last touch the ends), ...
//! * `align_items` places them on the other axis: `AlignItems::Center`, ... By
//!   default, children without a size of their own are stretched to fill it.
//! * `row_gap` and `column_gap` leave space between children, `padding` leaves
//!   space around all of them: `padding: px(20).all()`.
//!
//! A child has a say as well. `flex_grow: 1.0` means "give me the space that is
//! left over on the main axis".
//!
//! ```text
//! +----------------+   Panel: fills the screen, 20 px of padding, and
//! | [  Display   ] |          10 px between the three parts below each other
//! |                |
//! |      [4]       |   Floors: takes all the space that is left over. The
//! |      [3]       |          buttons are in the centre (both ways), 10 px
//! |      [2]       |          apart, and floor 1 is at the bottom.
//! |      [1]       |
//! |                |
//! | [<>]      [><] |   Doors: one button at each end of the row
//! +----------------+
//! ```
//!
//! Your mission: complete the three container nodes. The parts are fine as they
//! are. Leave them in their order, too: floor 1 is the first child.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ui/layout/flex_layout.rs

use bevy::prelude::*;

/// A part of a fixed size.
fn part(name: &'static str, width: f32, height: f32) -> impl Bundle {
    (Name::new(name), Node { width: px(width), height: px(height), ..default() })
}

fn build_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("Panel"),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            padding: px(20).all(),
            row_gap: px(10),
            ..default()
        },
        children![
            (Name::new("Display"), Node { height: px(80), ..default() }),
            (
                Name::new("Floors"),
                Node {
                    flex_grow: 1.0,
                    flex_direction: FlexDirection::ColumnReverse,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: px(10),
                    ..default()
                },
                children![
                    part("1", 60., 60.),
                    part("2", 60., 60.),
                    part("3", 60., 60.),
                    part("4", 60., 60.),
                ],
            ),
            (
                Name::new("Doors"),
                Node { justify_content: JustifyContent::SpaceBetween, ..default() },
                children![part("Open", 100., 50.), part("Close", 100., 50.)],
            ),
        ],
    ));
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_systems(Startup, build_panel);
    app.update();

    let mut nodes = app.world_mut().query_filtered::<(Entity, &Name), With<Node>>();
    for (node, name) in nodes.iter(app.world()) {
        let rect = support::ui::rect(&app, node);
        println!("{name:8} from {} to {}", rect.min, rect.max);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use support::ui::{self, find_named, rect};

    fn panel(width: u32, height: u32) -> App {
        let mut app = ui::app(width, height);
        app.add_systems(Startup, build_panel);
        app.update();
        app
    }

    #[track_caller]
    fn assert_rect(app: &mut App, name: &str, left: f32, top: f32, right: f32, bottom: f32) {
        let node = find_named(app, name);
        let actual = rect(app, node);
        let expected = Rect::new(left, top, right, bottom);
        assert_eq!(actual, expected, "`{name}` is in the wrong place (min: left, top)");
    }

    #[test]
    fn step_1_the_panel_stacks_its_three_parts() {
        let mut app = panel(400, 600);
        assert_rect(&mut app, "Display", 20., 20., 380., 100.);
        assert_rect(&mut app, "Floors", 20., 110., 380., 520.);
        assert_rect(&mut app, "Doors", 20., 530., 380., 580.);
    }

    #[test]
    fn step_2_the_floors_are_stacked_in_the_centre() {
        let mut app = panel(400, 600);
        let (floors, one) = (find_named(&mut app, "Floors"), find_named(&mut app, "1"));
        let first = app.world().get::<Children>(floors).unwrap()[0];
        assert_eq!(first, one, "floor 1 should stay the first child: turn the direction around");
        assert_rect(&mut app, "4", 170., 180., 230., 240.);
        assert_rect(&mut app, "3", 170., 250., 230., 310.);
        assert_rect(&mut app, "2", 170., 320., 230., 380.);
        assert_rect(&mut app, "1", 170., 390., 230., 450.);
    }

    #[test]
    fn step_3_the_door_buttons_are_at_the_ends() {
        let mut app = panel(400, 600);
        assert_rect(&mut app, "Open", 20., 530., 120., 580.);
        assert_rect(&mut app, "Close", 280., 530., 380., 580.);
    }

    #[test]
    fn step_4_the_panel_adapts_to_another_screen() {
        let mut app = panel(500, 800);
        assert_rect(&mut app, "Display", 20., 20., 480., 100.);
        assert_rect(&mut app, "Floors", 20., 110., 480., 720.);
        assert_rect(&mut app, "4", 220., 280., 280., 340.);
        assert_rect(&mut app, "1", 220., 490., 280., 550.);
        assert_rect(&mut app, "Close", 380., 730., 480., 780.);
    }
}
