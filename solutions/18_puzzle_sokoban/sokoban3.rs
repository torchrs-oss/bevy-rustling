//! sokoban3 -- "Put Your Back Into It"
//!
//! The keeper walks, the walls hold, and the crates are... ghosts. The keeper strolls
//! right through them. Time to give them some weight.
//!
//! The rules of pushing:
//!
//! 1. Stepping towards a crate pushes it one square further in the same direction.
//! 2. The keeper is strong enough for ONE crate. If another crate is behind it, nothing
//!    moves: neither the crates nor the keeper.
//! 3. A crate cannot enter a wall. Again, nothing moves.
//! 4. Goals are painted on the floor and never get in the way.
//!
//! Think of it as looking two squares ahead: `target` is where the keeper wants to
//! stand, and the square beyond it is where a crate would have to go.
//!
//! Now three queries want `Pos`, and two of them want to change it. Bevy refuses to run
//! a system whose queries *might* reach the same component mutably (error B0001), so
//! each pair needs filters proving that no entity can be in both. Rust has an opinion
//! as well: finish asking questions about the crates before you borrow one mutably.
//!
//! Your mission: teach `move_keeper` to push crates.
//!
//! Further reading: https://bevy.org/learn/errors/b0001/

use bevy::prelude::*;

/// A square in the warehouse. `x` grows to the right, `y` grows downwards.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pos {
    x: i32,
    y: i32,
}

/// The parent of everything in the level.
#[derive(Component)]
struct Warehouse;

#[derive(Component)]
struct Wall;

#[derive(Component)]
struct Keeper;

#[derive(Component)]
struct Crate;

#[derive(Component)]
struct Goal;

/// The level, as text.
#[derive(Resource)]
struct Level(&'static str);

fn load_level(mut commands: Commands, level: Res<Level>) {
    let warehouse = commands.spawn(Warehouse).id();
    for (y, row) in level.0.lines().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let pos = Pos { x: x as i32, y: y as i32 };
            let inside = ChildOf(warehouse);
            if symbol == '#' {
                commands.spawn((Wall, pos, inside.clone()));
            }
            if matches!(symbol, '@' | '+') {
                commands.spawn((Keeper, pos, inside.clone()));
            }
            if matches!(symbol, '$' | '*') {
                commands.spawn((Crate, pos, inside.clone()));
            }
            if matches!(symbol, '.' | '+' | '*') {
                commands.spawn((Goal, pos, inside.clone()));
            }
        }
    }
}

/// "Please take one step this way." Somebody else decides who sends these.
#[derive(Message, Debug, Clone, Copy)]
enum Move {
    Up,
    Down,
    Left,
    Right,
}

impl Pos {
    /// The neighbouring square in the given direction.
    fn step(self, direction: Move) -> Pos {
        let Pos { x, y } = self;
        match direction {
            Move::Up => Pos { x, y: y - 1 },
            Move::Down => Pos { x, y: y + 1 },
            Move::Left => Pos { x: x - 1, y },
            Move::Right => Pos { x: x + 1, y },
        }
    }
}

fn move_keeper(
    mut moves: MessageReader<Move>,
    mut keeper: Single<&mut Pos, With<Keeper>>,
    mut crates: Query<&mut Pos, (With<Crate>, Without<Keeper>)>,
    walls: Query<&Pos, (With<Wall>, Without<Keeper>, Without<Crate>)>,
) {
    for direction in moves.read() {
        let target = keeper.step(*direction);
        if walls.iter().any(|wall| *wall == target) {
            continue;
        }
        let beyond = target.step(*direction);
        let blocked = walls.iter().any(|wall| *wall == beyond)
            || crates.iter().any(|other| *other == beyond);
        if let Some(mut pushed) = crates.iter_mut().find(|pos| **pos == target) {
            if blocked {
                continue;
            }
            *pushed = beyond;
        }
        **keeper = target;
    }
}

