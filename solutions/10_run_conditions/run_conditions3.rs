//! run_conditions3 -- "The Keeper's Rulebook"
//!
//! The harbour master has sent the official rulebook:
//!
//! 1. The lamp burns when it is dark OR foggy.
//! 2. The bell rings when there is fog AND that fog is thick.
//! 3. The keeper paints the tower when it is NOT dark and NOT foggy.
//!
//! Run conditions can be combined into bigger ones:
//!
//! * `a.and_then(b)` -- both (`b` is only asked if `a` said yes, like `&&`)
//! * `a.or_else(b)`  -- either (`b` is only asked if `a` said no, like `||`)
//! * `not(a)`        -- the opposite
//!
//! A condition can also be a closure, which is handy for tiny questions:
//! `sleep.run_if(|bed: Res<Bed>| bed.is_warm)`
//!
//! Your mission: make all three systems obey the rulebook.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.SystemCondition.html

use bevy::prelude::*;

#[derive(Resource)]
struct Sky {
    dark: bool,
}

/// Only present in the world on foggy days.
#[derive(Resource)]
struct Fog {
    thickness: u32,
}

#[derive(Resource, Default)]
struct Chores {
    lamp: u32,
    bell: u32,
    paint: u32,
}

fn is_dark(sky: Res<Sky>) -> bool {
    sky.dark
}

/// Fog counts as thick from 5 upwards.
fn is_thick(fog: Res<Fog>) -> bool {
    fog.thickness >= 5
}

fn burn_lamp(mut chores: ResMut<Chores>) {
    chores.lamp += 1;
}

fn ring_bell(mut chores: ResMut<Chores>) {
    chores.bell += 1;
}

fn paint_tower(mut chores: ResMut<Chores>) {
    chores.paint += 1;
}

fn lighthouse(app: &mut App) {
    app.insert_resource(Sky { dark: false })
        .init_resource::<Chores>()
        .add_systems(
            Update,
            (
                burn_lamp.run_if(is_dark.or_else(resource_exists::<Fog>)),
                ring_bell.run_if(resource_exists::<Fog>.and_then(is_thick)),
                paint_tower.run_if(not(is_dark.or_else(resource_exists::<Fog>))),
            ),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighthouse);
    app.update();
    println!("Sunny day: painted {} time(s).", app.world().resource::<Chores>().paint);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleCleanupPolicy;
    use bevy::ecs::system::RunSystemOnce;

    /// Runs one frame in the given weather and returns which chores were done.
    fn frame(dark: bool, fog: Option<u32>) -> (bool, bool, bool) {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        app.world_mut().resource_mut::<Sky>().dark = dark;
        if let Some(thickness) = fog {
            app.world_mut().insert_resource(Fog { thickness });
        }
        app.update();
        let chores = app.world().resource::<Chores>();
        (chores.lamp == 1, chores.bell == 1, chores.paint == 1)
    }

    /// Asserts that `lighthouse` adds this very system to `Update`.
    fn assert_scheduled<M>(system: impl IntoSystemSet<M>, rule: &str) {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        let policy = ScheduleCleanupPolicy::RemoveSystemsOnly;
        let found = app.remove_systems_in_set(Update, system, policy);
        assert!(found.is_ok_and(|count| count > 0), "{rule}");
    }

    // Each tuple is (lamp burned, bell rang, tower painted).

    #[test]
    fn clear_weather() {
        assert_eq!(frame(false, None), (false, false, true), "clear day");
        assert_eq!(frame(true, None), (true, false, false), "clear night");
    }

    #[test]
    fn thin_fog() {
        assert_eq!(frame(false, Some(1)), (true, false, false), "thin fog by day");
        assert_eq!(frame(true, Some(1)), (true, false, false), "thin fog by night");
    }

    #[test]
    fn thick_fog() {
        assert_eq!(frame(false, Some(8)), (true, true, false), "thick fog by day");
        assert_eq!(frame(true, Some(8)), (true, true, false), "thick fog by night");
    }

    #[test]
    fn the_chores_themselves_have_no_rules() {
        let mut world = World::new();
        world.init_resource::<Chores>();
        world.run_system_once(burn_lamp).unwrap();
        world.run_system_once(ring_bell).unwrap();
        world.run_system_once(paint_tower).unwrap();
        let chores = world.resource::<Chores>();
        assert_eq!(
            (chores.lamp, chores.bell, chores.paint),
            (1, 1, 1),
            "keep the rules out of the systems: use run conditions"
        );
        let rule = "schedule the three given chores themselves, each with its run condition";
        assert_scheduled(burn_lamp, rule);
        assert_scheduled(ring_bell, rule);
        assert_scheduled(paint_tower, rule);
    }
}
