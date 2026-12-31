//! systems6 -- "The Grand Chime"
//!
//! The town wants Tock in the clock tower by noon. The apprentice wrote a
//! bell striker, and the compiler threw it straight back:
//!
//! ```text
//! error[E0277]: `...` does not describe a valid system configuration
//! ```
//!
//! That is how Bevy says "this function is not a system". Bevy can only run a
//! function if it knows how to supply *every* parameter from the World:
//! `Query<..>` and `Commands` are fine. A bare `&mut Bell`, a `u32` or a
//! `String` is not, because nobody is there to pass it in. The error shows the
//! function's signature, so check its parameters one by one.
//!
//! To create entities, take `mut commands: Commands` and call
//! `commands.spawn((A, B, C))`.
//!
//! Several systems can share a schedule, listed one at a time or as a tuple:
//! `app.add_systems(Update, (wash, rinse, spin));`. A tuple does not promise
//! any order.
//!
//! Your mission: finish Tock. After assembly there is exactly ONE automaton
//! entity, with a `Hand`, a `Bell` and an `Oil` gauge, all starting at 0.
//! Every frame:
//!
//! * the hand moves forward one hour, and after 11 comes 0 again;
//! * the bell strikes once;
//! * the automaton receives 3 drops of oil (an `oil_can` can do that).
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/index.html

use bevy::prelude::*;

#[derive(Component)]
struct Hand(u32);

#[derive(Component)]
struct Bell {
    strikes: u32,
}

#[derive(Component)]
struct Oil(u32);

/// Builds a system that adds `drops` of oil to every gauge.
fn oil_can(drops: u32) -> impl FnMut(Query<&mut Oil>) {
    move |mut gauges: Query<&mut Oil>| {
        for mut oil in &mut gauges {
            oil.0 += drops;
        }
    }
}

fn strike_bell(mut bells: Query<&mut Bell>) {
    for mut bell in &mut bells {
        bell.strikes += 1;
    }
}

fn build_tock(mut commands: Commands) {
    commands.spawn((Hand(0), Bell { strikes: 0 }, Oil(0)));
}

fn move_hand(mut hands: Query<&mut Hand>) {
    for mut hand in &mut hands {
        hand.0 = (hand.0 + 1) % 12;
    }
}

fn assemble(app: &mut App) {
    app.add_systems(Startup, build_tock);
    app.add_systems(Update, (strike_bell, move_hand, oil_can(3)));
}

fn main() {
    let mut app = App::new();
    assemble(&mut app);
    for _hour in 0..12 {
        app.update();
    }

    let world = app.world_mut();
    for bell in world.query::<&Bell>().iter(world) {
        println!("BONG! The bell has struck {} times.", bell.strikes);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// (hand, bell strikes, oil) of every complete automaton.
    fn automatons(frames: u32) -> Vec<(u32, u32, u32)> {
        let mut app = App::new();
        assemble(&mut app);
        for _ in 0..frames {
            app.update();
        }

        let world = app.world_mut();
        let mut query = world.query::<(&Hand, &Bell, &Oil)>();
        query.iter(world).map(|(h, b, o)| (h.0, b.strikes, o.0)).collect()
    }

    #[test]
    fn tock_keeps_time() {
        assert_eq!(automatons(1), [(1, 1, 3)], "(hand, strikes, oil) after 1 frame");
        assert_eq!(automatons(5), [(5, 5, 15)], "(hand, strikes, oil) after 5 frames");
    }

    #[test]
    fn the_hand_goes_round_the_clock() {
        assert_eq!(automatons(12), [(0, 12, 36)], "after 11 o'clock the hand returns to 0");
        assert_eq!(automatons(14), [(2, 14, 42)], "(hand, strikes, oil) after 14 frames");
    }
}
