//! sokoban2 -- "One Step at a Time"
//!
//! The warehouse is built and the keeper is standing in it, frozen solid. Orders are
//! coming in over the radio ("Left! Up! Up!") but nobody is listening.
//!
//! The game does not care *who* gives the orders: a keyboard, a replay file, or a test.
//! So a step is a `Move` message, and one system turns messages into motion. When you
//! add a keyboard later, this system will not change by a single line.
//!
//! Two things to keep in mind:
//!
//! * Several messages may arrive in the same frame. Handle all of them, in order, and
//!   judge each one from the square where the previous one left the keeper.
//! * Walls and keeper both have a `Pos`, and only one of those queries is mutable. Look
//!   at the filters that keep the two queries from conflicting.
//!
//! Your mission: fill in `move_keeper`. A step into a wall is ignored; the keeper stays
//! put and waits for the next order.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs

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
    walls: Query<&Pos, (With<Wall>, Without<Keeper>)>,
) {
    for direction in moves.read() {
        let target = keeper.step(*direction);
        if walls.iter().any(|wall| *wall == target) {
            continue;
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
    app.insert_resource(Level("#####\n#@  #\n#####\n")).add_plugins(sokoban);
    app.add_systems(PostUpdate, |keeper: Single<&Pos, With<Keeper>>| {
        println!("The keeper is at {:?}", *keeper);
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

    const ROOM: &str = "\
#####
#@  #
# # #
#   #
#####
";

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
    fn the_keeper_follows_orders() {
        let mut app = warehouse(ROOM);
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, "#####\n# @ #\n# # #\n#   #\n#####\n", "Right is one step right");
        play(&mut app, &[Move::Left, Move::Down]);
        assert_board(&mut app, "#####\n#   #\n#@# #\n#   #\n#####\n", "then Left, then Down");
        play(&mut app, &[Move::Up]);
        assert_board(&mut app, ROOM, "Up should lead back to the start");
    }

    #[test]
    fn walls_are_solid() {
        let mut app = warehouse(ROOM);
        play(&mut app, &[Move::Up, Move::Left]);
        assert_board(&mut app, ROOM, "the keeper must not walk into the outer wall");
        play(&mut app, &[Move::Right, Move::Down]);
        assert_board(&mut app, "#####\n# @ #\n# # #\n#   #\n#####\n", "the pillar is a wall too");

        // A different floor plan: ask the `Wall` entities where the walls are.
        let mut app = warehouse("######\n#   @#\n###  #\n  ####\n");
        play(&mut app, &[Move::Down, Move::Down, Move::Left, Move::Up, Move::Left, Move::Left]);
        play(&mut app, &[Move::Left, Move::Left, Move::Down]);
        assert_board(&mut app, "######\n#@   #\n###  #\n  ####\n", "walls are wherever the level puts them");
    }

    #[test]
    fn a_burst_of_orders_is_handled_in_one_frame() {
        let mut app = warehouse(ROOM);
        // The third order hits the wall. The ones after it still count.
        for step in [Move::Right, Move::Right, Move::Right, Move::Down, Move::Down] {
            app.world_mut().write_message(step);
        }
        app.update();
        let expected = "#####\n#   #\n# # #\n#  @#\n#####\n";
        assert_board(&mut app, expected, "all five orders should be handled, one after another");
        app.update();
        assert_board(&mut app, expected, "an order must be carried out only once");
    }
}
