//! sokoban1 -- "The Warehouse on Paper"
//!
//! Congratulations, you are the new warehouse keeper! Your job is Sokoban: push every
//! crate onto a goal, never pull, and never get stuck. Over four exercises you will
//! build the whole game. Today only the floor plan has arrived, drawn in plain text:
//!
//! ```text
//! #  wall        $  crate       *  crate standing on a goal
//! @  keeper      .  goal        +  keeper standing on a goal
//! ```
//!
//! Anything else is bare floor, and bare floor needs no entity at all.
//!
//! A tile-based game does not need a 2D array of "cells". Each *thing* can be its own
//! entity with a `Pos` component, and two entities may share a `Pos`. That matters:
//! a goal has to stay put when the crate on top of it is pushed away, so `*` is not
//! some special kind of crate. It is a crate AND a goal, on the same square.
//!
//! Everything in the level is a child of one `Warehouse` entity. Despawning a parent
//! despawns its children, so a single despawn clears the whole level.
//!
//! Your mission: finish `load_level`, which turns the text into entities.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/hierarchy.rs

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

fn main() {
    App::new()
        .insert_resource(Level("#####\n#@$.#\n#####\n"))
        .add_systems(Startup, load_level)
        .add_systems(
            Update,
            |crates: Query<&Pos, With<Crate>>, goals: Query<&Pos, With<Goal>>| {
                println!("{} crate(s) for {} goal(s)", crates.iter().len(), goals.iter().len());
            },
        )
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL: &str = "\
#######
#@ $ .#
# *   #
#######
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

    fn load(level: &'static str) -> App {
        let mut app = App::new();
        app.insert_resource(Level(level)).add_systems(Startup, load_level);
        app.update();
        app
    }

    #[test]
    fn the_warehouse_matches_the_floor_plan() {
        let mut app = load(LEVEL);
        assert_board(&mut app, LEVEL, "the entities should match the floor plan");
    }

    #[test]
    fn a_shared_square_holds_two_entities() {
        let mut app = load("####\n#+*#\n####\n");
        let world = app.world_mut();
        let (left, right) = (Pos { x: 1, y: 1 }, Pos { x: 2, y: 1 });
        assert_eq!(squares::<Keeper>(world), [left], "`+` has a keeper on it");
        assert_eq!(squares::<Crate>(world), [right], "`*` has a crate on it");
        assert_eq!(squares::<Goal>(world), [left, right], "`+` and `*` both hide a goal");

        let mut both = world.query_filtered::<(), (With<Goal>, Or<(With<Keeper>, With<Crate>)>)>();
        let glued = both.iter(world).count();
        assert_eq!(glued, 0, "a goal must be its own entity, or it will move with the crate");
    }

    #[test]
    fn bare_floor_is_not_an_entity() {
        let mut app = load(LEVEL);
        let world = app.world_mut();
        let things = world.query::<&Pos>().iter(world).count();
        assert_eq!(things, 18 + 1 + 2 + 2, "18 walls, 1 keeper, 2 crates, 2 goals, no floor");
    }

    #[test]
    fn despawning_the_warehouse_clears_the_level() {
        let mut app = load(LEVEL);
        let world = app.world_mut();
        assert_eq!(squares::<Crate>(world).len(), 2, "the crates should have been delivered");
        let root = world.query_filtered::<Entity, With<Warehouse>>().single(world).unwrap();
        world.despawn(root);
        let left_behind = world.query::<&Pos>().iter(world).count();
        assert_eq!(left_behind, 0, "everything should be a child of the Warehouse");
    }
}
