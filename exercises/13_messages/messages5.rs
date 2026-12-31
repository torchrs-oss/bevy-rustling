//! messages5 -- "Surcharge and Shipment"
//!
//! Parcels ride down the conveyor belt. First the cashier adds a 5 coin fuel
//! surcharge to each one, then the van driver loads them up and drives off.
//!
//! The cashier wants to *change* messages in flight. A `MessageReader` plus a
//! `MessageWriter` of the same type cannot share a system (one borrows the
//! messages, the other borrows them mutably). `MessageMutator<M>` is made for
//! this: its `read()` hands out `&mut M`, and later readers see the changes.
//!
//! The driver wants to *take* the parcels, not just look at them. Behind every
//! reader and writer is an ordinary resource, `Messages<M>`, and you may ask for
//! it directly. `drain()` removes all messages and gives them to you by value:
//!
//! ```ignore
//! fn take_all(mut pings: ResMut<Messages<Ping>>) {
//!     for ping in pings.drain() { /* `ping` is a `Ping`, not a `&Ping` */ }
//! }
//! ```
//!
//! Use it with care: what you drain is gone for every other reader too.
//!
//! Your mission: fix the cashier, then help the driver load the van.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.MessageMutator.html

use bevy::prelude::*;

// Note: a `Parcel` cannot be cloned. There is only one of each!
#[derive(Message)]
struct Parcel {
    contents: String,
    postage: u32,
}

#[derive(Resource, Default)]
struct Van(Vec<Parcel>);

// TODO: this crashes on start-up. Raise the postage of the parcels in place.
fn add_surcharge(mut belt: MessageReader<Parcel>, mut out: MessageWriter<Parcel>) {
    for parcel in belt.read() {
        out.write(Parcel {
            contents: parcel.contents.clone(),
            postage: parcel.postage + 5,
        });
    }
}

// TODO: move every parcel off the belt and into the van.
fn load_van(mut van: ResMut<Van>) {}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Parcel>()
            .init_resource::<Van>()
            .add_systems(Update, (add_surcharge, load_van).chain());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    let parcel = Parcel { contents: "teapot".into(), postage: 10 };
    app.world_mut().write_message(parcel);
    app.update();
    for parcel in &app.world().resource::<Van>().0 {
        println!("In the van: {} ({} coins)", parcel.contents, parcel.postage);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn post(app: &mut App, contents: &str, postage: u32) {
        let contents = contents.to_string();
        app.world_mut().write_message(Parcel { contents, postage });
    }

    #[test]
    fn the_cashier_charges_each_parcel_once() {
        let mut app = App::new();
        app.add_message::<Parcel>().add_systems(Update, add_surcharge);
        post(&mut app, "teapot", 10);
        app.update();

        let belt = app.world().resource::<Messages<Parcel>>();
        let parcels: Vec<(usize, u32)> = belt
            .get_cursor()
            .read_with_id(belt)
            .map(|(parcel, id)| (id.id, parcel.postage))
            .collect();
        assert_eq!(
            parcels,
            [(0, 15)],
            "(message id, postage): change the parcel in place. A copy, or a parcel \
             taken off the belt and written again, is a new message with a new id"
        );
    }

    #[test]
    fn the_van_takes_everything_off_the_belt() {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin);
        post(&mut app, "teapot", 10);
        post(&mut app, "anvil", 40);
        app.update();
        assert!(
            app.world().resource::<Messages<Parcel>>().is_empty(),
            "parcels in the van are no longer on the belt: `drain` them"
        );
        post(&mut app, "kite", 3);
        app.update();
        app.update();

        let van: Vec<(&str, u32)> = app
            .world()
            .resource::<Van>()
            .0
            .iter()
            .map(|p| (p.contents.as_str(), p.postage))
            .collect();
        assert_eq!(
            van,
            [("teapot", 15), ("anvil", 45), ("kite", 8)],
            "the van should hold every parcel once, surcharge included"
        );
    }
}
