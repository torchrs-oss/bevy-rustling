//! queries7 -- "Mind Your Elbows"
//!
//! Sheep that crowd each other get grumpy. The judge wants every bump counted.
//!
//! To compare entities with one another, ask for every unordered pair:
//! `query.iter_combinations::<2>()` yields `[a, b]`, never `[a, a]`, and never
//! both `[a, b]` and `[b, a]`. To change the items, use the `_mut` version,
//! which is not a normal `for` iterator:
//!
//! ```ignore
//! let mut pairs = query.iter_combinations_mut::<2>();
//! while let Some([mut a, mut b]) = pairs.fetch_next() {
//!     // `a` and `b` are two different entities
//! }
//! ```
//!
//! Your mission: two sheep are crowding each other when they are at most 1 apart
//! in `x` AND at most 1 apart in `y`. For each such pair, give BOTH sheep a bump.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/iter_combinations.rs

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;

#[derive(Component)]
struct Position {
    x: i32,
    y: i32,
}

/// How many neighbours are crowding this animal.
#[derive(Component)]
struct Bumps(u32);

fn count_bumps(mut sheep: Query<(&Position, &mut Bumps), With<Sheep>>) {
    for (_position, mut bumps) in &mut sheep {
        bumps.0 = 0;
    }

    let mut pairs = sheep.iter_combinations_mut::<2>();
    while let Some([(a, mut a_bumps), (b, mut b_bumps)]) = pairs.fetch_next() {
        if a.x.abs_diff(b.x) <= 1 && a.y.abs_diff(b.y) <= 1 {
            a_bumps.0 += 1;
            b_bumps.0 += 1;
        }
    }
}

fn spawn_flock(mut commands: Commands) {
    commands.spawn((Sheep, Position { x: 0, y: 0 }, Bumps(0)));
    commands.spawn((Sheep, Position { x: 1, y: 1 }, Bumps(0)));
    commands.spawn((Sheep, Position { x: 9, y: 9 }, Bumps(0)));
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_flock)
        .add_systems(Update, count_bumps)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_crowding_pair_bumps_both_sheep() {
        let mut app = App::new();
        app.add_systems(Update, count_bumps);
        let world = app.world_mut();
        let mut sheep = |x, y| world.spawn((Sheep, Position { x, y }, Bumps(7))).id();
        let flock = [
            sheep(0, 0),
            sheep(1, 0),
            sheep(1, 1),
            sheep(2, 2), // touches only the one at (1, 1)
            sheep(5, 5),
            sheep(5, 7), // two rows away: no bump
        ];
        let dog = world.spawn((Position { x: 0, y: 0 }, Bumps(0))).id();

        app.update();
        app.update();

        let bumps = |e| app.world().get::<Bumps>(e).unwrap().0;
        assert_eq!(flock.map(bumps), [2, 2, 3, 1, 0, 0], "bumps per sheep, counted afresh each frame");
        assert_eq!(bumps(dog), 0, "the dog is not part of the flock");
    }
}
