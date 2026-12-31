//! plugins3 -- "Factory Settings"
//!
//! The station's thrusters ship in several sizes: a big one for the main hull, a
//! tiny one for the escape pod. A plugin struct can have fields, so whoever adds
//! it gets to choose the settings:
//!
//! ```ignore
//! app.add_plugins(RadarPlugin { range: 500 });
//! ```
//!
//! `build` reads them through `&self`. It only *borrows* the plugin, and the app
//! keeps running long after `build` has returned, so systems cannot hold on to
//! `self`. Copy what you need out of it: into a resource, or into a `move`
//! closure used as a system:
//!
//! ```ignore
//! let range = self.range;
//! app.add_systems(Update, move |mut dish: ResMut<Dish>| dish.reach = range);
//! ```
//!
//! Your mission: this thruster ignores its settings and always runs on the
//! factory defaults. Make it respect `tank_size` and `burn_rate`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin.rs

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// Fuel left in the tank.
#[derive(Resource)]
struct Fuel(u32);

struct ThrusterPlugin {
    /// How much fuel the tank holds at launch.
    tank_size: u32,
    /// How much fuel is burned each frame.
    burn_rate: u32,
}

impl Plugin for ThrusterPlugin {
    fn build(&self, app: &mut App) {
        // TODO: use this plugin's settings instead of the numbers 100 and 1.
        app.insert_resource(Fuel(100))
            .add_systems(Update, |mut fuel: ResMut<Fuel>| {
                fuel.0 = fuel.0.saturating_sub(1);
            });
    }
}

fn report(fuel: Res<Fuel>) {
    println!("Fuel remaining: {}.", fuel.0);
}

fn main() {
    App::new()
        // `run_once`: exit after a single frame (more on this in plugins4).
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()))
        .add_plugins(ThrusterPlugin {
            tank_size: 500,
            burn_rate: 20,
        })
        .add_systems(PostUpdate, report)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn fuel_after(tank_size: u32, burn_rate: u32, frames: u32) -> (u32, u32) {
        let mut app = App::new();
        app.add_plugins(ThrusterPlugin {
            tank_size,
            burn_rate,
        });
        let at_launch = app.world().resource::<Fuel>().0;
        for _ in 0..frames {
            app.update();
        }
        (at_launch, app.world().resource::<Fuel>().0)
    }

    #[test]
    fn the_main_hull_thruster() {
        let (at_launch, later) = fuel_after(500, 20, 3);
        assert_eq!(at_launch, 500, "the tank should be filled to `tank_size`");
        assert_eq!(later, 440, "each frame should burn `burn_rate` fuel");
    }

    #[test]
    fn the_escape_pod_thruster() {
        let (at_launch, later) = fuel_after(30, 7, 2);
        assert_eq!(at_launch, 30, "the tank should be filled to `tank_size`");
        assert_eq!(later, 16, "each frame should burn `burn_rate` fuel");
    }

    #[test]
    fn an_empty_tank_stays_empty() {
        let (_, later) = fuel_after(10, 4, 5);
        assert_eq!(later, 0, "the fuel gauge should stop at zero");
    }
}
