//! system_params3 -- "The To-Do Pouch"
//!
//! One pouch on the belt is for tools that need care. Three systems must agree on
//! what belongs in there. If each repeats the filter, sooner or later one of them
//! gets it wrong, so the rule deserves a name. That is `#[derive(QueryFilter)]`:
//!
//! ```ignore
//! #[derive(QueryFilter)]
//! struct Edible {
//!     _food: With<Food>,
//!     _fresh: Without<Mould>,
//! }
//!
//! fn cook(ingredients: Query<&Name, Edible>) { .. }
//! ```
//!
//! An entity has to pass *all* fields, exactly like a filter tuple. For "at least
//! one of these" a field can be an `Or<(..)>`. Nobody ever reads the fields, so it
//! is customary to start their names with an underscore.
//!
//! Your mission: write the rule once, in `NeedsCare`. A tool needs care if it is
//! rusty or loose (or both), but not while it is lent to a neighbour.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/query/trait.QueryFilter.html

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;

#[derive(Component)]
struct Tool;

#[derive(Component)]
struct Rusty;

/// The handle is loose.
#[derive(Component)]
struct Loose;

/// A neighbour has it.
#[derive(Component)]
struct Lent;

#[derive(Resource, Default)]
struct Chores(usize);

#[derive(QueryFilter)]
struct NeedsCare {
    _tool: With<Tool>,
    _here: Without<Lent>,
    _problem: Or<(With<Rusty>, With<Loose>)>,
}

fn count_chores(todo: Query<(), NeedsCare>, mut chores: ResMut<Chores>) {
    chores.0 = todo.iter().count();
}

fn repair(todo: Query<Entity, NeedsCare>, mut commands: Commands) {
    for tool in &todo {
        commands.entity(tool).remove::<(Rusty, Loose)>();
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Chores>()
        .add_systems(Update, (count_chores, repair).chain());
    app.world_mut().spawn((Tool, Rusty));
    app.world_mut().spawn((Tool, Loose, Lent));
    app.world_mut().spawn(Tool);
    app.update();
    println!("chores today: {}", app.world().resource::<Chores>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Does an entity with these components pass the filter?
    fn needs_care(components: impl Bundle) -> bool {
        let mut world = World::new();
        let entity = world.spawn(components).id();
        let mut todo = world.query_filtered::<Entity, NeedsCare>();
        todo.get(&world, entity).is_ok()
    }

    #[test]
    fn one_problem_is_enough() {
        assert!(needs_care((Tool, Rusty)), "a rusty tool needs care");
        assert!(needs_care((Tool, Loose)), "a loose tool needs care");
        assert!(needs_care((Tool, Rusty, Loose)), "a rusty, loose tool needs care");
    }

    #[test]
    fn good_tools_are_left_alone() {
        assert!(!needs_care(Tool), "there is nothing wrong with this tool");
    }

    #[test]
    fn lent_tools_have_to_wait() {
        assert!(!needs_care((Tool, Rusty, Lent)), "the rusty tool is at the neighbour's");
        assert!(!needs_care((Tool, Loose, Lent)), "the loose tool is at the neighbour's");
    }

    #[test]
    fn only_tools_go_in_the_pouch() {
        assert!(!needs_care(Rusty), "a rusty gate is not a tool");
        assert!(!needs_care((Loose, Rusty)), "a loose, rusty gate is not a tool");
    }

    #[test]
    fn the_systems_follow_the_rule() {
        let mut app = App::new();
        app.init_resource::<Chores>()
            .add_systems(Update, (count_chores, repair).chain());
        let hammer = app.world_mut().spawn((Tool, Loose)).id();
        let rake = app.world_mut().spawn((Tool, Rusty, Lent)).id();
        app.update();
        assert_eq!(app.world().resource::<Chores>().0, 1, "only the hammer is a chore");
        assert!(!app.world().entity(hammer).contains::<Loose>(), "the hammer is still loose");
        assert!(app.world().entity(rake).contains::<Rusty>(), "Pip cannot repair a lent rake");

        app.world_mut().entity_mut(rake).remove::<Lent>();
        app.update();
        app.update();
        assert!(!app.world().entity(rake).contains::<Rusty>(), "the rake is back: repair it");
        assert_eq!(app.world().resource::<Chores>().0, 0, "all chores are done");
    }
}
