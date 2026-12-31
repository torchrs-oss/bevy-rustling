//! relationships5 -- "The Oath of Fealty"
//!
//! Where a knight *lives* and whom he *serves* are different questions. Sir Osric
//! sleeps in Lowmoor but is sworn to the Duke. `ChildOf` is already busy with the
//! first question, so the oath needs a relationship of its own.
//!
//! A relationship is a pair of components that name each other:
//!
//! ```ignore
//! #[derive(Component)]
//! #[relationship(relationship_target = Passengers)]
//! struct Aboard(Entity);         // on the source: the truth, which you edit
//!
//! #[derive(Component)]
//! #[relationship_target(relationship = Aboard)]
//! struct Passengers(Vec<Entity>); // on the target: Bevy maintains it
//! ```
//!
//! With those attributes in place, inserting `Aboard(ship)` on a sailor makes
//! `Passengers` appear on the ship at once. `ChildOf` and `Children` are defined in
//! just this way, and everything you know about them carries over: replace the
//! source to change target, remove it to leave. The `Vec` field must be private,
//! so that other modules cannot tamper with the list.
//!
//! Below, `SwornTo` and `Vassals` are two ordinary components that have never
//! heard of each other.
//!
//! Your mission: turn them into a relationship. No systems needed!
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs

use bevy::prelude::*;

// The source of truth: at most one liege per knight.
#[derive(Component)]
#[relationship(relationship_target = Vassals)]
struct SwornTo(Entity);

// The mirror image, kept up to date by Bevy.
#[derive(Component)]
#[relationship_target(relationship = SwornTo)]
struct Vassals(Vec<Entity>);

impl Vassals {
    /// Read-only access to the list.
    fn list(&self) -> &[Entity] {
        &self.0
    }
}

fn main() {
    let mut world = World::new();
    let duke = world.spawn(Name::new("Duke")).id();
    let lowmoor = world.spawn(Name::new("Lowmoor")).id();
    world.spawn((Name::new("Sir Osric"), ChildOf(lowmoor), SwornTo(duke)));
    world.spawn((Name::new("Dame Isolde"), SwornTo(duke)));

    match world.get::<Vassals>(duke) {
        Some(vassals) => println!("The Duke has {} vassals.", vassals.list().len()),
        None => println!("Nobody has told the Duke about any oaths."),
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn vassals(world: &World, liege: Entity) -> Vec<Entity> {
        let vassals = world.get::<Vassals>(liege);
        vassals.map(|vassals| vassals.list().to_vec()).unwrap_or_default()
    }

    #[test]
    fn swearing_an_oath_makes_you_a_vassal() {
        let mut world = World::new();
        let duke = world.spawn_empty().id();
        let osric = world.spawn(SwornTo(duke)).id();
        let isolde = world.spawn(SwornTo(duke)).id();
        assert_eq!(
            vassals(&world, duke),
            [osric, isolde],
            "two knights swore an oath, so the duke's `Vassals` should list them"
        );
    }

    #[test]
    fn oaths_can_be_changed_and_broken() {
        let mut world = World::new();
        let duke = world.spawn_empty().id();
        let duchess = world.spawn_empty().id();
        let osric = world.spawn(SwornTo(duke)).id();
        let isolde = world.spawn(SwornTo(duke)).id();

        world.entity_mut(osric).insert(SwornTo(duchess));
        assert_eq!(vassals(&world, duke), [isolde], "Osric left the duke");
        assert_eq!(vassals(&world, duchess), [osric], "Osric joined the duchess");

        world.entity_mut(isolde).remove::<SwornTo>();
        assert!(vassals(&world, duke).is_empty(), "Isolde broke her oath");
    }

    #[test]
    fn home_and_oath_are_independent() {
        let mut world = World::new();
        let duke = world.spawn_empty().id();
        let lowmoor = world.spawn_empty().id();
        let osric = world.spawn((ChildOf(lowmoor), SwornTo(duke))).id();

        assert_eq!(vassals(&world, duke), [osric], "Osric serves the duke");
        assert!(vassals(&world, lowmoor).is_empty(), "nobody is sworn to a building");
        assert_eq!(world.get::<Children>(lowmoor).unwrap().to_vec(), [osric]);
        assert!(world.get::<Children>(duke).is_none(), "Osric does not live in the duke");
    }
}
