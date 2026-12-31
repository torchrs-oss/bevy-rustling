//! math5 -- "Line of Sight"
//!
//! The aiming laser lies. It reports a clear path when the cue ball is about to
//! clip something, and sometimes it names a ball hiding behind another one.
//!
//! A `RayCast2d` shoots a thin line from a point, along a `Dir2`, up to a
//! maximum length, and says how far away a shape is first met:
//!
//!     let ray = RayCast2d::new(Vec2::ZERO, Dir2::X, 50.0);
//!     let ball = BoundingCircle::new(Vec2::new(10.0, 0.0), 1.0);
//!     ray.circle_intersection_at(&ball); // Some(9.0), or None for a miss
//!
//! But the cue ball is not thin. It touches another ball when their CENTRES are
//! the two radii apart. So cast the centre's path against a target grown by the
//! cue ball's own radius.
//!
//! Your mission: report the FIRST ball the cue ball would hit, and how far its
//! centre travels to get there.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/shape/struct.RayCast2d.html

use bevy::prelude::*;

/// Every ball, the cue ball included, has this radius.
const RADIUS: f32 = 1.0;

/// An object ball (the cue ball is described by `Shot`).
#[derive(Component)]
struct Ball(Vec2);

#[derive(Resource)]
struct Shot {
    from: Vec2,
    aim: Dir2,
    reach: f32,
}

/// The ball that will be struck first, and the distance to the strike.
#[derive(Resource, Default)]
struct Sighting(Option<(Entity, f32)>);

fn sight(shot: Res<Shot>, balls: Query<(Entity, &Ball)>, mut sighting: ResMut<Sighting>) {
    let ray = RayCast2d::new(shot.from, shot.aim, shot.reach);
    // TODO: this aims a needle, and settles for whichever ball it checks first.
    sighting.0 = balls
        .iter()
        .filter_map(|(entity, ball)| {
            let target = BoundingCircle::new(ball.0, 2.0 * RADIUS);
            let distance = ray.circle_intersection_at(&target)?;
            Some((entity, distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
}

fn main() {
    App::new()
        .insert_resource(Shot {
            from: Vec2::ZERO,
            aim: Dir2::X,
            reach: 50.0,
        })
        .init_resource::<Sighting>()
        .add_systems(Update, sight)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn look(from: Vec2, aim: Dir2, reach: f32, balls: &[Vec2]) -> (Vec<Entity>, Option<(Entity, f32)>) {
        let mut app = App::new();
        app.insert_resource(Shot { from, aim, reach })
            .init_resource::<Sighting>()
            .add_systems(Update, sight);
        let ids = balls
            .iter()
            .map(|&at| app.world_mut().spawn(Ball(at)).id())
            .collect();
        app.update();
        (ids, app.world().resource::<Sighting>().0)
    }

    #[test]
    fn the_nearest_ball_wins_however_they_were_racked() {
        for balls in [[20.0, 8.0, 14.0], [8.0, 20.0, 14.0], [14.0, 20.0, 8.0]] {
            let spots = balls.map(|x| Vec2::new(x, 0.0));
            let (ids, seen) = look(Vec2::ZERO, Dir2::X, 50.0, &spots);
            let nearest = ids[balls.iter().position(|&x| x == 8.0).unwrap()];
            let (who, how_far) = seen.expect("three balls dead ahead, but none sighted");
            assert_eq!(who, nearest, "balls at x = {balls:?}: the one at 8 is hit first");
            assert!(close(how_far, 6.0), "the centres meet 2 apart: 6, got {how_far}");
        }
        // One ball is off the line, and one is close to it, but only grazed, and later.
        let spots = [Vec2::new(4.0, 3.0), Vec2::new(9.0, 1.9), Vec2::new(10.0, 0.0)];
        let (ids, seen) = look(Vec2::ZERO, Dir2::X, 50.0, &spots);
        let who = seen.expect("the ball at x = 10 is dead ahead").0;
        assert_eq!(who, ids[2], "first is the ball with the shortest way to CONTACT");
    }

    #[test]
    fn a_thin_cut_still_counts() {
        // 1.6 off the line: a needle misses, a ball of radius 1 clips it.
        let (ids, seen) = look(Vec2::new(1.0, 1.0), Dir2::Y, 50.0, &[Vec2::new(2.6, 11.0)]);
        let (who, how_far) = seen.expect("the cue ball would clip that ball");
        assert_eq!(who, ids[0]);
        assert!(close(how_far, 8.8), "expected contact after 8.8, got {how_far}");
    }

    #[test]
    fn misses_and_short_shots_see_nothing() {
        let wide = look(Vec2::ZERO, Dir2::X, 50.0, &[Vec2::new(10.0, 2.5)]).1;
        assert_eq!(wide, None, "2.5 off the line is a clean miss");
        let short = look(Vec2::ZERO, Dir2::X, 5.0, &[Vec2::new(10.0, 0.0)]).1;
        assert_eq!(short, None, "the shot stops before it gets there");
        let behind = look(Vec2::ZERO, Dir2::X, 50.0, &[Vec2::new(-10.0, 0.0)]).1;
        assert_eq!(behind, None, "that ball is behind the cue");
    }
}
