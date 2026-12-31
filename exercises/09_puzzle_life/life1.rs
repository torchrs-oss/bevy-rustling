//! life1 -- "An Empty Petri Dish"
//!
//! Welcome to the lab! Over four exercises you will build one program: Conway's Game
//! of Life, a grid of cells that live, die and breed by simple rules. Each file starts
//! with the finished work of the previous one, so you will watch your program grow.
//!
//! Stage 1 is the dish itself. In ECS terms:
//!
//! * every square, living or dead, is an entity with a `Cell { x, y }`;
//! * a living cell also has the `Alive` marker. Birth and death will later be nothing
//!   more than inserting and removing that marker;
//! * a query can't jump straight to "the cell at (3, 4)", so the `Grid` resource
//!   remembers which entity sits on which square.
//!
//! Filling an index while spawning looks impossible at first, because commands are
//! deferred: the entity does not exist yet. But its ID is reserved at once, and
//! `EntityCommands::id()` hands it to you:
//!
//!     let mut rock = commands.spawn(Rock);   // queued
//!     rock.insert(Mossy);                    // queued
//!     let entity = rock.id();                // available right now
//!
//! The current code only spawns the living. Without dead cells, nobody can be born!
//!
//! Your mission: fill the dish and its index.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html

use bevy::prelude::*;
use std::collections::HashMap;

/// One square of the board. Dead squares are entities too!
#[derive(Component, Debug, PartialEq)]
struct Cell {
    x: i32,
    y: i32,
}

/// Marker: this cell is currently alive.
#[derive(Component)]
struct Alive;

/// The size of the board, and which squares start out alive.
#[derive(Resource)]
struct Seed {
    width: i32,
    height: i32,
    living: Vec<(i32, i32)>,
}

/// Index: which entity sits on square (x, y)?
#[derive(Resource, Default)]
struct Grid(HashMap<(i32, i32), Entity>);

// TODO: spawn a `Cell` for EVERY square of the board (x in 0..width, y in 0..height).
//       Only the squares listed in `seed.living` also get the `Alive` marker.
// TODO: record the entity of every square in the `Grid`.
fn spawn_cells(mut commands: Commands, seed: Res<Seed>, mut grid: ResMut<Grid>) {
    for &(x, y) in &seed.living {
        commands.spawn((Cell { x, y }, Alive));
    }
}

/// Draws the board, one string per row: `#` is alive, `.` is dead. (Given, no bugs here.)
fn draw(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let (width, height) = (world.resource::<Seed>().width, world.resource::<Seed>().height);
    let mut rows = vec![vec!['?'; width as usize]; height as usize];
    let mut cells = world.query::<(&Cell, Has<Alive>)>();
    for (cell, alive) in cells.iter(world) {
        rows[cell.y as usize][cell.x as usize] = if alive { '#' } else { '.' };
    }
    rows.into_iter().map(String::from_iter).collect()
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Seed { width: 5, height: 3, living: vec![(1, 1), (2, 1), (3, 1)] })
        .init_resource::<Grid>()
        .add_systems(Startup, spawn_cells);
    app.update();
    println!("{} squares in the index", app.world().resource::<Grid>().0.len());
    println!("{}", draw(&mut app).join("\n"));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn dish(width: i32, height: i32, living: &[(i32, i32)]) -> App {
        let mut app = App::new();
        app.insert_resource(Seed { width, height, living: living.to_vec() })
            .init_resource::<Grid>()
            .add_systems(Startup, spawn_cells);
        app.update();
        app
    }

    #[test]
    fn every_square_has_exactly_one_cell() {
        let mut app = dish(4, 3, &[(1, 0), (3, 2)]);
        let mut cells = app.world_mut().query::<&Cell>();
        let mut found: Vec<_> = cells.iter(app.world()).map(|c| (c.y, c.x)).collect();
        found.sort();
        let expected: Vec<_> = (0..3).flat_map(|y| (0..4).map(move |x| (y, x))).collect();
        assert_eq!(found, expected, "a 4x3 dish needs one Cell per square, listed here as (y, x)");
    }

    #[test]
    fn only_the_seeded_cells_are_alive() {
        let mut app = dish(4, 3, &[(1, 0), (3, 2)]);
        assert_eq!(draw(&mut app), [".#..", "....", "...#"], "`#` alive, `.` dead, `?` no cell");
        let mut app = dish(2, 2, &[(0, 1)]);
        assert_eq!(draw(&mut app), ["..", "#."], "`#` alive, `.` dead, `?` no cell");
    }

    #[test]
    fn the_grid_knows_who_sits_where() {
        let app = dish(4, 3, &[(1, 0), (3, 2)]);
        let grid = &app.world().resource::<Grid>().0;
        assert_eq!(grid.len(), 12, "the Grid should index all 12 squares, dead ones included");
        for (&(x, y), &entity) in grid {
            let cell = app.world().get::<Cell>(entity);
            assert_eq!(cell, Some(&Cell { x, y }), "the Grid is wrong about square ({x}, {y})");
        }
    }
}
