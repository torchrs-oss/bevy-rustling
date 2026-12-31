//! relationships2 -- "A Knight Changes Households"
//!
//! Sir Osric is leaving Highkeep for Lowmoor. The scribe did the paperwork, and
//! now Lowmoor castle is standing inside Sir Osric. Meanwhile Sir Vane was merely
//! banished, yet nobody can find any trace that he ever existed.
//!
//! The two halves of a hierarchy are not equals:
//!
//! * `ChildOf(parent)` lives on the *child*. It is the source of truth.
//! * `Children` lives on the *parent*. Bevy keeps it in sync for you.
//!
//! So you only ever edit the child's side, with ordinary component commands:
//!
//! ```ignore
//! commands.entity(child).insert(ChildOf(parent)); // join, or move to a new parent
//! commands.entity(child).remove::<ChildOf>();     // leave, and have no parent
//! ```
//!
//! An entity has at most one `ChildOf`, so inserting a new one replaces the old
//! one, and *both* parents get their `Children` updated. When the last child
//! leaves, the parent's `Children` component is removed altogether.
//! (`commands.entity(parent).add_child(child)` does the same from the other end.)
//!
//! Your mission: fix both scribes.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/hierarchy/struct.ChildOf.html

use bevy::prelude::*;

/// An order for a knight: move to the household of this castle.
#[derive(Component)]
struct MoveTo(Entity);

/// An order for a knight: leave your household and wander the land.
#[derive(Component)]
struct Banished;

fn move_households(mut commands: Commands, orders: Query<(Entity, &MoveTo)>) {
    for (knight, order) in &orders {
        let castle = order.0;
        // Read it aloud: "the knight is a child of the castle". The old
        // `ChildOf` is replaced and both `Children` lists are updated.
        commands.entity(knight).insert(ChildOf(castle));
        commands.entity(knight).remove::<MoveTo>();
    }
}

fn banish(mut commands: Commands, banished: Query<Entity, (With<Banished>, With<ChildOf>)>) {
    for knight in &banished {
        // Only the link goes away. The knight himself is untouched.
        commands.entity(knight).remove::<ChildOf>();
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, (move_households, banish));

    let world = app.world_mut();
    let lowmoor = world.spawn(Name::new("Lowmoor")).id();
    let highkeep = world.spawn(Name::new("Highkeep")).id();
    world.spawn((Name::new("Sir Osric"), ChildOf(highkeep), MoveTo(lowmoor)));
    world.spawn((Name::new("Sir Vane"), ChildOf(highkeep), Banished));
    app.update();

    let world = app.world();
    println!("Highkeep houses {:?}", world.get::<Children>(highkeep));
    println!("Lowmoor houses {:?}", world.get::<Children>(lowmoor));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn household(app: &App, castle: Entity) -> Vec<Entity> {
        let children = app.world().get::<Children>(castle);
        children.map(|children| children.to_vec()).unwrap_or_default()
    }

    #[test]
    fn a_moving_knight_leaves_one_castle_and_joins_the_other() {
        let mut app = App::new();
        app.add_systems(Update, move_households);
        let world = app.world_mut();
        let highkeep = world.spawn_empty().id();
        let lowmoor = world.spawn_empty().id();
        let cook = world.spawn(ChildOf(highkeep)).id();
        let osric = world.spawn((ChildOf(highkeep), MoveTo(lowmoor))).id();
        app.update();

        assert!(
            app.world().get::<ChildOf>(lowmoor).is_none(),
            "Lowmoor castle has become a child of somebody"
        );
        let home = app.world().get::<ChildOf>(osric).map(ChildOf::parent);
        assert_eq!(home, Some(lowmoor), "Sir Osric should be a child of Lowmoor");
        assert_eq!(household(&app, lowmoor), [osric], "the household of Lowmoor");
        assert_eq!(household(&app, highkeep), [cook], "only the cook stays in Highkeep");
    }

    #[test]
    fn a_banished_knight_is_homeless_but_alive() {
        let mut app = App::new();
        app.add_systems(Update, banish);
        let world = app.world_mut();
        let highkeep = world.spawn_empty().id();
        let vane = world.spawn((ChildOf(highkeep), Banished)).id();
        let horse = world.spawn(ChildOf(vane)).id();
        app.update();

        let world = app.world();
        assert!(world.get_entity(vane).is_ok(), "Sir Vane was banished, not executed");
        assert!(world.get::<ChildOf>(vane).is_none(), "Sir Vane still has a household");
        assert!(
            world.get::<Children>(highkeep).is_none(),
            "the last child left, so Highkeep should have no `Children` component"
        );
        assert_eq!(household(&app, vane), [horse], "Sir Vane may keep his horse");
    }
}
