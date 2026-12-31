//! life4 -- "The Glider Goes Around the World"
//!
//! Your Game of Life works! One famous citizen is still missing: the glider, five cells
//! that crawl one square diagonally every 4 generations. In our dish it would crash
//! into the wall, so the final stage removes the walls: walk off one edge and you come
//! back on the opposite one, as on the surface of a doughnut.
//!
//! The rest of the job is packaging. Other people want to use your simulation, so it
//! becomes a configurable `LifePlugin` with public system sets that they can order
//! their own systems against:
//!
//!     Count  -->  Evolve  -->  Census
//!     (count)     (deaths,     (generation and
//!                  births)      population)
//!
//! The census must report the *new* population, so it has to run after the births and
//! deaths have really been applied. Ordering the sets gives you that sync point.
//!
//! Your mission: finish the three TODOs. This is the end of Part I, so there is less
//! scaffolding than usual. Everything you need has appeared in chapters 00 to 08.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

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

/// The public stages of one generation, in this order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum LifeSystems {
    Count,
    Evolve,
    Census,
}

/// The lab report, brought up to date at the end of every generation.
#[derive(Resource, Default, Debug, PartialEq)]
struct Census {
    generation: u32,
    population: usize,
}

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
    seed: Res<Seed>,
) {
    for (cell, mut neighbours) in &mut cells {
        neighbours.0 = AROUND
            .iter()
            .map(|(dx, dy)| {
                // Unlike `%`, `rem_euclid` never returns a negative number.
                ((cell.x + dx).rem_euclid(seed.width), (cell.y + dy).rem_euclid(seed.height))
            })
            .filter_map(|square| grid.0.get(&square))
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

fn take_census(mut census: ResMut<Census>, living: Query<(), With<Alive>>) {
    census.generation += 1;
    census.population = living.iter().count();
}

struct LifePlugin {
    width: i32,
    height: i32,
    living: Vec<(i32, i32)>,
}

impl Plugin for LifePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Seed {
            width: self.width,
            height: self.height,
            living: self.living.clone(),
        })
        .init_resource::<Grid>()
        .init_resource::<Census>()
        .configure_sets(
            Update,
            (LifeSystems::Count, LifeSystems::Evolve, LifeSystems::Census).chain(),
        )
        .add_systems(Startup, spawn_cells)
        .add_systems(
            Update,
            (
                count_neighbours.in_set(LifeSystems::Count),
                // Both decide from the same `Neighbours`, so their order doesn't matter.
                (apply_deaths, apply_births).in_set(LifeSystems::Evolve),
                take_census.in_set(LifeSystems::Census),
            ),
        );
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
    let glider = vec![(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
    let mut app = App::new();
    app.add_plugins(LifePlugin { width: 8, height: 8, living: glider });
    for _ in 0..32 {
        app.update();
        println!("{:?}", app.world().resource::<Census>());
        println!("{}\n", draw(&mut app).join("\n"));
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
        app.add_plugins(LifePlugin { width, height, living: living(drawing) });
        app
    }

    fn run(app: &mut App, generations: usize) -> Vec<String> {
        (0..generations).for_each(|_| app.update());
        draw(app)
    }

    const GLIDER: [&str; 6] = [".#....", "..#...", "###...", "......", "......", "......"];

    #[test]
    fn old_friends_still_behave() {
        let block = ["....", ".##.", ".##.", "...."];
        assert_eq!(run(&mut dish(&block), 3), block, "a block is a still life");
        let flat = [".....", ".....", ".###.", ".....", "....."];
        let tall = [".....", "..#..", "..#..", "..#..", "....."];
        assert_eq!(run(&mut dish(&flat), 1), tall, "a blinker turns every generation");
        assert_eq!(run(&mut dish(&flat), 2), flat, "a blinker is back after two generations");
    }

    #[test]
    fn a_glider_moves_one_square_diagonally_in_4_generations() {
        let moved = ["......", "..#...", "...#..", ".###..", "......", "......"];
        assert_eq!(run(&mut dish(&GLIDER), 4), moved, "the glider should move right 1, down 1");
    }

    #[test]
    fn a_glider_travels_around_the_world() {
        // 6 squares at 4 generations each: over the edge and back to where it started.
        assert_eq!(run(&mut dish(&GLIDER), 24), GLIDER, "the glider should be home again");
        // On a board that isn't square, x and y must wrap at different places.
        let across_the_edge = ["#....#", "......", "......", "#....#"];
        assert_eq!(run(&mut dish(&across_the_edge), 1), across_the_edge, "a block across the corners");
    }

    #[test]
    fn the_census_reports_the_new_generation() {
        // Three cells in a corner shape become a block of four.
        let mut app = dish(&[".....", ".##..", ".#...", ".....", "....."]);
        app.update();
        let first = Census { generation: 1, population: 4 };
        assert_eq!(app.world().resource::<Census>(), &first, "a birth is missing from the census");
        app.update();
        let second = Census { generation: 2, population: 4 };
        assert_eq!(app.world().resource::<Census>(), &second);
        let mut lonely = dish(&["...", ".#.", "..."]);
        lonely.update();
        let empty = Census { generation: 1, population: 0 };
        assert_eq!(lonely.world().resource::<Census>(), &empty, "count who is really alive");
    }

    /// A stranger's system, ordered only by your public sets: (highest count, population).
    #[derive(Resource, Default)]
    struct Peek(usize, usize);

    fn peek(mut peek: ResMut<Peek>, cells: Query<&Neighbours>, living: Query<(), With<Alive>>) {
        peek.0 = cells.iter().map(|n| n.0).max().unwrap_or(0);
        peek.1 = living.iter().count();
    }

    #[test]
    fn strangers_can_hook_in_between_the_sets() {
        let mut app = App::new();
        app.init_resource::<Peek>()
            .add_systems(Update, peek.after(LifeSystems::Count).before(LifeSystems::Evolve))
            .edit_schedule(Update, |schedule| {
                // Panic if two systems that touch the same data have no order.
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            });
        let corner = living(&[".....", ".##..", ".#...", ".....", "....."]);
        app.add_plugins(LifePlugin { width: 5, height: 5, living: corner });
        app.update();
        let Peek(highest, population) = *app.world().resource::<Peek>();
        assert_eq!(highest, 3, "between Count and Evolve, the counts should be done");
        assert_eq!(population, 3, "between Count and Evolve, nobody should have changed yet");
    }

    /// Another stranger reads the report once your census stage is over.
    fn read_report(census: Res<Census>, mut peek: ResMut<Peek>) {
        *peek = Peek(census.generation as usize, census.population);
    }

    #[test]
    fn strangers_can_hook_in_after_the_census() {
        let mut app = App::new();
        app.init_resource::<Peek>()
            .add_systems(Update, read_report.after(LifeSystems::Census))
            .edit_schedule(Update, |schedule| {
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            });
        let corner = living(&[".....", ".##..", ".#...", ".....", "....."]);
        app.add_plugins(LifePlugin { width: 5, height: 5, living: corner });
        app.world_mut().schedule_scope(Update, |world, schedule| {
            if let Err(error) = schedule.initialize(world) {
                panic!("a system after `LifeSystems::Census` must run after the census has been taken: put `take_census` in that set.\n{error:?}");
            }
        });
        app.update();
        let Peek(generation, population) = *app.world().resource::<Peek>();
        assert_eq!((generation, population), (1, 4), "after Census, the report should be ready");
    }

    #[test]
    fn the_three_sets_run_in_order() {
        let mut app = dish(&["...", ".#.", "..."]);
        app.init_resource::<Peek>().add_systems(
            Update,
            (
                (|mut p: ResMut<Peek>| p.0 = p.0 * 10 + 3).in_set(LifeSystems::Census),
                (|mut p: ResMut<Peek>| p.0 = p.0 * 10 + 2).in_set(LifeSystems::Evolve),
                (|mut p: ResMut<Peek>| p.0 = p.0 * 10 + 1).in_set(LifeSystems::Count),
            ),
        );
        app.edit_schedule(Update, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
        app.world_mut().schedule_scope(Update, |world, schedule| {
            if let Err(error) = schedule.initialize(world) {
                panic!("order the `LifeSystems` sets themselves (Count, Evolve, Census), so that anything put in them is ordered too.\n{error:?}");
            }
        });
        app.update();
        assert_eq!(app.world().resource::<Peek>().0, 123, "the order is Count, Evolve, Census");
    }

    #[test]
    fn strangers_can_freeze_the_evolve_stage() {
        let corner = [".....", ".##..", ".#...", ".....", "....."];
        let mut app = dish(&corner);
        app.configure_sets(Update, LifeSystems::Evolve.run_if(|| false));
        app.update();
        assert_eq!(
            draw(&mut app),
            corner,
            "with `LifeSystems::Evolve` switched off, nobody may be born or die: are both rules in that set?"
        );
    }
}
