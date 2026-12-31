//! messages4 -- "Next Day Delivery"
//!
//! The post office promises same-day delivery: a parcel handed in at the counter
//! is stamped, sorted and on a doorstep within one frame. Customers complain that
//! it takes days.
//!
//! A reader only sees what has been written *so far*. If it runs before the
//! writer, it finds nothing now and picks the message up next frame. Nothing is
//! lost (see messages3), but each badly ordered hop costs one frame of delay.
//!
//! ```text
//! writer, then reader  ->  delivered in the same frame
//! reader, then writer  ->  delivered one frame late
//! ```
//!
//! And if you declare no order at all, Bevy may pick either one. The tests are
//! strict about that: two systems that share messages without a declared order
//! are reported as an error.
//!
//! Your mission: order the three stations so a parcel makes it in one frame.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs

use bevy::prelude::*;

/// Handed in at the counter.
#[derive(Message)]
struct Accepted(u32);

/// Sorted and ready for the van.
#[derive(Message)]
struct Sorted(u32);

/// Parcel numbers waiting at the counter.
#[derive(Resource, Default)]
struct Queue(Vec<u32>);

#[derive(Resource, Default)]
struct Doorsteps(Vec<u32>);

fn counter(mut queue: ResMut<Queue>, mut accepted: MessageWriter<Accepted>) {
    for number in queue.0.drain(..) {
        accepted.write(Accepted(number));
    }
}

fn sorter(mut accepted: MessageReader<Accepted>, mut sorted: MessageWriter<Sorted>) {
    for parcel in accepted.read() {
        sorted.write(Sorted(parcel.0));
    }
}

fn courier(mut sorted: MessageReader<Sorted>, mut doorsteps: ResMut<Doorsteps>) {
    for parcel in sorted.read() {
        doorsteps.0.push(parcel.0);
    }
}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Accepted>()
            .add_message::<Sorted>()
            .init_resource::<Queue>()
            .init_resource::<Doorsteps>()
            // TODO: somebody drew up this rota backwards.
            .add_systems(Update, (courier, sorter).chain())
            .add_systems(Update, counter.after(sorter));
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    app.world_mut().resource_mut::<Queue>().0 = vec![1, 2, 3];
    app.update();
    println!("After one frame: {:?}", app.world().resource::<Doorsteps>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};

    fn strict_post_office() -> App {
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

    #[test]
    fn parcels_arrive_the_same_frame() {
        let mut app = strict_post_office();
        for day in [vec![1, 2], vec![3]] {
            let mut expected = app.world().resource::<Doorsteps>().0.clone();
            expected.extend(&day);
            app.world_mut().resource_mut::<Queue>().0 = day;
            app.update();
            assert_eq!(
                app.world().resource::<Doorsteps>().0,
                expected,
                "parcels handed in this frame should be on the doorstep this frame"
            );
        }
    }

    #[test]
    fn the_stations_still_talk_through_messages() {
        let mut app = strict_post_office();
        app.world_mut().write_message(Accepted(7));
        app.world_mut().write_message(Sorted(8));
        app.update();
        app.update();
        let mut doorsteps = app.world().resource::<Doorsteps>().0.clone();
        doorsteps.sort();
        assert_eq!(
            doorsteps,
            [7, 8],
            "the sorter reads `Accepted` and the courier reads `Sorted`, each parcel once"
        );
    }
}
