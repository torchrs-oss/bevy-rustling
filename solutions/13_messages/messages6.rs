//! messages6 -- "The Sorting Hall"
//!
//! The big city branch! Every parcel passes three stations, and the stations
//! only talk to each other through messages:
//!
//! ```text
//!               +-- no address ------------------> Returned --+
//! Incoming -> inspect                                          \
//!               +-- Accepted -> weigh -+-- up to 20 kg -> AirMail --> dispatch
//!                                      +-- over 20 kg --> Freight -/    |
//!                                                                       v
//!                                                                    Manifest
//! ```
//!
//! A system may hold any number of readers and writers. Only a writer (or
//! mutator) may not share it with another reader or writer of the same type.
//!
//! Your mission: register the messages, write the three stations and schedule
//! them in `PostOfficePlugin`, so that every parcel is in the `Manifest` by the
//! end of the frame in which it came in.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs

use bevy::prelude::*;

/// A parcel arriving at the hall. An empty `address` means it has none.
#[derive(Message)]
struct Incoming {
    address: String,
    kilos: u32,
}

/// Has an address.
#[derive(Message)]
struct Accepted {
    address: String,
    kilos: u32,
}

/// Has no address. Carries the weight, so the sender can be charged.
#[derive(Message)]
struct Returned {
    kilos: u32,
}

/// Light enough to fly: 20 kg or less.
#[derive(Message)]
struct AirMail {
    address: String,
}

/// Too heavy to fly.
#[derive(Message)]
struct Freight {
    address: String,
}

/// Where everything ended up.
#[derive(Resource, Default)]
struct Manifest {
    plane: Vec<String>,
    train: Vec<String>,
    /// Total weight of the returned parcels.
    returned_kilos: u32,
}

fn inspect(
    mut incoming: MessageReader<Incoming>,
    mut accepted: MessageWriter<Accepted>,
    mut returned: MessageWriter<Returned>,
) {
    for parcel in incoming.read() {
        if parcel.address.is_empty() {
            returned.write(Returned {
                kilos: parcel.kilos,
            });
        } else {
            accepted.write(Accepted {
                address: parcel.address.clone(),
                kilos: parcel.kilos,
            });
        }
    }
}

fn weigh(
    mut accepted: MessageReader<Accepted>,
    mut air: MessageWriter<AirMail>,
    mut freight: MessageWriter<Freight>,
) {
    for parcel in accepted.read() {
        let address = parcel.address.clone();
        if parcel.kilos <= 20 {
            air.write(AirMail { address });
        } else {
            freight.write(Freight { address });
        }
    }
}

fn dispatch(
    mut air: MessageReader<AirMail>,
    mut freight: MessageReader<Freight>,
    mut returned: MessageReader<Returned>,
    mut manifest: ResMut<Manifest>,
) {
    for parcel in air.read() {
        manifest.plane.push(parcel.address.clone());
    }
    for parcel in freight.read() {
        manifest.train.push(parcel.address.clone());
    }
    for parcel in returned.read() {
        manifest.returned_kilos += parcel.kilos;
    }
}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Manifest>()
            .add_message::<Incoming>()
            .add_message::<Accepted>()
            .add_message::<Returned>()
            .add_message::<AirMail>()
            .add_message::<Freight>()
            .add_systems(Update, (inspect, weigh, dispatch).chain());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    app.world_mut().write_message(Incoming {
        address: "1 Ferris Lane".into(),
        kilos: 3,
    });
    app.update();
    println!("On the plane: {:?}", app.world().resource::<Manifest>().plane);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    fn sorting_hall() -> App {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin)
            .edit_schedule(Update, |schedule| {
                schedule.set_build_settings(ScheduleBuildSettings {
                    ambiguity_detection: LogLevel::Error,
                    ..default()
                });
            });
        app
    }

    fn arrive(app: &mut App, address: &str, kilos: u32) {
        let address = address.to_string();
        app.world_mut()
            .write_message(Incoming { address, kilos })
            .expect("the `Incoming` message is not registered");
    }

    /// How many messages of type `M` are still around.
    fn count<M: Message>(app: &App) -> usize {
        app.world()
            .get_resource::<Messages<M>>()
            .expect("all five messages should be registered")
            .len()
    }

    #[test]
    fn a_mixed_delivery_is_sorted_in_one_frame() {
        let mut app = sorting_hall();
        arrive(&mut app, "Ada", 3);
        arrive(&mut app, "", 7);
        arrive(&mut app, "Grace", 21);
        arrive(&mut app, "Linus", 20);
        arrive(&mut app, "", 30);
        app.update();

        let manifest = app.world().resource::<Manifest>();
        assert_eq!(manifest.plane, ["Ada", "Linus"], "wrong parcels on the plane");
        assert_eq!(manifest.train, ["Grace"], "wrong parcels on the train");
        assert_eq!(manifest.returned_kilos, 37, "wrong returned weight");

        assert_eq!(count::<Accepted>(&app), 3, "`inspect` passes on `Accepted`");
        assert_eq!(count::<Returned>(&app), 2, "`inspect` sends back `Returned`");
        assert_eq!(count::<AirMail>(&app), 2, "`weigh` sends `AirMail`");
        assert_eq!(count::<Freight>(&app), 1, "`weigh` sends `Freight`");
    }

    #[test]
    fn nothing_is_shipped_twice() {
        let mut app = sorting_hall();
        arrive(&mut app, "Ada", 3);
        app.update();
        app.update();
        arrive(&mut app, "Grace", 50);
        arrive(&mut app, "", 1);
        app.update();
        app.update();
        app.update();

        let manifest = app.world().resource::<Manifest>();
        assert_eq!(manifest.plane, ["Ada"]);
        assert_eq!(manifest.train, ["Grace"]);
        assert_eq!(manifest.returned_kilos, 1);
    }

    #[test]
    fn every_station_listens_to_its_own_messages() {
        let mut app = sorting_hall();
        // Parcels that join the line halfway, without ever being `Incoming`.
        let world = app.world_mut();
        world.write_message(Accepted { address: "Ada".into(), kilos: 2 });
        world.write_message(AirMail { address: "Linus".into() });
        world.write_message(Freight { address: "Grace".into() });
        world.write_message(Returned { kilos: 4 });
        app.update();

        let manifest = app.world().resource::<Manifest>();
        let mut plane = manifest.plane.clone();
        plane.sort();
        assert_eq!(plane, ["Ada", "Linus"], "`weigh` reads `Accepted`, `dispatch` reads `AirMail`");
        assert_eq!(manifest.train, ["Grace"], "`dispatch` reads `Freight`");
        assert_eq!(manifest.returned_kilos, 4, "`dispatch` reads `Returned`");
    }
}
