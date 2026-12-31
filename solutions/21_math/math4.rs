//! math4 -- "Kiss and Drop"
//!
//! The referee has gone home and the automatic one is hopeless: it misses balls
//! that are plainly touching, and as soon as there is a pocket on the table, it
//! declares every single ball potted.
//!
//! A `Circle` is only a size. A `BoundingCircle` is a circle put somewhere, and an
//! `Aabb2d` is a box put somewhere. Any two of them can be tested for contact:
//!
//!     let ball = BoundingCircle::new(Vec2::ZERO, 1.0);         // centre, radius
//!     let other = BoundingCircle::new(Vec2::new(1.5, 0.0), 1.0);
//!     ball.intersects(&other); // true: they touch or overlap
//!     let slab = Aabb2d::new(Vec2::new(0.0, 4.0), Vec2::new(5.0, 2.0)); // centre, HALF size
//!     ball.intersects(&slab);  // false: the slab starts at y = 2
//!
//! (`intersects` comes from the `IntersectsVolume` trait, in the prelude.)
//!
//! Your mission: two balls kiss when their circles meet. The pockets of this table
//! are greedy rectangular slots: a ball drops as soon as any part of it touches one.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/math/bounding_2d.rs

use bevy::prelude::*;

#[derive(Component)]
struct Position(Vec2);

#[derive(Component)]
struct Ball {
    radius: f32,
}

#[derive(Component)]
struct Pocket {
    half_size: Vec2,
}

/// The pairs of balls touching this frame.
#[derive(Resource, Default)]
struct Kisses(Vec<[Entity; 2]>);

fn find_kisses(balls: Query<(Entity, &Position, &Ball)>, mut kisses: ResMut<Kisses>) {
    kisses.0.clear();
    for [(a, a_at, a_ball), (b, b_at, b_ball)] in balls.iter_combinations() {
        let first = BoundingCircle::new(a_at.0, a_ball.radius);
        let second = BoundingCircle::new(b_at.0, b_ball.radius);
        if first.intersects(&second) {
            kisses.0.push([a, b]);
        }
    }
}

fn pot_balls(
    mut commands: Commands,
    balls: Query<(Entity, &Position, &Ball)>,
    pockets: Query<(&Position, &Pocket)>,
) {
    for (entity, at, ball) in &balls {
        for (pocket_at, pocket) in &pockets {
            let slot = Aabb2d::new(pocket_at.0, pocket.half_size);
            if slot.intersects(&BoundingCircle::new(at.0, ball.radius)) {
                commands.entity(entity).despawn();
                break;
            }
        }
    }
}

fn main() {
    App::new()
        .init_resource::<Kisses>()
        .add_systems(Update, (pot_balls, find_kisses).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> App {
        let mut app = App::new();
        app.init_resource::<Kisses>()
            .add_systems(Update, (pot_balls, find_kisses).chain());
        app
    }

    fn ball(app: &mut App, x: f32, y: f32, radius: f32) -> Entity {
        app.world_mut()
            .spawn((Position(Vec2::new(x, y)), Ball { radius }))
            .id()
    }

    fn kissed(app: &App, a: Entity, b: Entity) -> bool {
        let kisses = &app.world().resource::<Kisses>().0;
        kisses.contains(&[a, b]) || kisses.contains(&[b, a])
    }

    #[test]
    fn touching_balls_kiss() {
        let mut app = table();
        let small = ball(&mut app, 0.0, 0.0, 1.0);
        let big = ball(&mut app, 3.5, 0.0, 3.0);
        let near = ball(&mut app, 0.0, 1.8, 1.0);
        let lonely = ball(&mut app, -2.5, 0.0, 1.0);
        app.update();
        assert!(kissed(&app, small, big), "the small and big ball overlap");
        assert!(kissed(&app, small, near), "centres 1.8 apart, radius 1 each: a kiss");
        for other in [small, big, near] {
            assert!(!kissed(&app, lonely, other), "the ball on the left is close, but touches nobody");
        }
    }

    #[test]
    fn only_a_ball_touching_the_slot_drops() {
        let mut app = table();
        // The slot reaches from (8, 4) to (12, 6).
        let half_size = Vec2::new(2.0, 1.0);
        app.world_mut().spawn((Position(Vec2::new(10.0, 5.0)), Pocket { half_size }));
        for (x, y, drops, place) in [
            (9.2, 4.4, true, "in the middle of the slot"),
            (12.8, 5.0, true, "over the short edge"),
            (10.0, 6.8, true, "over the long edge"),
            (10.0, 7.2, false, "just above the slot"),
            (12.8, 6.8, false, "near the corner, but its round edge does not reach it"),
        ] {
            let ball = ball(&mut app, x, y, 1.0);
            app.update();
            let dropped = app.world().get_entity(ball).is_err();
            assert_eq!(dropped, drops, "ball of radius 1 at ({x}, {y}), {place}: does it drop?");
        }
    }
}
