//! queries3 -- "The Judge's Scorecard"
//!
//! Every sheep scores 10 points. A sheep with a `Ribbon` adds the ribbon's
//! points, and a black sheep counts double. But the judge's system only scores
//! sheep that have a ribbon AND black wool, so most of the flock gets nothing!
//!
//! A component named in a query's data is a requirement: entities without it are
//! skipped. When a component is optional, say so:
//!
//! * `Option<&Ribbon>` -- every entity still matches; you get `Some(&Ribbon)`
//!   or `None`.
//! * `Has<BlackWool>`  -- every entity still matches; you get a `bool`. Perfect
//!   for markers, where there is no data to read.
//!
//! Your mission: score every sheep correctly.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Has.html

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;

/// Bonus points pinned on a sheep.
#[derive(Component)]
struct Ribbon(u32);

#[derive(Component)]
struct BlackWool;

#[derive(Component)]
struct Score(u32);

// TODO: every sheep must be scored, with or without a ribbon or black wool.
fn judge(mut query: Query<(&mut Score, &Ribbon, &BlackWool), With<Sheep>>) {
    for (mut score, ribbon, _black) in &mut query {
        let points = 10 + ribbon.0;
        score.0 = points * 2;
    }
}

fn spawn_flock(mut commands: Commands) {
    commands.spawn((Sheep, Score(0)));
    commands.spawn((Sheep, Score(0), Ribbon(5)));
    commands.spawn((Sheep, Score(0), BlackWool));
}

fn announce(query: Query<&Score, With<Sheep>>) {
    for score in &query {
        println!("A sheep scores {}", score.0);
    }
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_flock)
        .add_systems(Update, (judge, announce).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sheep_is_scored() {
        let mut app = App::new();
        app.add_systems(Update, judge);
        let world = app.world_mut();
        let plain = world.spawn((Sheep, Score(0))).id();
        let ribbon = world.spawn((Sheep, Score(0), Ribbon(5))).id();
        let black = world.spawn((Sheep, Score(0), BlackWool)).id();
        let both = world.spawn((Sheep, Score(0), Ribbon(3), BlackWool)).id();
        let scarecrow = world.spawn((Score(0), Ribbon(99))).id();
        app.update();

        let score = |e| app.world().get::<Score>(e).unwrap().0;
        assert_eq!(score(plain), 10, "a plain sheep scores 10");
        assert_eq!(score(ribbon), 15, "a ribbon adds its points");
        assert_eq!(score(black), 20, "a black sheep counts double");
        assert_eq!(score(both), 26, "ribbon first, then double for black wool");
        assert_eq!(score(scarecrow), 0, "the scarecrow is not a sheep");
    }
}
