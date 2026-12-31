//! one_shot5 -- "Card Declined"
//!
//! The machine takes cards now. A swipe arrives as text, `"card:cents"`. If the
//! strip is scratched, or the card is unknown, the whole machine crashes and has to
//! be rebooted by a man with a van.
//!
//! A system may return `Result` (from Bevy's prelude, short for
//! `Result<(), BevyError>`). Then `?` works in it, on any normal error type.
//! `.context("..")` adds a note about what you were trying to do. It also works on an
//! `Option`, turning `None` into an error:
//!
//! ```ignore
//! fn read_dial(dials: Query<&Dial>) -> Result {
//!     let dial = dials.iter().next().context("no dial installed")?;
//!     let volts: u32 = dial.text.parse().context("cannot read the dial")?;
//!     Ok(())
//! }
//! ```
//!
//! Who gets the error? If you run the system yourself, it is in the `Result` of that
//! call, as `RegisteredSystemError::Failed`. If a schedule runs it, Bevy's error
//! handler gets it, and that one panics unless told otherwise (see the next puzzle).
//!
//! Your mission: replace every `unwrap` by an error that explains itself.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/error_handling.rs

use bevy::prelude::*;

#[derive(Component)]
struct Card(u32);

/// Money on the card, in cents.
#[derive(Component)]
struct Balance(u32);

/// Takes the money for one swipe off the card.
// TODO: return a `Result`, and report each problem with the message next to it. Do not
// throw away the original error where there is one.
fn charge_card(In(swipe): In<String>, mut cards: Query<(&Card, &mut Balance)>) {
    // "unreadable strip"
    let (number, cents) = swipe.split_once(':').unwrap();
    // "bad card number"
    let number: u32 = number.parse().unwrap();
    // "bad amount"
    let cents: u32 = cents.parse().unwrap();
    // "unknown card"
    let (_, mut balance) = cards.iter_mut().find(|(card, _)| card.0 == number).unwrap();
    // "not enough money"
    balance.0 = balance.0.checked_sub(cents).unwrap();
}

fn main() {
    let mut world = World::new();
    world.spawn((Card(7), Balance(500)));
    for swipe in ["7:120", "7:lots", "8:120", "7:900"] {
        match world.run_system_cached_with::<_, (), _, _>(charge_card, swipe.to_string()) {
            Ok(()) => println!("{swipe:8} thank you!"),
            Err(error) => println!("{swipe:8} {error}"),
        }
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RegisteredSystemError;
    use std::num::ParseIntError;

    fn build() -> (World, Entity) {
        let mut world = World::new();
        world.spawn((Card(3), Balance(1000)));
        let card = world.spawn((Card(7), Balance(500))).id();
        (world, card)
    }

    fn swipe(world: &mut World, text: &str) -> Result {
        match world.run_system_cached_with::<_, (), _, _>(charge_card, text.to_string()) {
            Ok(()) => Ok(()),
            Err(RegisteredSystemError::Failed(error)) => Err(error),
            Err(other) => panic!("`charge_card` could not run at all: {other}"),
        }
    }

    /// Swipes a bad card, and checks the complaint and that no money was taken.
    fn declined(text: &str, message: &str) -> BevyError {
        let (mut world, card) = build();
        let Err(error) = swipe(&mut world, text) else {
            panic!("the swipe {text:?} should be an error, but it was accepted");
        };
        assert!(
            error.to_string().contains(message),
            "the swipe {text:?} should be declined with {message:?}, not with: {error}"
        );
        assert_eq!(world.get::<Balance>(card).unwrap().0, 500, "no money should be taken");

        swipe(&mut world, "7:120").expect("the next customer should be served as usual");
        assert_eq!(world.get::<Balance>(card).unwrap().0, 380, "120 should be taken from 500");
        error
    }

    #[test]
    fn good_cards_are_charged() {
        let (mut world, card) = build();
        swipe(&mut world, "7:120").expect("a good card should be accepted");
        swipe(&mut world, "7:380").expect("spending the last cent is fine");
        swipe(&mut world, "3:120").expect("the other card has its own balance");
        assert_eq!(world.get::<Balance>(card).unwrap().0, 0);
    }

    #[test]
    fn scratched_cards_are_declined() {
        declined("7", "unreadable strip");
    }

    #[test]
    fn nonsense_numbers_are_declined() {
        for (text, message) in [("seven:120", "bad card number"), ("7:lots", "bad amount")] {
            assert!(
                declined(text, message).is::<ParseIntError>(),
                "{message:?} should be a note on the original error, not replace it"
            );
        }
    }

    #[test]
    fn unknown_and_empty_cards_are_declined() {
        declined("8:120", "unknown card");
        declined("7:501", "not enough money");
    }
}
