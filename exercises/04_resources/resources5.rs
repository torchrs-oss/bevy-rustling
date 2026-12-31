//! resources5 -- "Tickets and Patrols"
//!
//! The bank has two teller windows and two guards. Each pair is one system,
//! added to two schedules (`Update` runs before `PostUpdate` every frame).
//! Customers are getting duplicate ticket numbers, and the guards forget how
//! many rounds they have walked.
//!
//! A `Local<T>` parameter is private memory for a system. It starts at
//! `T::default()` and keeps its value from one run to the next:
//!
//! ```ignore
//! fn blink(mut times: Local<u32>) { *times += 1; }
//! ```
//!
//! It belongs to the *registration*, not to the function: add the same system
//! twice and you get two separate locals. State that must be shared belongs
//! in a resource.
//!
//! Your mission:
//! * ticket numbers are 1, 2, 3, 4, ... across both windows;
//! * each guard rings the bell on every third round of their own, writing
//!   their round number in the `BellLog`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Local.html

use bevy::prelude::*;

#[derive(Resource, Default)]
struct Tickets {
    issued: Vec<u32>,
}

#[derive(Resource, Default)]
struct BellLog(Vec<u32>);

fn bank_app() -> App {
    let mut app = App::new();
    app.init_resource::<Tickets>()
        .init_resource::<BellLog>()
        .add_systems(Update, (teller, patrol))
        .add_systems(PostUpdate, (teller, patrol));
    app
}

// TODO: the two windows must not keep separate counts.
fn teller(mut last: Local<u32>, mut tickets: ResMut<Tickets>) {
    *last += 1;
    tickets.issued.push(*last);
}

// TODO: each guard must remember their own rounds between runs.
fn patrol(mut bells: ResMut<BellLog>) {
    let mut rounds = 0;
    rounds += 1;
    if rounds % 3 == 0 {
        bells.0.push(rounds);
    }
}

fn main() {
    let mut app = bank_app();
    for _ in 0..3 {
        app.update();
    }
    println!("Tickets: {:?}", app.world().resource::<Tickets>().issued);
    println!("Bells rung on rounds: {:?}", app.world().resource::<BellLog>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_numbers_are_never_repeated() {
        let mut app = bank_app();
        app.update();
        app.update();
        let issued = &app.world().resource::<Tickets>().issued;
        assert_eq!(issued, &[1, 2, 3, 4], "both windows share one ticket roll");
    }

    #[test]
    fn each_guard_counts_their_own_rounds() {
        let mut app = bank_app();
        app.update();
        app.update();
        let bells = app.world().resource::<BellLog>().0.clone();
        assert!(bells.is_empty(), "nobody has walked 3 rounds yet: {bells:?}");
        for _ in 0..4 {
            app.update();
        }
        let bells = &app.world().resource::<BellLog>().0;
        assert_eq!(bells, &[3, 3, 6, 6], "each guard rings on rounds 3 and 6");

        // A branch with a single guard, on the day shift only.
        let mut small = App::new();
        small.init_resource::<BellLog>().add_systems(Update, patrol);
        for _ in 0..6 {
            small.update();
        }
        let bells = &small.world().resource::<BellLog>().0;
        assert_eq!(bells, &[3, 6], "a guard alone counts only their own rounds");
    }
}
