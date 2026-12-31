//! states1 -- "Insert Coin"
//!
//! Welcome to the arcade! An old cabinet is either showing off (the attract
//! screen) or being played. Code that asks "which screen are we on?" all over
//! the place gets messy, so Bevy has **states**:
//!
//! ```ignore
//! #[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
//! enum Screen { #[default] Attract, Playing }
//!
//! app.init_state::<Screen>();                      // start in the #[default]
//! fn read(state: Res<State<Screen>>) { state.get(); }        // where are we?
//! fn go(mut next: ResMut<NextState<Screen>>) { next.set(Screen::Playing); }
//! app.add_systems(Update, demo.run_if(in_state(Screen::Attract)));
//! ```
//!
//! `State<S>` holds the current state. You never edit it: you put a request in
//! `NextState<S>` and Bevy performs the switch. `in_state(..)` is a ready-made
//! run condition. (States need `StatesPlugin`, part of `DefaultPlugins`.)
//!
//! Your mission: the cabinet has no state machine, ignores coins, and keeps
//! blinking "INSERT COIN" even during a game. Fix all three.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/states.rs

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Attract,
    Playing,
}

/// Coins waiting in the slot.
#[derive(Resource, Default)]
struct CoinSlot(u32);

/// How many times the "INSERT COIN" sign has blinked.
#[derive(Resource, Default)]
struct Blinks(u32);

fn blink_insert_coin(mut blinks: ResMut<Blinks>) {
    blinks.0 += 1;
}

fn accept_coin(mut slot: ResMut<CoinSlot>, mut next: ResMut<NextState<Screen>>) {
    if slot.0 > 0 {
        slot.0 -= 1;
        // TODO: ask the state machine to switch to the `Playing` screen.
    }
}

fn arcade(app: &mut App) {
    // TODO: the cabinet never sets up its `Screen` state.
    app.init_resource::<CoinSlot>()
        .init_resource::<Blinks>()
        // TODO: the sign should only blink on the attract screen.
        .add_systems(Update, (blink_insert_coin, accept_coin));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.update();
    app.world_mut().resource_mut::<CoinSlot>().0 = 1;
    app.update();
    app.update();
    println!("Now showing: {:?}", app.world().resource::<State<Screen>>().get());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn cabinet() -> App {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, arcade));
        assert!(
            app.world().contains_resource::<State<Screen>>(),
            "the cabinet has no `State<Screen>`: was the state initialised?"
        );
        app
    }

    fn screen(app: &App) -> Screen {
        *app.world()
            .get_resource::<State<Screen>>()
            .expect("the cabinet has no `State<Screen>`: was the state initialised?")
            .get()
    }

    fn blinks(app: &App) -> u32 {
        app.world().resource::<Blinks>().0
    }

    #[test]
    fn without_a_coin_the_cabinet_stays_in_attract_mode() {
        let mut app = cabinet();
        app.update();
        app.update();
        assert_eq!(screen(&app), Screen::Attract);
        assert_eq!(blinks(&app), 2, "the sign should blink every frame in attract mode");
    }

    #[test]
    fn a_coin_starts_the_game_and_stops_the_blinking() {
        let mut app = cabinet();
        app.update();
        app.world_mut().resource_mut::<CoinSlot>().0 = 1;
        app.update(); // the coin is read
        app.update(); // the switch happens
        assert_eq!(screen(&app), Screen::Playing, "a coin should start the game");
        assert!(
            app.world().contains_resource::<bevy::state::state::PreviousState<Screen>>(),
            "don't overwrite `State`: ask through `NextState`, so Bevy performs a real transition"
        );
        assert_eq!(app.world().resource::<CoinSlot>().0, 0, "the coin should be used up");

        let before = blinks(&app);
        app.update();
        app.update();
        assert_eq!(blinks(&app), before, "\"INSERT COIN\" must not blink during a game");
    }
}
