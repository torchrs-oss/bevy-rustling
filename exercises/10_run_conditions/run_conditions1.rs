//! run_conditions1 -- "Not in Broad Daylight"
//!
//! You are the new keeper of the Gull Rock lighthouse. The old keeper left the
//! lens turning all day long, and the oil bill has arrived.
//!
//! A system added with `add_systems` runs every time its schedule runs. A
//! *run condition* lets you say "only if ...". It is a system of its own that
//! returns `bool`, and it may only READ the world (`Res`, not `ResMut`):
//!
//! ```ignore
//! fn is_hungry(belly: Res<Belly>) -> bool { belly.food == 0 }
//!
//! app.add_systems(Update, eat.run_if(is_hungry));
//! ```
//!
//! Bevy asks the condition first, and skips the system when the answer is
//! `false`. The system itself stays simple and knows nothing about the rule.
//!
//! Your mission: turn the lens only when it is dark outside.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/run_conditions.rs

use bevy::prelude::*;

#[derive(Resource)]
struct Sky {
    dark: bool,
}

#[derive(Resource, Default)]
struct Lens {
    turns: u32,
}

fn turn_lens(mut lens: ResMut<Lens>) {
    lens.turns += 1;
}

// TODO: write a run condition that answers "is it dark outside?"

fn lighthouse(app: &mut App) {
    app.insert_resource(Sky { dark: false })
        .init_resource::<Lens>()
        // TODO: `turn_lens` must run only when your condition says so.
        // (Keep scheduling `turn_lens` itself, unchanged: no stand-in system.)
        .add_systems(Update, turn_lens);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighthouse);
    app.world_mut().resource_mut::<Sky>().dark = true;
    app.update();
    println!("The lens has turned {} time(s).", app.world().resource::<Lens>().turns);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleCleanupPolicy;
    use bevy::ecs::system::RunSystemOnce;

    fn turns(app: &App) -> u32 {
        app.world().resource::<Lens>().turns
    }

    /// Asserts that `lighthouse` adds this very system to `Update`.
    fn assert_scheduled<M>(system: impl IntoSystemSet<M>, rule: &str) {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        let policy = ScheduleCleanupPolicy::RemoveSystemsOnly;
        let found = app.remove_systems_in_set(Update, system, policy);
        assert!(found.is_ok_and(|count| count > 0), "{rule}");
    }

    #[test]
    fn the_lens_rests_by_day_and_turns_by_night() {
        let mut app = App::new();
        app.add_plugins(lighthouse);

        app.update();
        app.update();
        assert_eq!(turns(&app), 0, "the lens must not turn in daylight");

        app.world_mut().resource_mut::<Sky>().dark = true;
        app.update();
        app.update();
        assert_eq!(turns(&app), 2, "the lens should turn once per frame at night");

        app.world_mut().resource_mut::<Sky>().dark = false;
        app.update();
        assert_eq!(turns(&app), 2, "the lens must stop again at sunrise");
    }

    #[test]
    fn the_keeper_can_still_crank_the_lens_by_hand() {
        let mut world = World::new();
        world.insert_resource(Sky { dark: false });
        world.init_resource::<Lens>();
        world.run_system_once(turn_lens).unwrap();
        assert_eq!(
            world.resource::<Lens>().turns,
            1,
            "keep the rule out of `turn_lens`: put it in a run condition instead"
        );
        assert_scheduled(turn_lens, "schedule `turn_lens` itself, with a run condition on it");
    }
}
