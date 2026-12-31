//! plugins5 -- "Launch Day"
//!
//! Time to launch! But the last inspection turned up trouble.
//!
//! * A plugin may only be added to an app **once**; a second time panics. When
//!   two modules depend on the same third one, each can ask first:
//!   `if !app.is_plugin_added::<RadarPlugin>() { .. }`
//! * A plugin that is *meant* to be added several times (say, with different
//!   settings) can say so by implementing one more method of `Plugin`:
//!   `fn is_unique(&self) -> bool`.
//! * `App::new()` knows very little. It has no clock, for instance. A program
//!   without a window starts from `MinimalPlugins` (task pools, frame counter,
//!   time, and a runner that keeps calling `update`). By default that runner
//!   loops forever; `.set(ScheduleRunnerPlugin::run_once())` stops after one.
//!
//! Your mission: get `station_app` through launch. It must have everything it
//! needs, both airlocks, and it must run a single frame and quit.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/headless.rs

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use std::time::Duration;

#[derive(Resource, Default)]
struct Power(u32);

/// How long the station has been running.
#[derive(Resource, Default)]
struct Uptime(Duration);

#[derive(Resource, Default)]
struct Airlocks(Vec<&'static str>);

struct PowerPlugin;
impl Plugin for PowerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Power>()
            .init_resource::<Uptime>()
            .add_systems(Update, |mut power: ResMut<Power>| power.0 += 5)
            .add_systems(Update, |time: Res<Time>, mut up: ResMut<Uptime>| {
                up.0 += time.delta();
            });
    }
}

// TODO: the radio and the lab both need power, and each must still work when it
// is the only module installed. Together they must not crash the station.
fn radio(app: &mut App) {
    app.add_plugins(PowerPlugin);
}

fn lab(app: &mut App) {
    app.add_plugins(PowerPlugin);
}

// TODO: the station has two airlocks, so this plugin must be allowed twice.
struct AirlockPlugin {
    name: &'static str,
}
impl Plugin for AirlockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Airlocks>();
        app.world_mut().resource_mut::<Airlocks>().0.push(self.name);
    }
}

fn station_app() -> App {
    let mut app = App::new();
    // TODO: give the app the basics a headless program needs (see above).
    app.add_plugins((
        radio,
        lab,
        AirlockPlugin { name: "fore" },
        AirlockPlugin { name: "aft" },
    ));
    app
}

fn main() {
    station_app().run();
    println!("Station Ferris has launched!");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;

    fn assert_powered(module: impl Fn(&mut App) + Send + Sync + 'static) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(module);
        app.update();
        let power = app.world().get_resource::<Power>().map(|p| p.0);
        assert_eq!(power, Some(5), "a module on its own must still be powered");
    }

    #[test]
    fn the_radio_works_alone() {
        assert_powered(radio);
    }

    #[test]
    fn the_lab_works_alone() {
        assert_powered(lab);
    }

    #[test]
    fn any_modules_can_be_combined() {
        assert_powered(|app: &mut App| {
            app.add_plugins((radio, lab));
            app.add_plugins(AirlockPlugin { name: "port" })
                .add_plugins(AirlockPlugin { name: "starboard" });
        });
    }

    #[test]
    fn the_station_is_fully_equipped() {
        let mut app = station_app();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
        app.update(); // the very first frame has a delta of zero
        app.update();
        assert_eq!(app.world().resource::<Power>().0, 10, "power is generated once per frame");
        assert_eq!(
            app.world().resource::<Uptime>().0,
            Duration::from_millis(100),
            "the station clock is not ticking"
        );
        assert_eq!(app.world().resource::<Airlocks>().0, ["fore", "aft"]);
    }

    #[test]
    fn launch_runs_one_frame_and_quits() {
        let mut app = station_app();
        // Safety net: abort with an error instead of looping forever.
        app.add_systems(Last, |mut frames: Local<u32>, mut exit: MessageWriter<AppExit>| {
            *frames += 1;
            if *frames > 1 {
                exit.write(AppExit::error());
            }
        });
        assert_eq!(app.run(), AppExit::Success, "the station should run a single frame");
        assert!(
            station_app().is_plugin_added::<bevy::app::TaskPoolPlugin>(),
            "a headless app should start from MinimalPlugins"
        );
    }
}
