//! messages3 -- "Closed for Lunch"
//!
//! Letters drop through the slot all day, but the postman only makes his round
//! while the post office is open. Somehow mail keeps vanishing over lunch.
//!
//! Messages are not stored forever. Once per frame, at the start of the frame
//! (in the `First` schedule), Bevy throws the old ones away: a message can be
//! read during the frame it was written in and during the next one. Then it is
//! gone, whether anybody read it or not.
//!
//! A reader that runs every frame never misses anything. A reader whose system
//! is switched off by `run_if` does: a bookmark cannot bring back a message
//! that has already been thrown away.
//!
//! (With `TimePlugin`, part of `MinimalPlugins`, Bevy also waits for a
//! `FixedUpdate` step before it throws messages away. This app has no clock.)
//!
//! Your mission: the postman still delivers only while the office is open, but
//! not a single letter may get lost. Somebody must take the mail in all day.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/message/struct.Messages.html

use bevy::prelude::*;

#[derive(Message)]
struct Letter {
    to: String,
}

#[derive(Resource, Default)]
struct OfficeOpen(bool);

/// Somewhere to keep letters for as long as we like.
#[derive(Resource, Default)]
struct Sack(Vec<String>);

#[derive(Resource, Default)]
struct Delivered(Vec<String>);

fn office_is_open(open: Res<OfficeOpen>) -> bool {
    open.0
}

// Runs every frame, so no letter expires unread.
fn collect_letters(mut slot: MessageReader<Letter>, mut sack: ResMut<Sack>) {
    for letter in slot.read() {
        sack.0.push(letter.to.clone());
    }
}

fn deliver_sack(mut sack: ResMut<Sack>, mut delivered: ResMut<Delivered>) {
    delivered.0.append(&mut sack.0);
}

struct PostOfficePlugin;

impl Plugin for PostOfficePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Letter>()
            .init_resource::<OfficeOpen>()
            .init_resource::<Sack>()
            .init_resource::<Delivered>()
            .add_systems(
                Update,
                (collect_letters, deliver_sack.run_if(office_is_open)).chain(),
            );
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(PostOfficePlugin);
    app.world_mut().write_message(Letter { to: "Ada".into() });
    for _ in 0..3 {
        app.update(); // lunch break
    }
    app.world_mut().resource_mut::<OfficeOpen>().0 = true;
    app.update();
    println!("Delivered to: {:?}", app.world().resource::<Delivered>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn post(app: &mut App, to: &str) {
        app.world_mut().write_message(Letter { to: to.to_string() });
    }

    fn set_open(app: &mut App, open: bool) {
        app.world_mut().resource_mut::<OfficeOpen>().0 = open;
    }

    fn delivered(app: &App) -> &[String] {
        &app.world().resource::<Delivered>().0
    }

    #[test]
    fn no_letter_is_lost_over_lunch() {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin);

        for name in ["Ada", "Grace", "Linus"] {
            post(&mut app, name);
            app.update();
            app.update();
            app.update();
        }
        assert!(delivered(&app).is_empty(), "nothing is delivered while closed");

        set_open(&mut app, true);
        app.update();
        assert_eq!(
            delivered(&app),
            ["Ada", "Grace", "Linus"],
            "every letter posted over lunch must be delivered after opening"
        );
        assert!(
            app.world().resource::<Messages<Letter>>().is_empty(),
            "old messages should still expire: register `Letter` with `add_message` and \
             keep the mail somewhere else"
        );
    }

    #[test]
    fn the_office_can_close_again() {
        let mut app = App::new();
        app.add_plugins(PostOfficePlugin);

        set_open(&mut app, true);
        post(&mut app, "Ada");
        app.update();
        assert_eq!(delivered(&app), ["Ada"], "open office, same-frame delivery");

        set_open(&mut app, false);
        post(&mut app, "Grace");
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(delivered(&app), ["Ada"], "nothing is delivered while closed");
        assert!(
            app.world().resource::<Messages<Letter>>().is_empty(),
            "old messages should expire, even over lunch: register `Letter` with \
             `add_message` and take the mail in all day"
        );

        set_open(&mut app, true);
        app.update();
        app.update();
        assert_eq!(delivered(&app), ["Ada", "Grace"], "once each, none lost");
    }
}
