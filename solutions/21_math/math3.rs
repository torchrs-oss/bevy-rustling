//! math3 -- "Measure Twice"
//!
//! The hall is re-covering its famous OVAL tables and needs numbers: how much
//! cloth, how much cushion rail, and how crowded the table is. The order form is
//! blank, and the ball workshop has been turning out monsters.
//!
//! Bevy has plain geometric shapes: `Rectangle`, `Circle`, `Ellipse` (an oval), ...
//! They have a size but no position, and they are not components, so wrap them
//! in your own. The `Measured2d` trait (in the prelude) measures them:
//!
//!     let mat = Rectangle::new(4.0, 2.0); // full width, full height
//!     let coin = Circle::new(1.0);        // the RADIUS
//!     mat.area();      // 8.0
//!     mat.perimeter(); // 12.0
//!
//! No school formula gives the perimeter of an ellipse. Luckily, you need not know
//! what is inside a shape in order to measure it.
//!
//! Your mission: fix `ball_shape`, then fill in the `survey`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/shape/trait.Measured2d.html

use bevy::prelude::*;

/// The cloth of one table.
#[derive(Component)]
struct Felt(Ellipse);

#[derive(Component)]
struct Ball(Circle);

#[derive(Resource, Default)]
struct Order {
    /// Area of the cloth.
    cloth: f32,
    /// Total length of cushion rail around the cloth.
    rail: f32,
    /// Fraction of the cloth hidden under balls, from 0.0 to 1.0.
    covered: f32,
}

/// Ball makers quote the DIAMETER.
fn ball_shape(diameter: f32) -> Circle {
    // TODO: these balls come out twice as wide as ordered.
    Circle::new(diameter / 2.0)
}

fn survey(felt: Single<&Felt>, balls: Query<&Ball>, mut order: ResMut<Order>) {
    // TODO: fill in all three fields of the order by measuring the shapes.
    order.cloth = felt.0.area();
    order.rail = felt.0.perimeter();
    let under_balls: f32 = balls.iter().map(|ball| ball.0.area()).sum();
    order.covered = under_balls / order.cloth;
}

fn main() {
    App::new()
        .init_resource::<Order>()
        .add_systems(Update, survey)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    fn measure(width: f32, height: f32, diameters: &[f32]) -> (f32, f32, f32) {
        let mut app = App::new();
        app.init_resource::<Order>().add_systems(Update, survey);
        app.world_mut().spawn(Felt(Ellipse::from_size(Vec2::new(width, height))));
        for &d in diameters {
            app.world_mut().spawn(Ball(ball_shape(d)));
        }
        app.update();
        let order = app.world().resource::<Order>();
        (order.cloth, order.rail, order.covered)
    }

    #[test]
    fn a_ball_is_as_wide_as_ordered() {
        let radius = ball_shape(5.0).radius;
        assert!(close(radius, 2.5), "a ball of diameter 5 has radius 2.5, not {radius}");
    }

    #[test]
    fn the_small_table() {
        let (cloth, rail, covered) = measure(8.0, 4.0, &[2.0, 2.0]);
        assert!(close(cloth, 8.0 * PI), "cloth should be 8 PI, got {cloth}");
        assert!(close(rail, 19.377), "rail is the perimeter of the cloth: 19.377, got {rail}");
        assert!(close(covered, 0.25), "two balls hide a quarter of the cloth, not {covered}");
    }

    #[test]
    fn the_big_table() {
        let (cloth, rail, covered) = measure(20.0, 8.0, &[2.0, 4.0, 4.0, 4.0]);
        assert!(close(cloth, 40.0 * PI), "cloth should be 40 PI, got {cloth}");
        assert!(close(rail, 46.026), "rail should be 46.026, got {rail}");
        assert!(close(covered, 13.0 / 40.0), "the balls hide 13/40 of the cloth, not {covered}");
    }
}
