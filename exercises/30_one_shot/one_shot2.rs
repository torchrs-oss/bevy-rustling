//! one_shot2 -- "Receipt No. 1, Again"
//!
//! The tax office is not amused. Receipts must be numbered 1, 2, 3 and so on, but
//! this machine prints "No. 1" for everybody. It is also getting slower by the
//! day, as if something inside were piling up.
//!
//! Every call to `register_system` stores a *new* copy of the system on a new
//! entity. Each copy has its own state: its own `Local`s, its own memory of what
//! has changed. Nothing cleans the copies up until you call `unregister_system`.
//! So register once and keep the id, as you did in the last puzzle.
//!
//! Or let Bevy keep the id for you:
//!
//! ```ignore
//! commands.run_system_cached(ring_bell);   // no id needed
//! ```
//!
//! The first call registers the function, and every later call, from anywhere, finds
//! that same copy again. The function itself is the key, so this works for plain
//! functions and for closures that capture nothing.
//!
//! Your mission: number all receipts in one sequence, for sales and refunds alike,
//! and stop the pile from growing. Now and then the owner also prints a receipt by
//! hand, with `world.run_system_cached(print_receipt)`. It belongs in the sequence too,
//! so all of you must use the same copy.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html#method.run_system_cached

use bevy::prelude::*;

#[derive(Message)]
struct Sale;

#[derive(Message)]
struct Refund;

/// The numbers of all printed receipts, in order.
#[derive(Resource, Default)]
struct PaperRoll(Vec<u32>);

/// Prints one receipt. The number of the last one is remembered in a `Local`.
fn print_receipt(mut last_number: Local<u32>, mut roll: ResMut<PaperRoll>) {
    *last_number += 1;
    roll.0.push(*last_number);
}

// TODO: both systems below hire a brand-new printer for each receipt.
fn finish_sales(mut sales: MessageReader<Sale>, mut commands: Commands) {
    for _sale in sales.read() {
        let printer = commands.register_system(print_receipt);
        commands.run_system(printer);
    }
}

fn finish_refunds(mut refunds: MessageReader<Refund>, mut commands: Commands) {
    for _refund in refunds.read() {
        let printer = commands.register_system(print_receipt);
        commands.run_system(printer);
    }
}

fn cash_desk(app: &mut App) {
    app.add_message::<Sale>()
        .add_message::<Refund>()
        .init_resource::<PaperRoll>()
        .add_systems(Update, (finish_sales, finish_refunds));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(cash_desk);
    app.world_mut().write_message(Sale);
    app.world_mut().write_message(Sale);
    app.world_mut().write_message(Refund);
    app.update();
    println!("Receipts: {:?}", app.world().resource::<PaperRoll>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemIdMarker;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(cash_desk);
        app
    }

    fn receipts(app: &App) -> &[u32] {
        &app.world().resource::<PaperRoll>().0
    }

    #[test]
    fn sales_are_numbered_in_sequence() {
        let mut app = build();
        for _ in 0..3 {
            app.world_mut().write_message(Sale);
        }
        app.update();
        assert_eq!(receipts(&app), [1, 2, 3], "every receipt needs the next number");
        app.world_mut().write_message(Sale);
        app.update();
        assert_eq!(receipts(&app), [1, 2, 3, 4], "the count must survive to the next frame");
    }

    #[test]
    fn refunds_continue_the_same_sequence() {
        let mut app = build();
        app.world_mut().write_message(Sale);
        app.update();
        app.world_mut().write_message(Refund);
        app.update();
        app.world_mut().write_message(Sale);
        app.update();
        assert_eq!(receipts(&app), [1, 2, 3], "sales and refunds share one sequence");

        app.world_mut().run_system_cached(print_receipt).unwrap();
        assert_eq!(
            receipts(&app),
            [1, 2, 3, 4],
            "the owner's `run_system_cached` should find the same copy that you use"
        );
    }

    #[test]
    fn printers_do_not_pile_up() {
        let mut app = build();
        for _ in 0..10 {
            app.world_mut().write_message(Sale);
            app.world_mut().write_message(Refund);
            app.update();
        }
        assert_eq!(receipts(&app).len(), 20, "every sale and refund needs a receipt");
        // Every registered one-shot system is an entity with a `SystemIdMarker`.
        let world = app.world_mut();
        let printers = world.query::<&SystemIdMarker>().iter(world).count();
        assert_eq!(printers, 1, "one registered copy of `print_receipt` should be enough");
    }
}
