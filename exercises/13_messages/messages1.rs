//! messages1 -- "The First Delivery"
//!
//! The village post office opens today. One clerk drops letters into the
//! pneumatic tube, another one pulls them out at the far end and delivers them.
//!
//! In Bevy that tube is a *message*: data that one system writes and other
//! systems read, without the two knowing about each other. You need three things:
//!
//! ```ignore
//! #[derive(Message)]                     // 1. a message type
//! struct Ping;
//! app.add_message::<Ping>();             // 2. register it with the App
//! fn send(mut w: MessageWriter<Ping>) { w.write(Ping); }          // 3. write...
//! fn receive(mut r: MessageReader<Ping>) { for _ping in r.read() {} }  // ...and read
//! ```
//!
//! `read()` hands you a `&Ping` for every message this reader has not seen yet.
//!
//! Your mission: make `Letter` a message, register it, and deliver the mail.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/message.rs

use bevy::prelude::*;

// TODO: `Letter` must be a message.
#[derive(Debug)]
struct Letter {
    to: String,
}

/// Names on the letters still waiting at the counter.
#[derive(Resource, Default)]
struct Outbox(Vec<String>);

/// Names of everyone who has received a letter.
#[derive(Resource, Default)]
struct Delivered(Vec<String>);

fn post_letters(mut outbox: ResMut<Outbox>, mut tube: MessageWriter<Letter>) {
    for to in outbox.0.drain(..) {
        tube.write(Letter { to });
    }
}

fn deliver_letters(mut tube: MessageReader<Letter>, mut delivered: ResMut<Delivered>) {
    // TODO: record the addressee of every new letter in `delivered`.
}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        // TODO: the app has to be told about the `Letter` message.
        app.init_resource::<Outbox>()
            .init_resource::<Delivered>()
            .add_systems(Update, (post_letters, deliver_letters).chain());
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    app.world_mut().resource_mut::<Outbox>().0 = vec!["Ada".into(), "Grace".into()];
    app.update();
    println!("Delivered to: {:?}", app.world().resource::<Delivered>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn post_office() -> App {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin);
        app
    }

    #[test]
    fn letters_from_the_counter_arrive() {
        let mut app = post_office();
        app.world_mut().resource_mut::<Outbox>().0 = vec!["Ada".into(), "Grace".into()];
        app.update();
        assert_eq!(
            app.world().resource::<Delivered>().0,
            ["Ada", "Grace"],
            "both letters should be delivered, in the order they were posted"
        );
    }

    #[test]
    fn letters_from_anywhere_arrive_exactly_once() {
        let mut app = post_office();
        app.world_mut()
            .write_message(Letter { to: "Linus".into() })
            .expect("the `Letter` message is not registered");
        app.update();
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<Delivered>().0,
            ["Linus"],
            "a letter dropped straight into the tube is delivered, and only once"
        );
        assert!(
            app.world().resource::<Messages<Letter>>().is_empty(),
            "old letters should be thrown away: register `Letter` with `add_message`"
        );
    }
}
