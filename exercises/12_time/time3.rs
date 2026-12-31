//! time3 -- "All Aboard"
//!
//! At Kettle Junction, the platform bell rings every second, and the guard
//! sends the train off once, two seconds after it arrives. Today the bell rang
//! a single time and the guard has waved off the same train forty times.
//!
//! A `Timer` counts up to a duration, but only when you `tick` it:
//!
//! ```ignore
//! let mut egg = Timer::from_seconds(180.0, TimerMode::Once);
//! egg.tick(time.delta());
//! egg.just_finished(); // true only on the tick that reached the end
//! egg.is_finished();   // true from then on (for a `Once` timer)
//! ```
//!
//! `TimerMode::Once` stops at the end. `TimerMode::Repeating` wraps around and
//! starts over.
//!
//! Your mission: make the bell ring every second, and the train depart exactly
//! once.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/timers.rs

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Resource)]
struct Station {
    bell: Timer,
    boarding: Timer,
    rings: u32,
    departures: u32,
}

impl Default for Station {
    fn default() -> Self {
        Station {
            // TODO: one of these two timers is set up in the wrong way.
            bell: Timer::from_seconds(1.0, TimerMode::Once),
            boarding: Timer::from_seconds(2.0, TimerMode::Once),
            rings: 0,
            departures: 0,
        }
    }
}

fn run_station(time: Res<Time>, mut station: ResMut<Station>) {
    station.bell.tick(time.delta());
    station.boarding.tick(time.delta());

    if station.bell.just_finished() {
        station.rings += 1;
    }
    // TODO: the guard should react to the moment boarding ends, only once.
    if station.boarding.is_finished() {
        station.departures += 1;
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
        .init_resource::<Station>()
        .add_systems(Update, run_station);
    for _ in 0..21 {
        app.update();
    }
    let station = app.world().resource::<Station>();
    println!("{} rings, {} departures.", station.rings, station.departures);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// A station after `quarters` quarter-seconds.
    fn station_after(quarters: u32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
            .init_resource::<Station>()
            .add_systems(Update, run_station);
        app.update(); // starts the clock
        for _ in 0..quarters {
            app.update();
        }
        app
    }

    #[test]
    fn nothing_happens_early() {
        let app = station_after(3);
        let station = app.world().resource::<Station>();
        assert_eq!(station.rings, 0, "the first ring is due after 1 s");
        assert_eq!(station.departures, 0, "boarding lasts 2 s");
    }

    #[test]
    fn the_bell_rings_every_second() {
        let app = station_after(20);
        let station = app.world().resource::<Station>();
        assert_eq!(station.rings, 5, "5 seconds should mean 5 rings");
    }

    #[test]
    fn the_train_departs_exactly_once() {
        let app = station_after(8);
        assert_eq!(
            app.world().resource::<Station>().departures,
            1,
            "the train should leave at the 2 s mark"
        );
        let app = station_after(40);
        assert_eq!(
            app.world().resource::<Station>().departures,
            1,
            "a train can only leave once, however long we watch"
        );

        // The log already lists three earlier trains. The guard adds one more.
        let mut app = station_after(0);
        app.world_mut().resource_mut::<Station>().departures = 3;
        for _ in 0..12 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Station>().departures,
            4,
            "count one departure at the moment boarding ends, on top of the earlier ones"
        );
    }
}
