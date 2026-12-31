//! plugins4 -- "The Flat-Pack Station"
//!
//! Ordering a station one module at a time gets old. A `PluginGroup` is a whole
//! kit: a list of plugins, built in the order you list them.
//!
//! ```ignore
//! struct BridgePlugins;
//! impl PluginGroup for BridgePlugins {
//!     fn build(self) -> PluginGroupBuilder {
//!         PluginGroupBuilder::start::<Self>().add(RadarPlugin).add(RadioPlugin)
//!     }
//! }
//! ```
//!
//! Whoever adds a group can still customise it first: `BridgePlugins.build()`
//! returns the builder, `.disable::<P>()` leaves plugin `P` out, and `.set(value)`
//! replaces the group's copy of a plugin with yours. (`MinimalPlugins` is a
//! group too, which is why you have seen `MinimalPlugins.set(..)`.)
//!
//! Your mission: pack the kit, then order the special "night shift" variant.
//! Order it by adjusting `StationPlugins`, not by packing a second kit.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/plugin_group.rs

use bevy::app::{PluginGroupBuilder, ScheduleRunnerPlugin};
use bevy::prelude::*;

/// The names of the installed modules, in the order they were built.
#[derive(Resource, Default)]
struct Manifest(Vec<&'static str>);

fn register(app: &mut App, module: &'static str) {
    app.init_resource::<Manifest>();
    app.world_mut().resource_mut::<Manifest>().0.push(module);
}

#[derive(Resource)]
struct Brightness(u32);

struct HullPlugin;
impl Plugin for HullPlugin {
    fn build(&self, app: &mut App) {
        register(app, "hull");
    }
}

struct LightsPlugin {
    percent: u32,
}
impl Plugin for LightsPlugin {
    fn build(&self, app: &mut App) {
        register(app, "lights");
        app.insert_resource(Brightness(self.percent));
    }
}

struct DiscoPlugin;
impl Plugin for DiscoPlugin {
    fn build(&self, app: &mut App) {
        register(app, "disco");
    }
}

struct StationPlugins;

impl PluginGroup for StationPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(HullPlugin)
            .add(LightsPlugin { percent: 100 })
            .add(DiscoPlugin)
    }
}

/// The station kit, adjusted so that the crew can sleep.
fn night_shift() -> PluginGroupBuilder {
    StationPlugins
        .build()
        .disable::<DiscoPlugin>()
        .set(LightsPlugin { percent: 10 })
}

fn report(manifest: Res<Manifest>) {
    println!("Installed modules: {:?}", manifest.0);
}

fn main() {
    App::new()
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()))
        .add_plugins(night_shift())
        .add_systems(Startup, report)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn inspect(app: &App) -> (Vec<&'static str>, Option<u32>) {
        let manifest = app.world().get_resource::<Manifest>();
        let brightness = app.world().get_resource::<Brightness>();
        (
            manifest.map(|m| m.0.clone()).unwrap_or_default(),
            brightness.map(|b| b.0),
        )
    }

    #[test]
    fn the_full_kit() {
        let mut app = App::new();
        app.add_plugins(StationPlugins);
        let (modules, brightness) = inspect(&app);
        assert_eq!(modules, ["hull", "lights", "disco"], "wrong kit contents");
        assert_eq!(brightness, Some(100), "the day lights should be at 100%");
    }

    #[test]
    fn the_night_shift_is_quiet_and_dim() {
        let kit = night_shift();
        assert!(
            kit.contains::<DiscoPlugin>() && !kit.enabled::<DiscoPlugin>(),
            "keep the whole `StationPlugins` kit and `disable` the disco"
        );
        let mut app = App::new();
        app.add_plugins(night_shift());
        let (modules, brightness) = inspect(&app);
        assert_eq!(modules, ["hull", "lights"], "wrong modules for the night shift");
        assert_eq!(brightness, Some(10), "the night lights should be at 10%");

        let mut dark = App::new();
        dark.add_plugins(night_shift().disable::<LightsPlugin>());
        assert_eq!(
            inspect(&dark).1,
            None,
            "only the kit's `LightsPlugin` may set the brightness: `set` it, don't add to it"
        );
    }
}
