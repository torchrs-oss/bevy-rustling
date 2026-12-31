//! schedules3 -- "The Impatient Table"
//!
//! Tonight's Goose Race seats one human and a few clockwork geese. Clockwork geese
//! don't need to think, so nobody wants to watch them play at one turn per frame.
//! When the human has rolled, all the clockwork turns should be over in a blink.
//!
//! A schedule is not tied to the frame. An exclusive system can call
//! `world.run_schedule(..)` as often as it likes, and look at the world in between
//! to decide whether to go on:
//!
//! ```ignore
//! fn deal_all(world: &mut World) {
//!     while !world.resource::<Deck>().is_empty() {
//!         world.run_schedule(DealOneCard);
//!     }
//! }
//! ```
//!
//! Each run is complete: commands are applied, and `Local`s and change detection
//! carry over to the next run. This is how `FixedUpdate` works, too: Bevy runs it
//! zero, one or many times per frame, until it has caught up with the clock.
//!
//! The danger is obvious: a loop that never ends freezes the frame. Always ask
//! what makes it stop.
//!
//! Your mission: finish `run_table`, which runs once per frame. It plays turns
//! until one of these is true:
//! - somebody has won, or
//! - it is a human's turn and `RollButton` is not pressed.
//! A human turn uses up the button press; a clockwork turn leaves it alone.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/app/struct.FixedMain.html

use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;
use std::collections::VecDeque;

/// One turn of the player whose turn it is.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Turn;

const HOME: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Player {
    Human,
    Clockwork,
}

#[derive(Resource)]
struct Table {
    players: Vec<Player>,
    /// Where each player's goose stands.
    squares: Vec<u32>,
    /// Whose turn it is: an index into `players`.
    current: usize,
    winner: Option<usize>,
}

/// True when the human has pressed "ROLL" and that press is not yet used up.
#[derive(Resource, Default)]
struct RollButton(bool);

/// The rolls to come.
#[derive(Resource)]
struct Die(VecDeque<u32>);

fn move_goose(mut table: ResMut<Table>, mut die: ResMut<Die>) {
    let roll = die.0.pop_front().expect("the die is worn out: too many turns were played");
    let current = table.current;
    table.squares[current] += roll;
}

fn check_winner(mut table: ResMut<Table>) {
    if table.squares[table.current] >= HOME {
        table.winner = Some(table.current);
    }
}

fn pass_the_die(mut table: ResMut<Table>) {
    table.current = (table.current + 1) % table.players.len();
}

fn run_table(world: &mut World) {
    loop {
        let table = world.resource::<Table>();
        if table.winner.is_some() {
            return;
        }
        if table.players[table.current] == Player::Human {
            let mut button = world.resource_mut::<RollButton>();
            if !button.0 {
                return;
            }
            button.0 = false;
        }
        world.run_schedule(Turn);
    }
}

fn goose_race(app: &mut App, players: &[Player], rolls: &[u32]) {
    app.insert_resource(Table {
        players: players.to_vec(),
        squares: vec![0; players.len()],
        current: 0,
        winner: None,
    })
    .insert_resource(Die(rolls.iter().copied().collect()))
    .init_resource::<RollButton>()
    .add_systems(Turn, (move_goose, check_winner, pass_the_die).chain())
    .add_systems(Update, run_table);
}

fn main() {
    use Player::*;
    let mut app = App::new();
    goose_race(&mut app, &[Human, Clockwork, Clockwork], &[6, 5, 4, 6, 5, 4, 6, 5, 4, 6]);
    for frame in 1..=4 {
        app.insert_resource(RollButton(true));
        app.update();
        let table = app.world().resource::<Table>();
        println!("frame {frame}: {:?}, winner: {:?}", table.squares, table.winner);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::Player::*;
    use super::*;

    #[derive(Resource, Default)]
    struct TurnsPlayed(u32);

    fn new_game(players: &[Player], rolls: &[u32]) -> App {
        let mut app = App::new();
        goose_race(&mut app, players, rolls);
        app.init_resource::<TurnsPlayed>();
        app.add_systems(Turn, |mut turns: ResMut<TurnsPlayed>| turns.0 += 1);
        app
    }

    #[track_caller]
    fn check(app: &App, squares: &[u32], turns: u32, why: &str) {
        assert_eq!(app.world().resource::<Table>().squares, squares, "{why}");
        assert_eq!(
            app.world().resource::<TurnsPlayed>().0,
            turns,
            "the `Turn` schedule ran the wrong number of times: {why}"
        );
    }

    #[test]
    fn the_table_waits_for_the_human() {
        let mut app = new_game(&[Human, Clockwork], &[1; 8]);
        app.update();
        app.update();
        check(&app, &[0, 0], 0, "nobody pressed the button, so nobody may move");
    }

    #[test]
    fn clockwork_geese_answer_in_the_same_frame() {
        let mut app = new_game(&[Human, Clockwork, Clockwork], &[6, 5, 4, 3, 2, 1, 1, 1]);
        app.insert_resource(RollButton(true));
        app.update();
        check(&app, &[6, 5, 4], 3, "one press: the human and both clockwork geese play");
        app.update();
        check(&app, &[6, 5, 4], 3, "one press is good for one human turn only");
        app.insert_resource(RollButton(true));
        app.update();
        check(&app, &[9, 7, 5], 6, "the second press starts the second round");
    }

    #[test]
    fn a_clockwork_turn_does_not_use_up_the_button() {
        let mut app = new_game(&[Clockwork, Human], &[2, 3, 4, 1, 1, 1]);
        app.insert_resource(RollButton(true));
        app.update();
        check(
            &app,
            &[6, 3],
            3,
            "clockwork, then the human (who had pressed), then clockwork again",
        );
    }

    #[test]
    fn the_game_ends_with_the_winning_turn() {
        let mut app = new_game(&[Clockwork, Clockwork], &[6, 5, 6, 6, 6, 6, 1, 5, 6, 6]);
        app.update();
        check(&app, &[19, 22], 8, "a table of clockwork geese plays on until somebody wins");
    }

    #[test]
    fn nobody_moves_after_the_game_is_won() {
        let mut app = new_game(&[Human, Clockwork], &[20, 1, 1, 1]);
        app.insert_resource(RollButton(true));
        app.update();
        check(&app, &[20, 0], 1, "the human is home: the clockwork goose must not move");
        assert_eq!(app.world().resource::<Table>().winner, Some(0));
        app.insert_resource(RollButton(true));
        app.update();
        check(&app, &[20, 0], 1, "the game is over, whoever presses the button");
    }
}
