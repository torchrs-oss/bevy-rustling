//! one_shot1 -- "One Coin, One Can"
//!
//! The new vending machine works a little too well. The motor that drops a can
//! was put into `Update`, so it drops one every frame, paid for or not. The street
//! is full of cola and the owner is in tears.
//!
//! A system does not have to live in a schedule. You can hand it to the world and
//! get back a `SystemId`, a small ticket you can copy and keep anywhere:
//!
//! ```ignore
//! let id: SystemId = app.register_system(ring_bell);   // stored, not run
//! commands.run_system(id);                             // runs once, please
//! ```
//!
//! This is called a *one-shot system*. It has queries, resources and commands like
//! any other, but runs only when somebody asks. `world.run_system(id)` runs it on
//! the spot; `commands.run_system(id)` queues the run like any other command.
//!
//! Your mission: take the motor out of the schedule, register it, and run it once
//! for every coin.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/one_shot_systems.rs

use bevy::ecs::system::SystemId;
use bevy::prelude::*;

/// Somebody put a coin into the slot.
#[derive(Message)]
struct Coin;

/// The number of cans lying in the tray.
#[derive(Resource, Default)]
struct Tray(u32);

/// The ticket for running the motor.
#[derive(Resource)]
struct Motor(SystemId);

fn drop_can(mut tray: ResMut<Tray>) {
    tray.0 += 1;
}

fn accept_coins(mut coins: MessageReader<Coin>) {
    for _coin in coins.read() {
        // TODO: run the motor once. Its ticket is in the `Motor` resource.
    }
}

fn vending_machine(app: &mut App) {
    // TODO: `drop_can` should not be in a schedule. Register it, and keep the
    // `SystemId` you get back in a `Motor` resource.
    app.add_message::<Coin>()
        .init_resource::<Tray>()
        .add_systems(Update, (accept_coins, drop_can));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(vending_machine);
    app.world_mut().write_message(Coin);
    for _ in 0..5 {
        app.update();
    }
    println!("One coin, five frames, {} can(s).", app.world().resource::<Tray>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(vending_machine);
        app
    }

    fn cans(app: &App) -> u32 {
        app.world().resource::<Tray>().0
    }

    #[test]
    fn no_coin_no_can() {
        let mut app = build();
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(cans(&app), 0, "nobody paid, so the motor should never have run");
    }

    #[test]
    fn every_coin_drops_one_can() {
        let mut app = build();
        for _ in 0..3 {
            app.world_mut().write_message(Coin);
        }
        app.update();
        assert_eq!(cans(&app), 3, "three coins in the same frame should drop three cans");
        app.update();
        assert_eq!(cans(&app), 3, "a coin should be good for one can only");

        app.world_mut().write_message(Coin);
        app.update();
        assert_eq!(cans(&app), 4, "the same ticket should work again for the next customer");
    }

    #[test]
    fn the_mechanic_can_run_the_motor_by_hand() {
        let mut app = build();
        let motor = app
            .world()
            .get_resource::<Motor>()
            .expect("the motor's SystemId should be kept in a `Motor` resource")
            .0;
        app.world_mut().run_system(motor).expect("the motor should be a registered system");
        assert_eq!(cans(&app), 1, "running the `Motor` ticket should drop a can");
    }

    #[test]
    fn a_stronger_motor_can_be_fitted() {
        let mut app = build();
        let strong = app.register_system(|mut tray: ResMut<Tray>| tray.0 += 10);
        app.insert_resource(Motor(strong));
        app.world_mut().write_message(Coin);
        app.update();
        assert_eq!(cans(&app), 10, "a coin should run whichever system `Motor` holds");
    }
}
