//! plugins1 -- "Some Assembly Required"
//!
//! Welcome aboard Station Ferris! A space station is bolted together module by
//! module, and a Bevy app is built the same way: out of plugins. A plugin is a
//! bundle of setup (resources, systems, ...) that can be added to any `App`.
//!
//! One way to make one is to implement the `Plugin` trait. Its `build` method
//! receives the `App` and configures it with the same calls you would make in
//! `main`:
//!
//! ```ignore
//! struct RadarPlugin;
//! impl Plugin for RadarPlugin {
//!     fn build(&self, app: &mut App) { /* app.init_resource..., app.add_systems... */ }
//! }
//! app.add_plugins(RadarPlugin); // calls `build` right away
//! ```
//!
//! Your mission: the life support module has arrived as an empty shell. Wire it
//! up, so that the crew gets fresh air every frame.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin.rs

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// Litres of oxygen in the station's tanks. The tanks start empty.
#[derive(Resource, Default)]
struct Oxygen(u32);

fn make_oxygen(mut oxygen: ResMut<Oxygen>) {
    oxygen.0 += 10;
}

struct LifeSupportPlugin;

impl Plugin for LifeSupportPlugin {
    fn build(&self, app: &mut App) {
        // TODO: this module needs the `Oxygen` resource, and `make_oxygen`
        // must run every frame.
    }
}

fn report(oxygen: Res<Oxygen>) {
    println!("Oxygen in the tanks: {} litres.", oxygen.0);
}

fn main() {
    App::new()
        // `run_once`: exit after a single frame (more on this in plugins4).
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()))
        .add_plugins(LifeSupportPlugin)
        .add_systems(PostUpdate, report)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_module_brings_its_own_tanks() {
        let mut app = App::new();
        app.add_plugins(LifeSupportPlugin);
        assert!(
            app.world().contains_resource::<Oxygen>(),
            "adding LifeSupportPlugin should set up the Oxygen tanks"
        );
    }

    #[test]
    fn the_crew_gets_air_every_frame() {
        let mut app = App::new();
        app.add_plugins(LifeSupportPlugin);
        for frame in 1..=3 {
            app.update();
            let oxygen = app.world().get_resource::<Oxygen>().map(|o| o.0);
            assert_eq!(
                oxygen,
                Some(frame * 10),
                "wrong amount of oxygen after frame {frame}"
            );
        }
    }
}
