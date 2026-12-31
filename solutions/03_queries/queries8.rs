//! queries8 -- "Into the Pen!"
//!
//! The final round. Get every sheep and goat into the pen, using what you have
//! learned about queries. The rules, applied once per frame:
//!
//! `herd`
//! * Every `Sheep` and every `Goat` walks toward the `Pen`, on both axes at once.
//! * An animal covers `Pace` tiles per axis (1 if it has no `Pace`), and never
//!   overshoots the pen. A `Lame` animal covers 1 tile, whatever its `Pace`.
//! * An animal with a `Nap` above 0 does not walk: its `Nap` drops by 1 instead.
//!
//! `whistle`
//! * The dog's `Chasing` is the animal farthest from the pen, counting steps in
//!   `x` plus steps in `y`. It is `None` once everyone is in.
//!
//! `keep_score`
//! * The `Scoreboard` shows how many animals are on the pen's tile.
//!
//! There is one pen, one dog and one scoreboard. `i32::clamp` and `abs_diff` are
//! handy.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;
#[derive(Component)]
struct Goat;
#[derive(Component)]
struct Dog;
#[derive(Component)]
struct Lame;
#[derive(Component)]
struct Pace(i32);
#[derive(Component)]
struct Nap(u32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Pen {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Chasing(Option<Entity>);

#[derive(Component)]
struct Scoreboard {
    penned: usize,
}

fn herd(
    pen: Single<&Pen>,
    mut animals: Query<
        (&mut Position, Option<&Pace>, Has<Lame>, Option<&mut Nap>),
        Or<(With<Sheep>, With<Goat>)>,
    >,
) {
    for (mut position, pace, lame, nap) in &mut animals {
        if let Some(mut nap) = nap
            && nap.0 > 0
        {
            nap.0 -= 1;
            continue;
        }
        let step = if lame { 1 } else { pace.map_or(1, |pace| pace.0) };
        position.x += (pen.x - position.x).clamp(-step, step);
        position.y += (pen.y - position.y).clamp(-step, step);
    }
}

fn whistle(
    pen: Single<&Pen>,
    mut chasing: Single<&mut Chasing, With<Dog>>,
    animals: Query<(Entity, &Position), Or<(With<Sheep>, With<Goat>)>>,
) {
    let distance = |p: &Position| p.x.abs_diff(pen.x) + p.y.abs_diff(pen.y);
    chasing.0 = animals
        .iter()
        .filter(|(_, position)| distance(position) > 0)
        .max_by_key(|(_, position)| distance(position))
        .map(|(entity, _)| entity);
}

fn keep_score(
    pen: Single<&Pen>,
    mut scoreboard: Single<&mut Scoreboard>,
    animals: Query<&Position, Or<(With<Sheep>, With<Goat>)>>,
) {
    scoreboard.penned = animals
        .iter()
        .filter(|position| position.x == pen.x && position.y == pen.y)
        .count();
}

fn spawn_trial(mut commands: Commands) {
    commands.spawn(Pen { x: 0, y: 0 });
    commands.spawn((Dog, Chasing(None)));
    commands.spawn(Scoreboard { penned: 0 });
    commands.spawn((Sheep, Position { x: 6, y: -4 }, Pace(2)));
    commands.spawn((Goat, Position { x: -3, y: 5 }, Nap(2)));
}

fn report(scoreboard: Single<&Scoreboard>) {
    println!("Animals in the pen: {}", scoreboard.penned);
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_trial)
        .add_systems(Update, (herd, whistle, keep_score, report).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_flock_ends_up_in_the_pen() {
        let mut app = App::new();
        app.add_systems(Update, (herd, whistle, keep_score).chain());
        let w = app.world_mut();
        let at = |x, y| Position { x, y };
        w.spawn(Pen { x: 2, y: 1 });
        let dog = w.spawn((Dog, at(20, 20), Chasing(None))).id();
        let board = w.spawn(Scoreboard { penned: 99 }).id();
        let quick = w.spawn((Sheep, at(9, -1), Pace(3))).id();
        let slow = w.spawn((Sheep, at(2, 7))).id();
        let lame = w.spawn((Sheep, Lame, Pace(5), at(-3, 1))).id();
        let sleepy = w.spawn((Goat, Nap(2), at(12, 1))).id();
        let home = w.spawn((Goat, at(2, 1))).id();
        let dozy = w.spawn((Goat, Nap(2), at(-5, 9))).id();
        w.spawn(at(2, 1)); // a water trough in the pen: not an animal
        let flock = [quick, slow, lame, sleepy, home, dozy];

        app.update();
        let w = app.world();
        let position = |e| *w.get::<Position>(e).unwrap();
        assert_eq!(position(quick), at(6, 1), "Pace(3): 3 tiles per axis, without overshooting");
        assert_eq!(position(slow), at(2, 6), "no Pace means 1 tile");
        assert_eq!(position(lame), at(-2, 1), "a lame sheep covers 1 tile, whatever its Pace");
        assert_eq!(position(sleepy), at(12, 1), "a napping goat stays put");
        assert_eq!(w.get::<Nap>(sleepy).unwrap().0, 1, "the nap should get shorter");
        assert_eq!(position(home), at(2, 1), "an animal in the pen stays there");
        assert_eq!(
            w.get::<Chasing>(dog).unwrap().0,
            Some(dozy),
            "chase the animal farthest from the pen, counting x steps plus y steps"
        );
        let penned = w.get::<Scoreboard>(board).unwrap().penned;
        assert_eq!(penned, 1, "only sheep and goats score: one goat is in so far");

        for _ in 0..20 {
            app.update();
        }
        let w = app.world();
        for animal in flock {
            assert_eq!(w.get::<Position>(animal), Some(&at(2, 1)), "no animal may be left outside");
        }
        assert_eq!(w.get::<Scoreboard>(board).unwrap().penned, 6, "all six animals are penned");
        assert_eq!(w.get::<Chasing>(dog).unwrap().0, None, "nobody left to chase");
        assert_eq!(w.get::<Position>(dog), Some(&at(20, 20)), "the dog is not part of the flock");
    }
}
