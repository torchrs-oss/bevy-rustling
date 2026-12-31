//! observers7 -- "Layers of Armour"
//!
//! A knight stumbles into a swinging blade. The blade hits whatever is outermost:
//! first the cloak, then the breastplate under it, and only then the knight. Each
//! layer absorbs some of the damage. Right now, the blow lands on the cloak and is
//! never heard of again: our knight is immortal.
//!
//! The layers are linked with `ChildOf(parent)`, a component that makes an entity
//! the child of another. (Chapter 16 is all about it.) Here: cloak -> plate -> knight.
//!
//! An `EntityEvent` can *propagate*: after the observers of its target have run, it
//! is triggered again on the target's parent, then on the parent's parent, and so
//! on. You switch this on with an attribute:
//!
//! ```ignore
//! #[derive(EntityEvent)]
//! #[entity_event(propagate, auto_propagate)]
//! struct Shout { entity: Entity, volume: u32 }
//! ```
//!
//! While it travels, `shout.entity` is always the *current* stop. All stops share
//! one event value, so with `mut shout: On<Shout>` an observer can change a field
//! for those further up, or end the journey with `shout.propagate(false)`.
//!
//! Your mission:
//! 1. Let `Strike` travel from child to parent.
//! 2. In `absorb`, lower the damage by the layer's `Armour`. If nothing is left,
//!    stop the strike: the knight should not feel it at all.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observer_propagation.rs

use bevy::prelude::*;

#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
struct Strike {
    entity: Entity,
    damage: u32,
}

/// How much damage this layer absorbs.
#[derive(Component)]
struct Armour(u32);

#[derive(Component, Debug, PartialEq)]
struct Knight {
    health: u32,
    strikes_felt: u32,
}

fn absorb(mut strike: On<Strike>, layers: Query<&Armour>) {
    let armour = layers.get(strike.entity).unwrap();
    // The next stop sees the lowered damage.
    strike.damage = strike.damage.saturating_sub(armour.0);
    if strike.damage == 0 {
        strike.propagate(false);
    }
}

/// Runs when a strike reaches the knight.
fn feel_pain(strike: On<Strike>, mut knights: Query<&mut Knight>) {
    let mut knight = knights.get_mut(strike.entity).unwrap();
    knight.health = knight.health.saturating_sub(strike.damage);
    knight.strikes_felt += 1;
}

/// Spawns the knight and returns `[knight, plate, cloak]`.
fn dress_knight(mut commands: Commands) -> [Entity; 3] {
    let knight = commands
        .spawn(Knight { health: 100, strikes_felt: 0 })
        .observe(feel_pain)
        .id();
    let plate = commands.spawn((Armour(20), ChildOf(knight))).observe(absorb).id();
    let cloak = commands.spawn((Armour(3), ChildOf(plate))).observe(absorb).id();
    [knight, plate, cloak]
}

fn main() {
    use bevy::ecs::system::RunSystemOnce;
    let mut world = World::new();
    let [knight, _, cloak] = world.run_system_once(dress_knight).unwrap();
    world.trigger(Strike { entity: cloak, damage: 30 });
    println!("{:?}", world.get::<Knight>(knight).unwrap());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// Strikes one layer (0: knight, 1: plate, 2: cloak) and returns (health, strikes felt).
    fn strike(layer: usize, damage: u32) -> (u32, u32) {
        let mut world = World::new();
        let layers = world.run_system_once(dress_knight).unwrap();
        world.trigger(Strike { entity: layers[layer], damage });
        let knight = world.get::<Knight>(layers[0]).unwrap();
        (knight.health, knight.strikes_felt)
    }

    #[test]
    fn an_unprotected_knight_takes_everything() {
        assert_eq!(strike(0, 30), (70, 1), "a direct hit of 30 costs 30 health");
    }

    #[test]
    fn a_strike_travels_through_all_layers() {
        let (health, felt) = strike(2, 30);
        assert_eq!(felt, 1, "a strike of 30 on the cloak should reach the knight once");
        assert_eq!(health, 93, "the cloak absorbs 3 and the plate 20, so 7 damage is left");
    }

    #[test]
    fn a_strike_on_the_plate_skips_the_cloak() {
        let (health, felt) = strike(1, 30);
        assert_eq!(felt, 1, "a strike of 30 on the plate should reach the knight once");
        assert_eq!(health, 90, "only the plate absorbs damage here, so 10 is left");
    }

    #[test]
    fn an_absorbed_strike_is_never_felt() {
        for (layer, damage) in [(2, 2), (2, 3), (2, 23), (1, 20)] {
            assert_eq!(
                strike(layer, damage),
                (100, 0),
                "layer {layer} was struck for {damage}: it should stop before the knight"
            );
        }
    }
}
