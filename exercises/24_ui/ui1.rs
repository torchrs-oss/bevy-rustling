//! ui1 -- "It Fits on My Elevator"
//!
//! Welcome to Upwards & Sons, makers of fine elevators! Your first job is the
//! touch screen in the cabin. The last engineer measured everything on the
//! 800 x 600 screen on his desk, and there it looks perfect. The first customer
//! ordered a bigger screen.
//!
//! A UI element is an entity with a `Node` component. It says what you *want*:
//! width, height and so on, each of them a `Val`. The usual ways to make one:
//!
//! * `px(80)`: 80 pixels, whatever happens around it.
//! * `percent(50)`: half of the same dimension of the *parent* node. For a node
//!   without a parent, that is the screen.
//! * `vw(50)` and `vh(50)`: half the width or height of the *screen*, no matter
//!   how deeply the node is nested. (v is for viewport.)
//! * `auto()`: as large as it needs to be. This is the default.
//!
//! Once per frame, in `PostUpdate`, the layout system turns all these wishes into
//! real sizes and writes them to the `ComputedNode` component of each node.
//!
//! Your mission: replace measurements by proportions where the drawing asks for it.
//! (`support::ui` is part of the course. It pretends to be a screen of the given size,
//! and later in this chapter also a finger and a keyboard. No need to read it.)
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ui/enum.Val.html

use bevy::prelude::*;

fn build_panel(mut commands: Commands) {
    // TODO: follow the drawing on every screen, not just on one of 800 x 600:
    // - Panel:   a quarter of the screen's width, 80% of its height
    // - Display: as wide as the panel, always 80 pixels high
    // - Alarm:   as wide as the panel, a tenth of the *screen's* height
    commands.spawn((
        Name::new("Panel"),
        Node {
            width: px(200),
            height: px(480),
            flex_direction: FlexDirection::Column, // children go below each other
            ..default()
        },
        children![
            (
                Name::new("Display"),
                Node { width: px(200), height: px(80), ..default() },
            ),
            (
                Name::new("Alarm"),
                Node { width: px(200), height: px(60), ..default() },
            ),
        ],
    ));
}

fn main() {
    for (width, height) in [(800, 600), (1920, 1080)] {
        let mut app = support::ui::app(width, height);
        app.add_systems(Startup, build_panel);
        app.update();

        println!("On a screen of {width} x {height}:");
        let mut nodes = app.world_mut().query::<(&Name, &ComputedNode)>();
        for (name, node) in nodes.iter(app.world()) {
            println!("  {name}: {} x {}", node.size().x, node.size().y);
        }
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use support::ui::{self, find_named, rect};

    fn check(screen: (u32, u32), panel: Vec2, display: Vec2, alarm: Vec2) {
        let mut app = ui::app(screen.0, screen.1);
        app.add_systems(Startup, build_panel);
        app.update();
        for (name, expected) in [("Panel", panel), ("Display", display), ("Alarm", alarm)] {
            let node = find_named(&mut app, name);
            let size = rect(&app, node).size();
            assert_eq!(size, expected, "the size of the {name} on a {screen:?} screen");
        }
    }

    #[test]
    fn it_fits_the_screen_on_the_desk() {
        check((800, 600), Vec2::new(200., 480.), Vec2::new(200., 80.), Vec2::new(200., 60.));
    }

    #[test]
    fn it_fits_a_large_screen() {
        check((1920, 1080), Vec2::new(480., 864.), Vec2::new(480., 80.), Vec2::new(480., 108.));
    }

    #[test]
    fn it_still_fits_when_the_customer_orders_another_panel() {
        let mut app = ui::app(1000, 1000);
        app.add_systems(Startup, build_panel);
        app.update();
        let panel = find_named(&mut app, "Panel");
        let mut node = app.world_mut().get_mut::<Node>(panel).unwrap();
        (node.width, node.height) = (percent(50), percent(40));
        app.update();
        for (name, expected, rule) in [
            ("Display", Vec2::new(500., 80.), "as wide as the panel, always 80 pixels high"),
            ("Alarm", Vec2::new(500., 100.), "as wide as the panel, a tenth of the SCREEN's height"),
        ] {
            let node = find_named(&mut app, name);
            let size = rect(&app, node).size();
            assert_eq!(size, expected, "the panel is now 500 x 400. {name}: {rule}");
        }
    }
}
