//! states3 -- "Lights, Score, Action!"
//!
//! Some jobs must happen **once**, at the moment the screen changes: zeroing
//! the score, saving a record. Bevy has special schedules for that moment:
//!
//! ```ignore
//! app.add_systems(OnEnter(Screen::Playing), setup);    // just arrived
//! app.add_systems(OnExit(Screen::Playing), tidy_up);   // about to leave
//! app.add_systems(
//!     OnTransition { exited: Screen::GameOver, entered: Screen::Playing },
//!     rematch,                                         // only this exact move
//! );
//! ```
//!
//! They run inside `StateTransition`, in the order exit, transition, enter.
//!
//! The last repair person put everything in `Update`, so the score is wiped
//! every single frame.
//!
//! Your mission: run each of the three jobs at the right moment.
//! * `start_round`: each time a game begins.
//! * `save_high_score`: each time a game ends.
//! * `count_rematch`: only when a player goes straight from `GameOver` back
//!   into `Playing`.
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
    GameOver,
}

#[derive(Resource, Default)]
struct Scoreboard {
    score: u32,
    high_score: u32,
    rounds: u32,
    rematches: u32,
}

fn start_round(mut board: ResMut<Scoreboard>) {
    board.score = 0;
    board.rounds += 1;
}

fn save_high_score(mut board: ResMut<Scoreboard>) {
    board.high_score = board.high_score.max(board.score);
}

fn count_rematch(mut board: ResMut<Scoreboard>) {
    board.rematches += 1;
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        .init_resource::<Scoreboard>()
        .add_systems(OnEnter(Screen::Playing), start_round)
        .add_systems(OnExit(Screen::Playing), save_high_score)
        .add_systems(
            OnTransition {
                exited: Screen::GameOver,
                entered: Screen::Playing,
            },
            count_rematch,
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Playing);
    app.update();
    println!("Rounds started: {}", app.world().resource::<Scoreboard>().rounds);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::state::StateTransition;

    fn cabinet() -> App {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, arcade));
        app.update();
        app
    }

    /// Switches screens by running only `StateTransition`, not a whole frame.
    fn go(app: &mut App, screen: Screen) {
        app.world_mut().resource_mut::<NextState<Screen>>().set(screen);
        app.world_mut().run_schedule(StateTransition);
    }

    fn board(app: &App) -> &Scoreboard {
        app.world().resource::<Scoreboard>()
    }

    #[test]
    fn a_round_starts_once_and_the_score_survives() {
        let mut app = cabinet();
        assert_eq!(board(&app).rounds, 0, "no game has started on the attract screen");

        go(&mut app, Screen::Playing);
        assert_eq!(board(&app).rounds, 1, "`start_round` belongs to the switch into `Playing`");
        app.world_mut().resource_mut::<Scoreboard>().score = 500;
        app.update();
        app.update();
        assert_eq!(board(&app).score, 500, "the score must not be wiped during a game");
        assert_eq!(board(&app).rounds, 1, "one game means one round start");
    }

    #[test]
    fn the_high_score_is_saved_when_the_game_ends() {
        let mut app = cabinet();
        go(&mut app, Screen::Playing);
        app.world_mut().resource_mut::<Scoreboard>().score = 900;
        app.update();
        assert_eq!(board(&app).high_score, 0, "save the high score only when the game ends");
        go(&mut app, Screen::GameOver);
        assert_eq!(board(&app).high_score, 900, "the score should be saved by the switch that leaves `Playing`");
    }

    #[test]
    fn only_game_over_to_playing_is_a_rematch() {
        let mut app = cabinet();
        go(&mut app, Screen::Playing); // Attract -> Playing
        go(&mut app, Screen::GameOver);
        app.update();
        assert_eq!(board(&app).rematches, 0, "nobody has asked for a rematch yet");
        go(&mut app, Screen::Attract); // GameOver -> Attract
        assert_eq!(board(&app).rematches, 0, "going back to the title is no rematch");

        go(&mut app, Screen::Playing); // Attract -> Playing
        go(&mut app, Screen::GameOver);
        go(&mut app, Screen::Playing); // GameOver -> Playing
        assert_eq!(board(&app).rematches, 1, "count the rematch during the switch itself");
        app.update();
        assert_eq!(board(&app).rematches, 1, "the switch GameOver -> Playing is exactly one rematch");
        assert_eq!(board(&app).rounds, 3);
    }
}
