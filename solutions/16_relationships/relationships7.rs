//! relationships7 -- "The King Is Dead"
//!
//! Long live the... wait, where did everybody go? When the old king died, all of
//! his vassals dropped dead on the spot. His decrees, on the other hand, are
//! still pinned to every door, signed by nobody.
//!
//! What happens to the *sources* when their *target* is despawned? You decide,
//! per relationship:
//!
//! * By default the sources survive. Bevy removes their relationship component,
//!   so nothing is left pointing at an entity that is gone.
//! * With `linked_spawn` the sources are despawned along with the target:
//!
//! ```ignore
//! #[relationship_target(relationship = PartOf, linked_spawn)]
//! struct Parts(Vec<Entity>);
//! ```
//!
//! `Children` uses `linked_spawn`, and that is the whole secret behind the fall of
//! Highkeep. A good question to ask: does the source make sense *without* its
//! target? It only works in one direction. Despawning a source never harms the
//! target, which just has one entry less in its list.
//!
//! Your mission: when a ruler dies, the vassals live on without a liege, and the
//! ruler's decrees disappear.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/relationship/trait.RelationshipTarget.html

use bevy::prelude::*;

/// On a vassal: the ruler that he or she serves.
#[derive(Component)]
#[relationship(relationship_target = Vassals)]
struct SwornTo(Entity);

/// On a decree: the ruler who signed it.
#[derive(Component)]
#[relationship(relationship_target = Decrees)]
struct SignedBy(Entity);

// A knight without a liege is still a knight.
#[derive(Component)]
#[relationship_target(relationship = SwornTo)]
struct Vassals(Vec<Entity>);

// A decree without a ruler is waste paper.
#[derive(Component)]
#[relationship_target(relationship = SignedBy, linked_spawn)]
struct Decrees(Vec<Entity>);

fn main() {
    let mut world = World::new();
    let king = world
        .spawn((
            Name::new("Old King"),
            related!(Vassals[Name::new("Sir Osric"), Name::new("Dame Isolde")]),
            related!(Decrees[Name::new("Decree: no whistling")]),
        ))
        .id();
    world.despawn(king);

    println!("After the funeral, the kingdom contains:");
    let mut names = world.query::<&Name>();
    for name in names.iter(&world) {
        println!("  - {name}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vassals_outlive_their_ruler() {
        let mut world = World::new();
        let king = world.spawn_empty().id();
        let osric = world.spawn(SwornTo(king)).id();
        let squire = world.spawn(SwornTo(osric)).id();
        world.despawn(king);

        assert!(world.get_entity(osric).is_ok(), "Sir Osric died along with the king");
        assert!(
            world.get::<SwornTo>(osric).is_none(),
            "Sir Osric is still sworn to a king who no longer exists"
        );
        let liege = world.get::<SwornTo>(squire).map(|sworn_to| sworn_to.0);
        assert_eq!(liege, Some(osric), "the squire's own oath is not affected");
    }

    #[test]
    fn decrees_vanish_with_their_ruler() {
        let mut world = World::new();
        let king = world.spawn_empty().id();
        let queen = world.spawn_empty().id();
        let no_whistling = world.spawn(SignedBy(king)).id();
        let free_cake = world.spawn(SignedBy(queen)).id();
        world.despawn(king);

        assert!(
            world.get_entity(no_whistling).is_err(),
            "the king is gone, but his decree is still pinned to the door"
        );
        assert!(world.get_entity(free_cake).is_ok(), "the queen's decree still stands");
    }

    #[test]
    fn tearing_up_a_decree_does_not_harm_the_ruler() {
        let mut world = World::new();
        let king = world.spawn_empty().id();
        let decree = world.spawn(SignedBy(king)).id();
        let other = world.spawn(SignedBy(king)).id();
        world.despawn(decree);

        assert!(world.get_entity(king).is_ok(), "the king died of a paper cut");
        let decrees = world.get::<Decrees>(king).expect("one decree is left");
        assert!(decrees.iter().eq([other]), "only the other decree should be listed");
    }
}
