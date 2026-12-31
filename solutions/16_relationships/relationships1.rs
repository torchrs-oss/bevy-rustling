//! relationships1 -- "A Castle Is More Than a Pile of Rooms"
//!
//! The royal architect has delivered Highkeep: a castle, a keep, a throne, some
//! stables and four guards. They were all dropped in the same field, and nothing
//! knows that it is *inside* anything else.
//!
//! Entities can form a tree. A parent lists its children in a `Children`
//! component, and each child points back with `ChildOf(parent)`. You rarely write
//! either one by hand when spawning, because there are two helpers:
//!
//! ```ignore
//! // 1. `children![...]` goes in the spawn tuple. Each item is one child: a
//! //    component or a tuple of them. A child can have `children![...]` too.
//! commands.spawn((Name::new("Chest"), children![Name::new("Coin"), Name::new("Ruby")]));
//!
//! // 2. `with_children` takes a closure, so you can use loops and `if`s.
//! commands.spawn(Name::new("Quiver")).with_children(|quiver| {
//!     for _ in 0..12 {
//!         quiver.spawn(Name::new("Arrow"));
//!     }
//! });
//! ```
//!
//! Your mission: put everything in its place.
//!
//! ```text
//! Highkeep
//! |-- Keep
//! |   `-- Throne
//! |-- Stables
//! `-- Guard 1, Guard 2, Guard 3, Guard 4
//! ```
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/hierarchy.rs

use bevy::prelude::*;

#[derive(Component)]
struct Castle;

fn build_castle(mut commands: Commands) {
    commands
        .spawn((
            Castle,
            Name::new("Highkeep"),
            // A fixed layout reads best as a nested `children!`.
            children![
                (Name::new("Keep"), children![Name::new("Throne")]),
                Name::new("Stables"),
            ],
        ))
        // A loop needs the closure form. These children join the ones above.
        .with_children(|castle| {
            for number in 1..=4 {
                castle.spawn(Name::new(format!("Guard {number}")));
            }
        });
}

fn tour(castle: Single<(&Name, &Children), With<Castle>>, names: Query<&Name>) {
    let (castle_name, children) = *castle;
    println!("Welcome to {castle_name}! Inside you will find:");
    // `Children` can be iterated like a list of `Entity`.
    for name in names.iter_many(children).flatten() {
        println!("  - {name}");
    }
}

fn main() {
    App::new()
        .add_systems(Startup, build_castle)
        .add_systems(Update, tour)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Returns (name, name of the parent) for every named entity, sorted by name.
    fn floor_plan() -> Vec<(String, Option<String>)> {
        let mut app = App::new();
        app.add_systems(Startup, build_castle);
        app.update();

        let world = app.world_mut();
        let mut query = world.query::<(&Name, Option<&ChildOf>)>();
        let mut plan: Vec<_> = query
            .iter(world)
            .map(|(name, child_of)| {
                let parent = child_of.map(|child_of| {
                    let parent = world.get::<Name>(child_of.parent());
                    parent.expect("every parent has a Name").to_string()
                });
                (name.to_string(), parent)
            })
            .collect();
        plan.sort();
        plan
    }

    fn parent_of(plan: &[(String, Option<String>)], name: &str) -> Option<String> {
        let mut rows = plan.iter().filter(|(row, _)| row == name);
        let row = rows.next().unwrap_or_else(|| panic!("there is no `{name}`"));
        assert!(rows.next().is_none(), "there should be only one `{name}`");
        row.1.clone()
    }

    #[test]
    fn the_rooms_are_inside_the_castle() {
        let plan = floor_plan();
        let highkeep = Some("Highkeep".to_string());
        assert_eq!(parent_of(&plan, "Highkeep"), None, "Highkeep stands on its own");
        assert_eq!(parent_of(&plan, "Keep"), highkeep, "parent of the Keep");
        assert_eq!(parent_of(&plan, "Stables"), highkeep, "parent of the Stables");
        assert_eq!(
            parent_of(&plan, "Throne"),
            Some("Keep".to_string()),
            "the Throne should be inside the Keep"
        );
    }

    #[test]
    fn four_guards_defend_the_castle() {
        let plan = floor_plan();
        for number in 1..=4 {
            assert_eq!(
                parent_of(&plan, &format!("Guard {number}")),
                Some("Highkeep".to_string()),
                "Guard {number} should be a child of Highkeep"
            );
        }
        assert_eq!(plan.len(), 8, "a castle, three rooms and things, four guards");
    }
}
