//! plugins2 -- "Snap-on Modules"
//!
//! Writing a struct and an `impl` for every module is a lot of paperwork. Any
//! function that takes `&mut App` is already a plugin:
//!
//! ```ignore
//! fn radar(app: &mut App) { app.add_systems(Update, sweep); }
//!
//! app.add_plugins(radar); // no parentheses: you hand over the function itself
//! ```
//!
//! A plugin receives the whole `App`, so it can also add *other* plugins. That
//! lets you build big things out of small ones: `main` adds the station, and the
//! station adds its modules. `add_plugins` accepts a tuple to add several.
//!
//! Your mission: the hydroponics bay is still a blueprint. Finish it, then make
//! sure `station` installs both the solar array and the hydroponics bay, as
//! plugins. (Calling the functions yourself would run the same code, but the
//! `App` would not know it has those modules.)
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/app/trait.Plugin.html

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

#[derive(Resource, Default)]
struct Power(u32);

#[derive(Resource, Default)]
struct Potatoes(u32);

fn collect_sunlight(mut power: ResMut<Power>) {
    power.0 += 5;
}

fn grow_potatoes(mut potatoes: ResMut<Potatoes>) {
    potatoes.0 += 1;
}

/// A finished module, for reference.
fn solar_array(app: &mut App) {
    app.init_resource::<Power>()
        .add_systems(Update, collect_sunlight);
}

fn hydroponics(app: &mut App) {
    // TODO: like `solar_array`, but for potatoes: set up the `Potatoes`
    // resource and let `grow_potatoes` run every frame.
}

fn station(app: &mut App) {
    // TODO: the station consists of the solar array and the hydroponics bay.
}

fn report(power: Res<Power>, potatoes: Res<Potatoes>) {
    println!("Power: {}. Potatoes: {}.", power.0, potatoes.0);
}

fn main() {
    App::new()
        // `run_once`: exit after a single frame (more on this in plugins4).
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()))
        .add_plugins(station)
        .add_systems(PostUpdate, report)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hydroponics_works_on_its_own() {
        let mut app = App::new();
        app.add_plugins(hydroponics);
        app.update();
        app.update();
        let potatoes = app.world().get_resource::<Potatoes>().map(|p| p.0);
        assert_eq!(potatoes, Some(2), "hydroponics should grow 1 potato per frame");
        assert!(
            !app.world().contains_resource::<Power>(),
            "hydroponics should not bring a solar array with it"
        );
    }

    /// Was this function added to the app as a plugin?
    fn added<P: Plugin>(app: &App, _module: P) -> bool {
        app.is_plugin_added::<P>()
    }

    #[test]
    fn the_station_has_both_modules() {
        let mut app = App::new();
        app.add_plugins(station);
        assert!(
            added(&app, solar_array) && added(&app, hydroponics),
            "`station` should install its modules with `add_plugins`, not call them itself"
        );
        app.update();
        let power = app.world().get_resource::<Power>().map(|p| p.0);
        let potatoes = app.world().get_resource::<Potatoes>().map(|p| p.0);
        assert_eq!(power, Some(5), "the station's solar array is not working");
        assert_eq!(potatoes, Some(1), "the station's hydroponics bay is not working");
    }
}
