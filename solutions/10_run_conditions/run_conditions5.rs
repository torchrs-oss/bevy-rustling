//! run_conditions5 -- "Storm Season"
//!
//! Time to run the whole lighthouse. The rules:
//!
//! 1. `NightWatch` (the lamp and the lens) works when it is dark OR foggy.
//! 2. The foghorn sounds when there is fog, day or night.
//! 3. The keeper hails ships only during the watch, and only if there is one.
//! 4. New harbour `Orders` are flashed to the fleet, but only after dark. An
//!    order that arrives by day must wait for nightfall, not get lost.
//!
//! One more built-in condition helps with rule 4: `resource_changed::<R>` is
//! true if `R` was added or modified since this condition last LOOKED.
//!
//! That word matters. When you stack conditions, as in `.run_if(a).run_if(b)`,
//! Bevy asks every one of them each time, even if `a` already said no. So `b`
//! looks, and remembers that it looked. With `a.and_then(b)`, `b` is not asked
//! at all while `a` says no, so it has not looked yet.
//!
//! Your mission: wire up the lighthouse so that all four rules hold.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/run_conditions.rs

use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct NightWatch;

#[derive(Resource)]
struct Sky {
    dark: bool,
}

/// Only present in the world on foggy days.
#[derive(Resource)]
struct Fog;

#[derive(Component)]
struct Ship;

/// The latest message from the harbour master.
#[derive(Resource)]
struct Orders(&'static str);

#[derive(Resource, Default)]
struct Report {
    lamp: u32,
    lens: u32,
    horn: u32,
    hails: u32,
    flashed: Vec<&'static str>,
}

fn is_dark(sky: Res<Sky>) -> bool {
    sky.dark
}

fn light_lamp(mut report: ResMut<Report>) {
    report.lamp += 1;
}

fn turn_lens(mut report: ResMut<Report>) {
    report.lens += 1;
}

fn sound_horn(_fog: Res<Fog>, mut report: ResMut<Report>) {
    report.horn += 1;
}

fn hail_ships(mut report: ResMut<Report>) {
    report.hails += 1;
}

fn flash_orders(orders: Res<Orders>, mut report: ResMut<Report>) {
    report.flashed.push(orders.0);
}

fn lighthouse(app: &mut App) {
    app.insert_resource(Sky { dark: false })
        .insert_resource(Orders("all is well"))
        .init_resource::<Report>();

    app.configure_sets(
        Update,
        NightWatch.run_if(is_dark.or_else(resource_exists::<Fog>)),
    )
    .add_systems(
        Update,
        (
            (light_lamp, turn_lens).in_set(NightWatch),
            sound_horn.run_if(resource_exists::<Fog>),
            hail_ships
                .in_set(NightWatch)
                .run_if(any_with_component::<Ship>),
        ),
    );

    app.add_systems(
        Update,
        flash_orders.run_if(is_dark.and_then(resource_changed::<Orders>)),
    );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighthouse);
    app.world_mut().resource_mut::<Sky>().dark = true;
    app.update();
    println!("Flashed to the fleet: {:?}", app.world().resource::<Report>().flashed);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleCleanupPolicy;

    fn lighthouse_app() -> App {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        app
    }

    /// (lamp, lens, horn, hails) after one frame.
    fn frame(dark: bool, fog: bool, ship: bool) -> (u32, u32, u32, u32) {
        let mut app = lighthouse_app();
        app.world_mut().resource_mut::<Sky>().dark = dark;
        if fog {
            app.world_mut().insert_resource(Fog);
        }
        if ship {
            app.world_mut().spawn(Ship);
        }
        app.update();
        let r = app.world().resource::<Report>();
        (r.lamp, r.lens, r.horn, r.hails)
    }

    /// Asserts that `lighthouse` adds this very system to `Update`.
    fn assert_scheduled<M>(system: impl IntoSystemSet<M>, rule: &str) {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        let policy = ScheduleCleanupPolicy::RemoveSystemsOnly;
        let found = app.remove_systems_in_set(Update, system, policy);
        assert!(found.is_ok_and(|count| count > 0), "{rule}");
    }

    // Each tuple is (lamp, lens, horn, hails).

    #[test]
    fn the_watch_and_the_horn() {
        assert_eq!(frame(false, false, true), (0, 0, 0, 0), "clear day, ship");
        assert_eq!(frame(true, false, false), (1, 1, 0, 0), "clear night, no ship");
        assert_eq!(frame(true, false, true), (1, 1, 0, 1), "clear night, ship");
        assert_eq!(frame(false, true, false), (1, 1, 1, 0), "foggy day, no ship");
        assert_eq!(frame(false, true, true), (1, 1, 1, 1), "foggy day, ship");
    }

    #[test]
    fn the_given_systems_do_the_work() {
        let rule = "wire up the five given systems themselves: the rules go in run conditions";
        assert_scheduled(light_lamp, rule);
        assert_scheduled(turn_lens, rule);
        assert_scheduled(sound_horn, rule);
        assert_scheduled(hail_ships, rule);
        assert_scheduled(flash_orders, rule);
    }

    #[test]
    fn the_whole_set_is_guarded() {
        fn wave(mut report: ResMut<Report>) {
            report.hails += 100;
        }
        let mut app = lighthouse_app();
        app.add_systems(Update, wave.in_set(NightWatch));
        app.update();
        assert_eq!(
            app.world().resource::<Report>().hails,
            0,
            "by clear day nothing in `NightWatch` may run: guard the set itself"
        );
    }

    #[test]
    fn daytime_orders_wait_for_nightfall() {
        let mut app = lighthouse_app();
        app.update();
        app.world_mut().resource_mut::<Orders>().0 = "pirates sighted";
        app.update();
        app.update();
        assert!(
            app.world().resource::<Report>().flashed.is_empty(),
            "nothing is flashed in daylight"
        );

        app.world_mut().resource_mut::<Sky>().dark = true;
        app.update();
        assert_eq!(
            app.world().resource::<Report>().flashed,
            ["pirates sighted"],
            "the order given by day must be flashed at nightfall"
        );

        app.update();
        assert_eq!(
            app.world().resource::<Report>().flashed.len(),
            1,
            "an order is flashed once, not every frame"
        );

        app.world_mut().resource_mut::<Orders>().0 = "pirates gone";
        app.update();
        assert_eq!(
            app.world().resource::<Report>().flashed,
            ["pirates sighted", "pirates gone"],
            "a new order at night is flashed at once"
        );
    }
}
