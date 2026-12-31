//! relationships3 -- "The Fall of Highkeep"
//!
//! The siege is lost and Highkeep is about to burn. The royal family has a secret
//! tunnel for exactly this occasion. Sadly, nobody told them when to use it.
//!
//! Despawning a parent despawns its children too, and *their* children, all the
//! way down. That is usually what you want: remove a tank and its turret and
//! barrel go with it, with no cleanup code.
//!
//! When something should outlive its parent, cut the link first. Only entities
//! that are still in the tree at the moment of the despawn are taken along:
//!
//! ```text
//! Highkeep  <- despawned             Queen   <- detached first, so she lives...
//! |-- Guard      <- goes too         `-- Crown   <- ...and so does what she carries
//! |   `-- Sword  <- goes too
//! ```
//!
//! Commands are applied in the order you queue them.
//!
//! Your mission: when a `Doomed` castle falls, every `Royal` who is a direct child
//! of the castle escapes, with no parent. Everything else is lost.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/hierarchy/struct.Children.html

use bevy::prelude::*;

#[derive(Component)]
struct Doomed;

#[derive(Component)]
struct Royal;

fn fall(
    mut commands: Commands,
    castles: Query<(Entity, &Children), With<Doomed>>,
    royals: Query<(), With<Royal>>,
) {
    for (castle, children) in &castles {
        // Detach the royals first: the despawn below follows the links that
        // exist when it is applied.
        for &child in children {
            if royals.contains(child) {
                commands.entity(child).remove::<ChildOf>();
            }
        }
        commands.entity(castle).despawn();
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, fall);
    app.world_mut().spawn((
        Name::new("Highkeep"),
        Doomed,
        children![
            (Name::new("Queen"), Royal, children![Name::new("Crown")]),
            (Name::new("Guard"), children![Name::new("Sword")]),
        ],
    ));
    app.update();

    println!("Seen leaving the tunnel:");
    let mut names = app.world_mut().query::<&Name>();
    for name in names.iter(app.world()) {
        println!("  - {name}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn royals_escape_and_the_rest_is_lost() {
        let mut app = App::new();
        app.add_systems(Update, fall);
        let world = app.world_mut();
        let castle = world.spawn(Doomed).id();
        let guard = world.spawn(ChildOf(castle)).id();
        let queen = world.spawn((Royal, ChildOf(castle))).id();
        let sword = world.spawn(ChildOf(guard)).id();
        let crown = world.spawn(ChildOf(queen)).id();
        let prince = world.spawn((Royal, ChildOf(castle))).id();
        let page = world.spawn((Royal, ChildOf(guard))).id();
        app.update();

        let world = app.world();
        let alive = |entity: Entity| world.get_entity(entity).is_ok();
        assert!(alive(queen), "the queen went down with the castle");
        assert!(alive(prince), "the prince went down with the castle");
        assert!(alive(crown), "the queen escaped without her crown");
        assert!(world.get::<ChildOf>(queen).is_none(), "the queen has no castle now");
        assert!(world.get::<ChildOf>(prince).is_none(), "the prince has no castle now");
        assert_eq!(
            world.get::<ChildOf>(crown).map(ChildOf::parent),
            Some(queen),
            "the queen should still be wearing the crown"
        );

        assert!(!alive(castle), "the castle should have fallen");
        assert!(!alive(guard), "the guard should have been lost with the castle");
        assert!(!alive(sword), "the guard's sword should have been lost too");
        assert!(!alive(page), "only royals who are direct children of the castle escape");
    }

    #[test]
    fn other_castles_are_left_in_peace() {
        let mut app = App::new();
        app.add_systems(Update, fall);
        let world = app.world_mut();
        world.spawn((Doomed, children![Royal]));
        let lowmoor = world.spawn_empty().id();
        let king = world.spawn((Royal, ChildOf(lowmoor))).id();
        app.update();

        let home = app.world().get::<ChildOf>(king).map(ChildOf::parent);
        assert_eq!(home, Some(lowmoor), "Lowmoor is not doomed, so its king stays home");
    }
}
