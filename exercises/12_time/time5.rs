//! time5 -- "Cow on the Line"
//!
//! A cow has wandered onto the track. The station master must halt the whole
//! railway, note how long the delay lasts, and later run the trains at double
//! speed to catch up.
//!
//! Bevy keeps more than one clock:
//!
//! * `Time<Virtual>` is game time. You can `pause()`, `unpause()` and
//!   `set_relative_speed(..)` it. In `Update`, plain `Res<Time>` follows it.
//! * `Time<Real>` is the wall clock. Pausing the game does not stop it.
//!
//! A `Stopwatch` counts up with no end. Like a `Timer` it must be `tick`ed, and
//! it has its own `pause()` and `unpause()`:
//!
//! ```ignore
//! watch.tick(delta);
//! watch.elapsed(); // a `Duration`
//! ```
//!
//! Your mission: obey the station master's orders, and time the delay.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/time/virtual_time.rs

use bevy::prelude::*;
use bevy::time::{Stopwatch, TimeUpdateStrategy};
use std::time::Duration;

#[derive(Component)]
struct Position(f32);

/// Metres per second.
#[derive(Component)]
struct Speed(f32);

/// What the station master currently wants.
#[derive(Resource, Clone, Copy)]
enum Order {
    /// Run the railway at this many times the normal speed.
    Run(f32),
    /// Everything stops.
    Halt,
}

/// Total time the railway has spent halted. It starts out paused.
#[derive(Resource)]
struct Delay(Stopwatch);

impl Default for Delay {
    fn default() -> Self {
        let mut watch = Stopwatch::new();
        watch.pause();
        Delay(watch)
    }
}

/// Note: trains simply use game time. No need to touch this.
fn drive_trains(time: Res<Time>, mut trains: Query<(&mut Position, &Speed)>) {
    for (mut position, speed) in &mut trains {
        position.0 += speed.0 * time.delta_secs();
    }
}

fn obey_orders(order: Res<Order>, mut delay: ResMut<Delay>) {
    match *order {
        Order::Run(speed) => {
            // TODO: let the game clock run at `speed`, and stop timing the delay.
        }
        Order::Halt => {
            // TODO: stop the game clock, and start timing the delay.
        }
    }
}

fn time_the_delay(time: Res<Time>, mut delay: ResMut<Delay>) {
    // TODO: the delay must keep counting while the game itself stands still.
    delay.0.tick(time.delta());
}

fn railway(app: &mut App) {
    app.insert_resource(Order::Run(1.0))
        .init_resource::<Delay>()
        .add_systems(Update, (obey_orders, drive_trains, time_the_delay));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, railway))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(125)));
    app.world_mut().spawn((Position(0.0), Speed(40.0)));
    app.update();
    app.insert_resource(Order::Halt);
    for _ in 0..17 {
        app.update();
    }
    let delay = app.world().resource::<Delay>().0.elapsed_secs();
    println!("The cow cost us {delay} seconds.");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn start() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, railway))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(125)));
        let train = app.world_mut().spawn((Position(0.0), Speed(40.0))).id();
        app.update(); // starts the clock
        (app, train)
    }

    /// Gives an order, lets one frame pass for it to take effect, then measures
    /// how far the train gets and how much delay builds up in one second.
    fn one_second_under(app: &mut App, train: Entity, order: Order) -> (f32, Duration) {
        app.insert_resource(order);
        app.update();
        let start = app.world().get::<Position>(train).unwrap().0;
        let delay_start = app.world().resource::<Delay>().0.elapsed();
        for _ in 0..8 {
            app.update();
        }
        let distance = app.world().get::<Position>(train).unwrap().0 - start;
        let delay = app.world().resource::<Delay>().0.elapsed() - delay_start;
        (distance, delay)
    }

    #[test]
    fn normal_service_has_no_delay() {
        let (mut app, train) = start();
        let (distance, delay) = one_second_under(&mut app, train, Order::Run(1.0));
        assert_eq!(distance, 40.0, "at normal speed: 40 m each second");
        assert_eq!(delay, Duration::ZERO, "no halt, no delay");
    }

    #[test]
    fn a_halt_freezes_trains_and_is_timed() {
        let (mut app, train) = start();
        let (distance, delay) = one_second_under(&mut app, train, Order::Halt);
        assert!(
            app.world().resource::<Time<Virtual>>().is_paused(),
            "a halt should pause the game clock"
        );
        assert_eq!(distance, 0.0, "a halted train must not move");
        assert_eq!(delay, Duration::from_secs(1), "one second halted is one second of delay");
    }

    #[test]
    fn the_delay_is_measured_not_guessed() {
        let (mut app, train) = start();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(200)));
        let (_, delay) = one_second_under(&mut app, train, Order::Halt);
        // `one_second_under` runs 8 frames, here of 200 ms each.
        assert_eq!(delay, Duration::from_millis(1600), "tick the stopwatch by the time that passed");
    }

    #[test]
    fn catching_up_after_the_cow() {
        let (mut app, train) = start();
        one_second_under(&mut app, train, Order::Halt);
        let (distance, delay) = one_second_under(&mut app, train, Order::Run(2.0));
        assert_eq!(distance, 80.0, "at double speed the train should cover 80 m a second");
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            2.0,
            "`Order::Run` sets the speed of the game clock itself, not just of the trains"
        );
        assert_eq!(delay, Duration::ZERO, "the delay stops counting once trains run");

        let (distance, _) = one_second_under(&mut app, train, Order::Run(0.5));
        assert_eq!(distance, 20.0, "at half speed: 20 m each second");
    }
}
