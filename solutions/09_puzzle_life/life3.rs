//! life3 -- "Births, Deaths and a Helpful Assistant"
//!
//! The counts are right (your `count_neighbours` from stage 2 is below). Time for
//! Conway's rules, all of which apply to the whole board *at the same moment*:
//!
//! * a living cell with 2 or 3 living neighbours survives, any other living cell dies;
//! * a dead cell with exactly 3 living neighbours is born.
//!
//! "At the same moment" is the hard part, because systems run one after another. The
//! trick is a snapshot: `Neighbours` holds the counts of the *old* generation, and
//! every decision must be based on that same old board:
//!
//!     count (old board) --> decide (queue commands) --> commands applied (new board)
//!
//! Remember what happens between two chained systems if the first one uses `Commands`:
//! Bevy inserts a sync point, and the next system sees the changed world.
//!
//! Your lab assistant has already scheduled everything in the `life` plugin, "and
//! I've made sure the numbers are nice and fresh!" Hmm.
//!
//! Your mission: write the two rule systems, then check the assistant's schedule.
//! The first `app.update()` spawns the cells and plays generation 1.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs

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

fn apply_deaths(mut commands: Commands, living: Query<(Entity, &Neighbours), With<Alive>>) {
    for (entity, neighbours) in &living {
        if neighbours.0 < 2 || neighbours.0 > 3 {
            commands.entity(entity).remove::<Alive>();
        }
    }
}

fn apply_births(mut commands: Commands, dead: Query<(Entity, &Neighbours), Without<Alive>>) {
    for (entity, neighbours) in &dead {
        if neighbours.0 == 3 {
            commands.entity(entity).insert(Alive);
        }
    }
}

fn life(app: &mut App) {
    app.init_resource::<Grid>().add_systems(Startup, spawn_cells);
    // One count per generation: both rules must judge the same old board.
    app.add_systems(Update, (count_neighbours, apply_deaths, apply_births).chain());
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
    app.insert_resource(Seed { width: 5, height: 5, living: vec![(1, 2), (2, 2), (3, 2)] })
        .add_plugins(life);
    for generation in 1..=4 {
        app.update();
        println!("Generation {generation}:\n{}\n", draw(&mut app).join("\n"));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    /// Turns a drawing into a list of living squares.
    fn living(drawing: &[&str]) -> Vec<(i32, i32)> {
        let row = |(y, row): (usize, &&str)| {
            let alive = row.match_indices('#').map(|(x, _)| (x as i32, y as i32));
            alive.collect::<Vec<_>>()
        };
        drawing.iter().enumerate().flat_map(row).collect()
    }

    fn dish(drawing: &[&str]) -> App {
        let (width, height) = (drawing[0].len() as i32, drawing.len() as i32);
        let mut app = App::new();
        app.insert_resource(Seed { width, height, living: living(drawing) }).add_plugins(life);
        app
    }

    #[test]
    fn the_lonely_die() {
        let mut app = dish(&["#....", "...##", "....."]);
        app.update();
        let empty = [".....", ".....", "....."];
        assert_eq!(draw(&mut app), empty, "cells with 0 or 1 neighbours should die");
    }

    #[test]
    fn still_lifes_never_change() {
        let block = ["....", ".##.", ".##.", "...."];
        let beehive = ["......", "..##..", ".#..#.", "..##..", "......"];
        let (mut block_app, mut beehive_app) = (dish(&block), dish(&beehive));
        for _ in 0..3 {
            block_app.update();
            beehive_app.update();
            assert_eq!(draw(&mut block_app), block, "a block is a still life");
            assert_eq!(draw(&mut beehive_app), beehive, "a beehive is a still life");
        }
    }

    #[test]
    fn a_blinker_blinks() {
        let flat = [".....", ".....", ".###.", ".....", "....."];
        let tall = [".....", "..#..", "..#..", "..#..", "....."];
        let mut app = dish(&flat);
        for _ in 0..2 {
            app.update();
            assert_eq!(
                draw(&mut app),
                tall,
                "the ends die AND two cells are born, all judged by the same old board"
            );
            app.update();
            assert_eq!(draw(&mut app), flat, "a blinker is back after two generations");
        }
    }

    #[test]
    fn a_crowd_explodes() {
        let mut app = dish(&[".....", ".###.", ".###.", ".###.", "....."]);
        app.update();
        let ring = ["..#..", ".#.#.", "#...#", ".#.#.", "..#.."];
        assert_eq!(draw(&mut app), ring, "more than 3 neighbours is deadly, exactly 3 is a birth");
    }

    #[test]
    fn the_order_is_not_left_to_luck() {
        let mut app = dish(&["###"]);
        app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        app.update(); // Panics if a system that reads `Neighbours` is unordered with the count.
    }
}
