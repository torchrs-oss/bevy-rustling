//! run_conditions4 -- "The Last Drop of Oil"
//!
//! The night watch has three jobs, in order: burn a measure of oil, turn the
//! lens, and sign the logbook. They only happen if there is oil in the tank.
//! But on the night the LAST measure is burned, the lens never turns and
//! nobody signs the log.
//!
//! `distributive_run_if` hands every system its own copy of the condition, and
//! each one asks again just before its system runs. After `burn_oil` has emptied
//! the tank, the others get a "no".
//!
//! A run condition can instead guard a whole `SystemSet`. It is then asked
//! only ONCE per schedule run, before the first system of the set, and the
//! answer counts for every member:
//!
//! ```ignore
//! app.configure_sets(Update, Picnic.run_if(is_sunny))
//!     .add_systems(Update, (unpack, eat).in_set(Picnic));
//! ```
//!
//! Your mission: decide once per night whether the watch happens, for every
//! member of `NightWatch`, including any apprentice who joins it later.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/trait.IntoScheduleConfigs.html#method.run_if

use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct NightWatch;

#[derive(Resource)]
struct Tank {
    oil: u32,
}

#[derive(Resource, Default)]
struct Logbook(Vec<&'static str>);

fn has_oil(tank: Res<Tank>) -> bool {
    tank.oil > 0
}

fn burn_oil(mut tank: ResMut<Tank>, mut log: ResMut<Logbook>) {
    tank.oil -= 1;
    log.0.push("burn");
}

fn turn_lens(mut log: ResMut<Logbook>) {
    log.0.push("turn");
}

fn sign_log(mut log: ResMut<Logbook>) {
    log.0.push("sign");
}

fn lighthouse(app: &mut App) {
    app.insert_resource(Tank { oil: 2 })
        .init_resource::<Logbook>()
        // TODO: the question "is there oil?" must be asked once for the whole
        // `NightWatch` set, not once for each system.
        .add_systems(
            Update,
            (burn_oil, turn_lens, sign_log)
                .chain()
                .in_set(NightWatch)
                .distributive_run_if(has_oil),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighthouse);
    for _night in 0..3 {
        app.update();
    }
    println!("{:?}", app.world().resource::<Logbook>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn polish_brass(mut log: ResMut<Logbook>) {
        log.0.push("polish");
    }

    #[test]
    fn every_night_with_oil_is_a_complete_night() {
        let mut app = App::new();
        app.add_plugins(lighthouse);

        app.update();
        app.update(); // this night burns the last measure
        assert_eq!(
            app.world().resource::<Logbook>().0,
            ["burn", "turn", "sign", "burn", "turn", "sign"],
            "a watch that starts with oil must finish all three jobs"
        );

        app.update();
        assert_eq!(
            app.world().resource::<Logbook>().0.len(),
            6,
            "with an empty tank there is no watch at all"
        );
    }

    #[test]
    fn an_apprentice_obeys_the_same_rule() {
        let mut app = App::new();
        app.add_plugins(lighthouse)
            .add_systems(Update, polish_brass.in_set(NightWatch).after(sign_log));

        app.world_mut().resource_mut::<Tank>().oil = 1;
        app.update();
        assert_eq!(
            app.world().resource::<Logbook>().0,
            ["burn", "turn", "sign", "polish"],
            "the apprentice is part of the last night too"
        );

        app.update();
        assert_eq!(
            app.world().resource::<Logbook>().0.len(),
            4,
            "anyone in `NightWatch` stays in bed when the tank is empty"
        );
    }
}
