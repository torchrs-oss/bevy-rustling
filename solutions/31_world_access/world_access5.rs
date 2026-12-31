//! world_access5 -- "Fuse Box"
//!
//! The rain machine drips on the lamps, and the mains supply has surges. In both cases
//! a lamp blows: it goes dark, its circuit carries less load, and a puff of smoke
//! appears. The first is noticed by a component hook, the second by an observer.
//!
//! An observer would love to have `&mut World`, but Bevy refuses. Hooks and observers
//! run *in the middle* of some other change to the world. If they could spawn or
//! despawn right there, they would saw off the branch that the world is sitting on.
//!
//! What they can have is a `DeferredWorld`: everything except structural changes.
//!
//! * now:   `get::<T>(e)`, `get_mut::<T>(e)`, `resource_mut::<R>()`, `trigger(..)`
//! * later: spawn, despawn, insert and remove, through `world.commands()`
//!
//! You met it as the first argument of hooks. It is also a system parameter, so
//! observers can ask for one. That makes it the ideal type for a helper which both of
//! them call. (Someone with a `&mut World` can call it too: `(&mut world).into()`.)
//!
//! Your mission: give the observer a parameter it is allowed to have, then write the
//! shared helper `blow_lamp`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.DeferredWorld.html

use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;

#[derive(Component)]
struct Lamp {
    lit: bool,
    watts: u32,
    /// The entity with the `Circuit` that feeds this lamp.
    circuit: Entity,
}

#[derive(Component)]
struct Circuit {
    load: u32,
}

#[derive(Component)]
struct Smoke;

/// The rain machine dripped on this lamp.
#[derive(Component)]
#[component(on_add = on_wet)]
struct Wet;

#[derive(Event)]
struct PowerSurge {
    lamp: Entity,
}

fn on_wet(world: DeferredWorld, context: HookContext) {
    blow_lamp(world, context.entity);
}

fn on_surge(surge: On<PowerSurge>, world: DeferredWorld) {
    blow_lamp(world, surge.lamp);
}

fn blow_lamp(mut world: DeferredWorld, lamp: Entity) {
    let Some(mut lamp) = world.get_mut::<Lamp>(lamp) else {
        return;
    };
    if !lamp.lit {
        return;
    }
    lamp.lit = false;
    // Copy what we need, so that the borrow of `world` ends here.
    let (watts, circuit) = (lamp.watts, lamp.circuit);
    if let Some(mut circuit) = world.get_mut::<Circuit>(circuit) {
        circuit.load -= watts;
    }
    world.commands().spawn(Smoke);
}

fn main() {
    let mut world = World::new();
    world.add_observer(on_surge);
    let circuit = world.spawn(Circuit { load: 500 }).id();
    let lamp = world.spawn(Lamp { lit: true, watts: 500, circuit }).id();
    world.trigger(PowerSurge { lamp });
    world.flush();
    println!("Load: {} W", world.get::<Circuit>(circuit).unwrap().load);
    println!("Smoke: {}", world.query::<&Smoke>().iter(&world).count());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// A circuit with a 300 W lamp and a 200 W lamp.
    fn rig() -> (World, Entity, [Entity; 2]) {
        let mut world = World::new();
        let circuit = world.spawn(Circuit { load: 500 }).id();
        let lamps = [300, 200].map(|watts| {
            let lamp = Lamp { lit: true, watts, circuit };
            world.spawn(lamp).id()
        });
        (world, circuit, lamps)
    }

    fn load(world: &World, circuit: Entity) -> u32 {
        world.get::<Circuit>(circuit).unwrap().load
    }

    fn lit(world: &World, lamp: Entity) -> bool {
        world.get::<Lamp>(lamp).unwrap().lit
    }

    fn smoke(world: &mut World) -> usize {
        world.query::<&Smoke>().iter(world).count()
    }

    #[test]
    fn a_power_surge_blows_one_lamp() {
        let (mut world, circuit, [big, small]) = rig();
        world.add_observer(on_surge);
        world.trigger(PowerSurge { lamp: big });
        assert!(!lit(&world, big), "the big lamp should be dark at once, not by command");
        world.flush();
        assert!(lit(&world, small), "the small lamp was not hit");
        assert_eq!(load(&world, circuit), 200, "only the 200 W lamp still draws power");
        assert_eq!(smoke(&mut world), 1, "one lamp blew, one puff of smoke");
    }

    #[test]
    fn a_wet_lamp_blows() {
        let (mut world, circuit, [big, small]) = rig();
        world.entity_mut(small).insert(Wet);
        assert!(!lit(&world, small), "the wet lamp should be dark");
        assert!(lit(&world, big), "the other lamp is dry");
        assert_eq!(load(&world, circuit), 300, "only the 300 W lamp still draws power");
        assert_eq!(smoke(&mut world), 1, "one lamp blew, one puff of smoke");
    }

    #[test]
    fn a_lamp_blows_only_once() {
        let (mut world, circuit, [big, _]) = rig();
        world.add_observer(on_surge);
        world.entity_mut(big).insert(Wet);
        world.trigger(PowerSurge { lamp: big });
        world.flush();
        assert_eq!(load(&world, circuit), 200, "a dark lamp has no load left to drop");
        assert_eq!(smoke(&mut world), 1, "a dark lamp should not smoke again");
    }

    #[test]
    fn values_change_now_and_structure_changes_later() {
        let (mut world, circuit, [big, _]) = rig();
        blow_lamp((&mut world).into(), big);
        assert!(!lit(&world, big), "the lamp should go dark at once, not by command");
        assert_eq!(load(&world, circuit), 200, "the load should drop at once, not by command");
        assert_eq!(smoke(&mut world), 0, "a spawn has to wait in the command queue");
        world.flush();
        assert_eq!(smoke(&mut world), 1, "the queue has been applied: smoke!");
    }
}
