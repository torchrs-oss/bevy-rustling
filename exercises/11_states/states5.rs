//! states5 -- "The Sticky Coin"
//!
//! A coin is jammed in the slot, so the cabinet asks for `Playing` on every
//! frame. Now the game restarts sixty times a second! Meanwhile the RESTART
//! button, which *should* restart the game, does nothing at all.
//!
//! In Bevy you can transition to the state you are already in, and there are
//! two ways to ask:
//!
//! * `next.set(s)`: always a transition. If `s` is the current state, you leave
//!   it and enter it again: `OnExit`, `OnEnter` and `DespawnOnExit` all fire.
//! * `next.set_if_different(s)`: a transition only if `s` differs from the
//!   current state. Otherwise nothing happens.
//!
//! Your mission: the coin slot must start a game without ever restarting one,
//! and RESTART must give a fresh round.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/state/state/enum.NextState.html

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Attract,
    Playing,
}

/// `true` for as long as the coin is stuck in the slot.
#[derive(Resource, Default)]
struct CoinSensor(bool);

#[derive(Resource, Default)]
struct RestartButton(bool);

#[derive(Resource, Default)]
struct Game {
    score: u32,
    rounds: u32,
}

fn new_round(mut game: ResMut<Game>) {
    game.score = 0;
    game.rounds += 1;
}

fn coin_slot(sensor: Res<CoinSensor>, mut next: ResMut<NextState<Screen>>) {
    if sensor.0 {
        // TODO: is this the right way to ask, with a coin stuck in here?
        next.set(Screen::Playing);
    }
}

fn restart_button(button: Res<RestartButton>, mut next: ResMut<NextState<Screen>>) {
    if button.0 {
        // TODO: and why does RESTART do nothing?
        next.set_if_different(Screen::Playing);
    }
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        .init_resource::<CoinSensor>()
        .init_resource::<RestartButton>()
        .init_resource::<Game>()
        .add_systems(OnEnter(Screen::Playing), new_round)
        .add_systems(Update, (coin_slot, restart_button));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.world_mut().resource_mut::<CoinSensor>().0 = true;
    for _ in 0..60 {
        app.update();
    }
    println!("Rounds started in one second: {}", app.world().resource::<Game>().rounds);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn cabinet_with_jammed_coin() -> App {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, arcade));
        app.update();
        app.world_mut().resource_mut::<CoinSensor>().0 = true;
        app.update();
        app.update();
        app
    }

    fn game(app: &App) -> &Game {
        app.world().resource::<Game>()
    }

    #[test]
    fn a_jammed_coin_starts_only_one_round() {
        let mut app = cabinet_with_jammed_coin();
        assert_eq!(*app.world().resource::<State<Screen>>().get(), Screen::Playing);
        app.world_mut().resource_mut::<Game>().score = 70;
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(game(&app).rounds, 1, "the jammed coin keeps restarting the game");
        assert_eq!(game(&app).score, 70, "the score was wiped in mid game");
    }

    #[test]
    fn restart_gives_a_fresh_round() {
        let mut app = cabinet_with_jammed_coin();
        app.world_mut().resource_mut::<Game>().score = 70;
        let rounds = game(&app).rounds;
        // Scenery that belongs to the current round.
        let scenery = app.world_mut().spawn(DespawnOnExit(Screen::Playing)).id();

        app.world_mut().resource_mut::<RestartButton>().0 = true;
        app.update(); // the button is read
        app.world_mut().resource_mut::<RestartButton>().0 = false;
        app.update(); // the transition happens
        app.update();

        assert_eq!(game(&app).rounds, rounds + 1, "RESTART should start one new round");
        assert_eq!(game(&app).score, 0, "a new round starts from zero");
        assert!(
            app.world().get_entity(scenery).is_err(),
            "RESTART must really leave `Playing` and enter it again, not just edit `Game`"
        );
    }
}
