//! observers8 -- "Chain Reaction"
//!
//! The end of the corridor is blocked by a vault door. Between you and it stand
//! some powder kegs, each with a fuse. You have one match.
//!
//! This puzzle needs the whole chapter: events, targets, lifecycle events and
//! propagation. The new trick is that observers can trigger further events. The
//! rules of the powder room:
//!
//! 1. A fuse is a child of its keg. Lighting the fuse (`Ignite`) ignites the keg.
//! 2. An ignited keg is despawned, and causes a `Blast` with the keg's `at` and
//!    `power`. Igniting anything that is not a keg causes nothing.
//! 3. A blast reaches everything at a distance of `power` or less. Every keg in
//!    reach is ignited, every door in reach gets the `Broken` component.
//! 4. `KegsLost` counts the kegs that are gone, however they went (even if a rat
//!    drags one away without a bang).
//!
//! Beware: a blast also reaches the spot it came from. If a keg is still standing
//! there when its own blast goes off, it ignites again, and again, and... Commands
//! are applied in the order you queue them, together with everything they trigger.
//! And two blasts may reach the same keg: the second finds it already gone, so do
//! not `unwrap` your queries.
//!
//! Your mission: write the observers and register them in `powder_room`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs

use bevy::prelude::*;

#[derive(Component)]
struct Keg {
    at: i32,
    power: i32,
}

/// Sits on a child entity of a keg.
#[derive(Component)]
struct Fuse;

#[derive(Component)]
struct Door {
    at: i32,
}

/// Put this on a door that was hit by a blast.
#[derive(Component)]
struct Broken;

#[derive(Resource, Default)]
struct KegsLost(u32);

/// Fire touches `entity`.
#[derive(EntityEvent)]
#[entity_event(propagate, auto_propagate)]
struct Ignite {
    entity: Entity,
}

/// An explosion somewhere in the corridor.
#[derive(Event)]
struct Blast {
    at: i32,
    power: i32,
}

fn explode(fire: On<Ignite>, kegs: Query<&Keg>, mut commands: Commands) {
    // A fuse, or a keg that another blast already took care of.
    let Ok(keg) = kegs.get(fire.entity) else {
        return;
    };
    // Order matters: the keg has to be gone before its own blast goes off.
    commands.entity(fire.entity).despawn();
    commands.trigger(Blast { at: keg.at, power: keg.power });
}

fn spread_blast(
    blast: On<Blast>,
    kegs: Query<(Entity, &Keg)>,
    doors: Query<(Entity, &Door)>,
    mut commands: Commands,
) {
    for (entity, keg) in &kegs {
        if (keg.at - blast.at).abs() <= blast.power {
            commands.trigger(Ignite { entity });
        }
    }
    for (entity, door) in &doors {
        if (door.at - blast.at).abs() <= blast.power {
            commands.entity(entity).insert(Broken);
        }
    }
}

fn count_lost(_: On<Remove<Keg>>, mut lost: ResMut<KegsLost>) {
    lost.0 += 1;
}

fn powder_room(app: &mut App) {
    app.init_resource::<KegsLost>()
        .add_observer(explode)
        .add_observer(spread_blast)
        .add_observer(count_lost);
}

/// Spawns a keg with a fuse, and returns the fuse.
fn spawn_keg(world: &mut World, at: i32, power: i32) -> Entity {
    let keg = world.spawn(Keg { at, power }).id();
    world.spawn((Fuse, ChildOf(keg))).id()
}

fn main() {
    let mut app = App::new();
    app.add_plugins(powder_room);
    let world = app.world_mut();
    let fuse = spawn_keg(world, 0, 2);
    spawn_keg(world, 2, 3);
    let door = world.spawn(Door { at: 5 }).id();
    world.trigger(Ignite { entity: fuse });
    world.flush();
    println!("Kegs lost: {}", world.resource::<KegsLost>().0);
    println!("Is the door broken? {}", world.get::<Broken>(door).is_some());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Counts blasts, to notice kegs that explode twice.
    #[derive(Resource, Default)]
    struct Blasts(u32);

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(powder_room).init_resource::<Blasts>();
        app.add_observer(|_: On<Blast>, mut blasts: ResMut<Blasts>| {
            blasts.0 += 1;
            assert!(blasts.0 < 50, "the explosions never end: a keg keeps igniting itself");
        });
        app
    }

    /// Ignites `entity`, waits for the dust to settle, returns where kegs still stand.
    fn ignite(app: &mut App, entity: Entity) -> Vec<i32> {
        let world = app.world_mut();
        world.trigger(Ignite { entity });
        world.flush();
        let mut kegs = world.query::<&Keg>();
        let mut left: Vec<i32> = kegs.iter(world).map(|keg| keg.at).collect();
        left.sort();
        left
    }

    #[test]
    fn rule_1_and_2_a_lit_fuse_blows_up_its_keg() {
        let mut app = build();
        let fuse = spawn_keg(app.world_mut(), 0, 1);
        spawn_keg(app.world_mut(), 10, 1);
        assert_eq!(ignite(&mut app, fuse), [10], "only the keg at 0 should explode");
        assert_eq!(app.world().resource::<Blasts>().0, 1, "one keg makes one blast");
    }

    #[test]
    fn rule_2_only_kegs_explode() {
        let mut app = build();
        let door = app.world_mut().spawn(Door { at: 0 }).id();
        ignite(&mut app, door);
        assert_eq!(app.world().resource::<Blasts>().0, 0, "a burning door is not a keg");
    }

    #[test]
    fn rule_3_kegs_in_reach_explode_exactly_once() {
        let mut app = build();
        let fuse = spawn_keg(app.world_mut(), 0, 2);
        // 1 and 2 are both in reach of 0 and of each other. 6 is just out of reach.
        for (at, power) in [(1, 2), (2, 3), (5, 0), (6, 9)] {
            spawn_keg(app.world_mut(), at, power);
        }
        assert_eq!(
            ignite(&mut app, fuse),
            [6],
            "the kegs at 0, 1, 2 and 5 should explode, the one at 6 is out of reach"
        );
        assert_eq!(app.world().resource::<Blasts>().0, 4, "four kegs make four blasts");
    }

    #[test]
    fn rule_3_only_doors_in_reach_break() {
        let mut app = build();
        let fuse = spawn_keg(app.world_mut(), 0, 2);
        spawn_keg(app.world_mut(), 2, 3);
        let [near, far] = [5, 6].map(|at| app.world_mut().spawn(Door { at }).id());
        ignite(&mut app, fuse);
        assert!(app.world().get::<Broken>(near).is_some(), "the door at 5 should be broken");
        assert!(app.world().get::<Broken>(far).is_none(), "the door at 6 is out of reach");
    }

    #[test]
    fn rule_4_every_lost_keg_is_counted() {
        let mut app = build();
        let fuse = spawn_keg(app.world_mut(), 0, 2);
        spawn_keg(app.world_mut(), 2, 1);
        let stolen = app.world_mut().spawn(Keg { at: 50, power: 1 }).id();
        app.world_mut().despawn(stolen);
        assert_eq!(app.world().resource::<KegsLost>().0, 1, "a rat dragged a keg away");
        ignite(&mut app, fuse);
        assert_eq!(app.world().resource::<KegsLost>().0, 3, "and then two kegs exploded");
    }
}
