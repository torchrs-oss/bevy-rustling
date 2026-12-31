//! resources2 -- "The Manager's Time Lock"
//!
//! The vault door has a time lock. Head office says 30 minutes is standard,
//! but a branch manager may set her own delay before the bank opens. Lately
//! her setting keeps vanishing.
//!
//! There are two ways to add a resource:
//!
//! * `app.insert_resource(value)` stores `value`, replacing any old one.
//! * `app.init_resource::<T>()` creates a `T` only if there is none yet.
//!   It builds it with `T::default()`.
//!
//! `#[derive(Default)]` gives numbers the value 0. When 0 is the wrong
//! default, write `impl Default for T` yourself.
//!
//! Your mission: a new bank gets a 30 minute lock, and a delay chosen by the
//! manager survives `open_bank`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.init_resource

use bevy::prelude::*;

// TODO: the standard delay is 30 minutes, not 0.
#[derive(Resource, Default)]
struct TimeLock {
    minutes: u32,
}

fn open_bank(app: &mut App) {
    // TODO: only provide a time lock if nobody has set one already.
    app.insert_resource(TimeLock::default());
}

fn main() {
    let mut app = App::new();
    open_bank(&mut app);
    println!("Time lock: {} minutes.", app.world().resource::<TimeLock>().minutes);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_bank_gets_the_standard_delay() {
        let mut app = App::new();
        open_bank(&mut app);
        let minutes = app.world().resource::<TimeLock>().minutes;
        assert_eq!(minutes, 30, "the standard time lock is 30 minutes");
        assert_eq!(TimeLock::default().minutes, 30, "`Default` should say 30");
    }

    #[test]
    fn the_managers_setting_survives_opening() {
        let mut app = App::new();
        app.insert_resource(TimeLock { minutes: 90 });
        open_bank(&mut app);
        let minutes = app.world().resource::<TimeLock>().minutes;
        assert_eq!(minutes, 90, "opening the bank overwrote the manager's delay");
    }
}
