//! ui3 -- "Which Floor Is This?"
//!
//! The display should say "Floor 3, going up", with the number large and amber.
//! The software for it is written, but on the screen the pieces are lying around
//! as three separate labels, and the number is as small and white as the rest.
//!
//! `Text::new("Hello")` is a UI node that shows a text. It is one block with one
//! style. If a part of it needs a style of its own, or changes on its own, make
//! that part a `TextSpan`, on a *child* of the text entity:
//!
//! ```ignore
//! commands.spawn((
//!     Text::new("Score: "),
//!     children![(TextSpan::new("0"), TextColor(Color::WHITE)), TextSpan::new(" points")],
//! ));
//! ```
//!
//! All spans are joined to the text of the root, in order, and flow on as one block:
//! "Score: 0 points". A span is not a `Node`, it has no box of its own. A `Text`
//! inside a `Text`, on the other hand, is just another separate node.
//!
//! The style components are `TextFont` and `TextColor`. They belong to a single
//! entity, root or span, and are *not* inherited by its children. The font size is
//! not a plain number: `TextFont::from_font_size(px)` is the shortcut for pixels.
//!
//! Your mission:
//! 1. Turn the three labels into one text, and style the number.
//! 2. Repair `update_display`, which has to follow suit.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ui/text/text.rs

use bevy::prelude::*;

const AMBER: Color = Color::srgb(1.0, 0.75, 0.0);

#[derive(Resource)]
struct Elevator {
    floor: i32,
    direction: &'static str,
}

/// The root of the text on the display.
#[derive(Component)]
struct Display;

/// The part of the text with the number of the floor.
#[derive(Component)]
struct FloorNumber;

/// The part of the text after the number.
#[derive(Component)]
struct Direction;

fn build_display(mut commands: Commands) {
    // TODO: make this a single text, with a number of 48 pixels in `AMBER`.
    commands.spawn((
        Display,
        Text::new("Floor "),
        children![
            (FloorNumber, Text::new("?")),
            (Direction, Text::new("")),
        ],
    ));
}

// TODO: the parts of the text are no longer what they were.
fn update_display(
    elevator: Res<Elevator>,
    mut number: Single<&mut Text, With<FloorNumber>>,
    mut direction: Single<&mut Text, (With<Direction>, Without<FloorNumber>)>,
) {
    number.0 = elevator.floor.to_string();
    direction.0 = format!(", {}", elevator.direction);
}

fn display_plugin(app: &mut App) {
    app.insert_resource(Elevator { floor: 1, direction: "waiting" })
        .add_systems(Startup, build_display)
        .add_systems(Update, update_display);
}

fn main() {
    let mut app = support::ui::app(400, 600);
    app.add_plugins(display_plugin);
    app.update();
    println!("The display reads {:?}", support::ui::read_text::<Display>(&mut app));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use support::ui::{self, read_text, rect};

    fn only<C: Component>(app: &mut App) -> Entity {
        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<C>>();
        query.single(world).expect("each part of the display should exist exactly once")
    }

    fn display_at(floor: i32, direction: &'static str) -> App {
        let mut app = ui::app(800, 600);
        app.add_plugins(display_plugin);
        app.update();
        app.insert_resource(Elevator { floor, direction });
        app.update();
        app
    }

    #[test]
    fn the_display_is_a_single_text() {
        let mut app = display_at(3, "going up");
        assert_eq!(
            read_text::<Display>(&mut app),
            "Floor 3, going up",
            "all parts should belong to the text of the `Display` entity"
        );
        let display = only::<Display>(&mut app);
        for (part, text) in
            [(only::<FloorNumber>(&mut app), "3"), (only::<Direction>(&mut app), ", going up")]
        {
            let span = app.world().get::<TextSpan>(part).map(|span| span.0.as_str());
            assert_eq!(span, Some(text), "each part should be a span with its own piece of text");
            let parent = app.world().get::<ChildOf>(part).map(|child_of| child_of.parent());
            assert_eq!(parent, Some(display), "the spans should be children of the `Display`");
        }
    }

    #[test]
    fn the_display_follows_the_elevator() {
        let mut app = display_at(12, "going down");
        assert_eq!(read_text::<Display>(&mut app), "Floor 12, going down");
        app.insert_resource(Elevator { floor: -1, direction: "waiting" });
        app.update();
        assert_eq!(read_text::<Display>(&mut app), "Floor -1, waiting");
    }

    #[test]
    fn only_the_number_is_large_and_amber() {
        let mut app = display_at(3, "going up");
        let number = only::<FloorNumber>(&mut app);
        let others = [only::<Display>(&mut app), only::<Direction>(&mut app)];
        let size = |entity| app.world().get::<TextFont>(entity).unwrap().font_size;
        let color = |entity| app.world().get::<TextColor>(entity).unwrap().0;

        assert_eq!(size(number), FontSize::Px(48.0), "the font size of the number");
        assert_eq!(color(number), AMBER, "the color of the number");
        for other in others {
            assert_eq!(size(other), TextFont::default().font_size, "the other text stays small");
            assert_eq!(color(other), TextColor::default().0, "the other text stays white");
        }
    }

    #[test]
    fn the_text_takes_as_much_space_as_it_needs() {
        let mut width = |floor| {
            let mut app = display_at(floor, "going up");
            let display = only::<Display>(&mut app);
            rect(&app, display).width()
        };
        assert!(width(100) > width(1), "a longer number should make the whole text wider");
    }
}