/// The whole game, as a plugin.
fn sokoban(app: &mut App) {
    app.add_message::<Move>()
        .add_systems(Startup, load_level)
        .add_systems(Update, move_keeper);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Level("######\n#@$ .#\n######\n")).add_plugins(sokoban);
    app.add_systems(PostUpdate, |keeper: Single<&Pos, With<Keeper>>, cargo: Single<&Pos, With<Crate>>| {
        println!("The keeper is at {:?}, the crate at {:?}", *keeper, *cargo);
    });
    for _ in 0..3 {
        app.world_mut().write_message(Move::Right);
        app.update();
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn squares<T: Component>(world: &mut World) -> Vec<Pos> {
        let mut query = world.query_filtered::<&Pos, With<T>>();
        let mut squares: Vec<Pos> = query.iter(world).copied().collect();
        squares.sort();
        squares
    }

    /// Draws the world with the level symbols. `?` marks an impossible pile-up.
    fn render(world: &mut World) -> String {
        let walls = squares::<Wall>(world);
        let keepers = squares::<Keeper>(world);
        let crates = squares::<Crate>(world);
        let goals = squares::<Goal>(world);
        let width = walls.iter().map(|p| p.x + 1).max().unwrap_or(0);
        let height = walls.iter().map(|p| p.y + 1).max().unwrap_or(0);
        let mut picture = String::new();
        for y in 0..height {
            for x in 0..width {
                let count = |v: &[Pos]| v.iter().filter(|p| **p == Pos { x, y }).count();
                picture.push(match (count(&walls), count(&keepers), count(&crates), count(&goals)) {
                    (0, 0, 0, 0) => ' ',
                    (1, 0, 0, 0) => '#',
                    (0, 1, 0, 0) => '@',
                    (0, 1, 0, 1) => '+',
                    (0, 0, 1, 0) => '$',
                    (0, 0, 1, 1) => '*',
                    (0, 0, 0, 1) => '.',
                    _ => '?',
                });
            }
            picture.push('\n');
        }
        picture
    }

    #[track_caller]
    fn assert_board(app: &mut App, expected: &str, rule: &str) {
        let actual = render(app.world_mut());
        let legend = if actual.contains('?') {
            "(? = two things on one square that cannot share it, e.g. keeper and crate)\n"
        } else {
            ""
        };
        assert!(actual == expected, "{rule}\n\nexpected:\n{expected}\nbut the warehouse is:\n{actual}{legend}");
    }

    fn warehouse(level: &'static str) -> App {
        let mut app = App::new();
        app.insert_resource(Level(level)).add_plugins(sokoban);
        app.update();
        app
    }

    /// Sends one message per frame.
    fn play(app: &mut App, moves: &[Move]) {
        for step in moves {
            app.world_mut().write_message(*step);
            app.update();
        }
    }

    #[test]
    fn a_crate_can_be_pushed_in_every_direction() {
        for (step, before, after) in [
            (Move::Right, "#####\n#@$ #\n#####\n", "#####\n# @$#\n#####\n"),
            (Move::Left, "#####\n# $@#\n#####\n", "#####\n#$@ #\n#####\n"),
            (Move::Down, "###\n#@#\n#$#\n# #\n###\n", "###\n# #\n#@#\n#$#\n###\n"),
            (Move::Up, "###\n# #\n#$#\n#@#\n###\n", "###\n#$#\n#@#\n# #\n###\n"),
        ] {
            let mut app = warehouse(before);
            play(&mut app, &[step]);
            assert_board(&mut app, after, &format!("{step:?} should push the crate one square"));
        }
    }

    #[test]
    fn a_crate_cannot_be_pushed_into_a_wall() {
        let level = "####\n#@$#\n####\n";
        let mut app = warehouse(level);
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, level, "a wall is behind the crate: nothing may move");
    }

    #[test]
    fn two_crates_are_too_heavy() {
        let level = "######\n#@$$ #\n######\n";
        let mut app = warehouse(level);
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, level, "two crates in a row are too heavy: nothing may move");
    }

    #[test]
    fn crates_are_never_pulled() {
        let mut app = warehouse("######\n# @$ #\n######\n");
        play(&mut app, &[Move::Left]);
        assert_board(&mut app, "######\n#@ $ #\n######\n", "walking away must leave the crate alone");
    }

    #[test]
    fn goals_stay_on_the_floor() {
        let mut app = warehouse("######\n#@*. #\n######\n");
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, "######\n# +* #\n######\n", "a crate slides from goal to goal");
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, "######\n# .+$#\n######\n", "and off again, leaving the goals behind");
    }

    #[test]
    fn a_burst_of_pushes_stops_at_the_wall() {
        let mut app = warehouse("######\n#@$  #\n######\n");
        for _ in 0..4 {
            app.world_mut().write_message(Move::Right);
        }
        app.update();
        assert_board(&mut app, "######\n#  @$#\n######\n", "two pushes fit, the other two do not");
    }
}
