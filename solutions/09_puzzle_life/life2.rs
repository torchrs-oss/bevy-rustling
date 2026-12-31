//! life2 -- "Nosy Neighbours"
//!
//! The dish is full of cells (your `spawn_cells` from stage 1, which now also gives
//! every cell a `Neighbours(0)`). The fate of a cell depends on one number: how many of
//! the eight squares around it are alive.
//!
//! Stage 2 is the head count. For each cell you need to look at *other* entities:
//!
//!     cell (x, y) --AROUND--> square --Grid--> Entity --query--> is it Alive?
//!
//! For the last step, remember that a query can be asked about one particular entity.
//! `query.contains(entity)` says whether that entity matches, and a query that fetches
//! nothing, `Query<(), With<Door>>`, is a fine way to ask a yes/no question.
//!
//! House rules:
//! * a cell is not its own neighbour;
//! * a square that is not in the `Grid` is off the board and counts as dead;
//! * the count is redone from scratch every frame.
//!
//! Your mission: write `count_neighbours`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html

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

/// How many living neighbours a cell had at the last count.
#[derive(Component)]
struct Neighbours(usize);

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

fn spawn_cells(mut commands: Commands, seed: Res<Seed>, mut grid: ResMut<Grid>) {
    for y in 0..seed.height {
        for x in 0..seed.width {
            let mut cell = commands.spawn((Cell { x, y }, Neighbours(0)));
            if seed.living.contains(&(x, y)) {
                cell.insert(Alive);
            }
            grid.0.insert((x, y), cell.id());
        }
    }
}

/// The offsets of the eight squares around a cell.
#[rustfmt::skip]
const AROUND: [(i32, i32); 8] = [
    (-1, -1), (0, -1), (1, -1),
    (-1,  0),          (1,  0),
    (-1,  1), (0,  1), (1,  1),
];

fn count_neighbours(
    mut cells: Query<(&Cell, &mut Neighbours)>,
    living: Query<(), With<Alive>>,
    grid: Res<Grid>,
) {
    for (cell, mut neighbours) in &mut cells {
        neighbours.0 = AROUND
            .iter()
            .filter_map(|(dx, dy)| grid.0.get(&(cell.x + dx, cell.y + dy)))
            .filter(|&&entity| living.contains(entity))
            .count();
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
        .add_systems(Startup, spawn_cells)
        .add_systems(Update, count_neighbours);
    app.update();
    println!("{}", draw(&mut app).join("\n"));
    let mut cells = app.world_mut().query::<(&Cell, &Neighbours)>();
    for (cell, neighbours) in cells.iter(app.world()) {
        println!("({}, {}) has {} living neighbours", cell.x, cell.y, neighbours.0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn dish(width: i32, height: i32, living: &[(i32, i32)]) -> App {
        let mut app = App::new();
        app.insert_resource(Seed { width, height, living: living.to_vec() })
            .init_resource::<Grid>()
            .add_systems(Startup, spawn_cells)
            .add_systems(Update, count_neighbours);
        app
    }

    /// The neighbour counts, one string of digits per row.
    fn counts(app: &App) -> Vec<String> {
        let (seed, grid) = (app.world().resource::<Seed>(), app.world().resource::<Grid>());
        let count = |x, y| app.world().get::<Neighbours>(grid.0[&(x, y)]).unwrap().0;
        let row = |y| (0..seed.width).map(|x| count(x, y).to_string()).collect();
        (0..seed.height).map(row).collect()
    }

    #[test]
    fn three_in_a_row() {
        let mut app = dish(5, 3, &[(1, 1), (2, 1), (3, 1)]);
        app.update();
        assert_eq!(counts(&app), ["12321", "11211", "12321"], "wrong counts around `.###.`");
    }

    #[test]
    fn a_full_dish_has_quiet_corners() {
        let everyone: Vec<_> = (0..9).map(|i| (i % 3, i / 3)).collect();
        let mut app = dish(3, 3, &everyone);
        app.update();
        assert_eq!(counts(&app), ["353", "585", "353"], "wrong counts in a full 3x3 dish");
    }

    #[test]
    fn every_frame_is_a_fresh_count() {
        let mut app = dish(3, 1, &[(0, 0), (2, 0)]);
        app.update();
        app.update();
        assert_eq!(counts(&app), ["020"], "nothing changed, so a second count must agree");

        let left = app.world().resource::<Grid>().0[&(0, 0)];
        app.world_mut().entity_mut(left).remove::<Alive>();
        app.update();
        assert_eq!(counts(&app), ["010"], "the left cell died, so the middle lost a neighbour");
    }

    #[test]
    fn strays_outside_the_grid_do_not_count() {
        let mut app = dish(3, 1, &[(0, 0)]);
        // Some dust fell into the dish: it claims to be a cell, but the Grid knows better.
        app.world_mut().spawn((Cell { x: 2, y: 0 }, Alive, Neighbours(0)));
        app.update();
        assert_eq!(counts(&app), ["010"], "only cells found through the Grid may be counted");
    }
}
