//! sokoban4 -- "Closing Time"
//!
//! Crates slide, walls hold, and the keeper has worked all night, because nothing in
//! the game ever says "well done, go home". This is the last piece: winning.
//!
//! Each tool from Part II gets the job it is best at:
//!
//! ```text
//! Move (message) -> move_keeper -> detect_win -> Solved (event) -> on_solved -> Phase
//! ```
//!
//! * `Move` is a *message*: a queue of orders, handled when the system gets to them.
//! * `Solved` is an *event*: it happens at one moment, and observers react right there.
//!   Anyone can listen (fanfare, high scores) without `detect_win` knowing about it.
//! * `Phase` is a *state*: it lasts, and it decides which systems run at all.
//!
//! The rules of winning:
//!
//! 1. The level is solved when every goal has a crate on it. Spare crates don't matter.
//!    A warehouse without any goals is never solved.
//! 2. `Solved` is triggered in the same frame as the winning push, exactly once, and
//!    reports how many steps the keeper took. A refused step is not a step.
//! 3. `Solved` leads to `Phase::Solved`, and from then on the keeper ignores all orders.
//!
//! Your mission: work through the four TODOs, then watch the tests play a real level.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observers.rs
//! and https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/states.rs

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

/// A square in the warehouse. `x` grows to the right, `y` grows downwards.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pos {
    x: i32,
    y: i32,
}

/// The parent of everything in the level.
#[derive(Component)]
struct Warehouse;

#[derive(Component)]
struct Wall;

#[derive(Component)]
struct Keeper;

#[derive(Component)]
struct Crate;

#[derive(Component)]
struct Goal;

/// The level, as text.
#[derive(Resource)]
struct Level(&'static str);

/// How many steps the keeper has really taken.
#[derive(Resource, Default)]
struct Steps(u32);

/// Triggered once, at the moment the last goal is covered.
#[derive(Event)]
struct Solved {
    steps: u32,
}

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
enum Phase {
    #[default]
    Playing,
    Solved,
}

fn load_level(mut commands: Commands, level: Res<Level>) {
    let warehouse = commands.spawn(Warehouse).id();
    for (y, row) in level.0.lines().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let pos = Pos { x: x as i32, y: y as i32 };
            let inside = ChildOf(warehouse);
            if symbol == '#' {
                commands.spawn((Wall, pos, inside.clone()));
            }
            if matches!(symbol, '@' | '+') {
                commands.spawn((Keeper, pos, inside.clone()));
            }
            if matches!(symbol, '$' | '*') {
                commands.spawn((Crate, pos, inside.clone()));
            }
            if matches!(symbol, '.' | '+' | '*') {
                commands.spawn((Goal, pos, inside.clone()));
            }
        }
    }
}

/// "Please take one step this way." Somebody else decides who sends these.
#[derive(Message, Debug, Clone, Copy)]
enum Move {
    Up,
    Down,
    Left,
    Right,
}

impl Pos {
    /// The neighbouring square in the given direction.
    fn step(self, direction: Move) -> Pos {
        let Pos { x, y } = self;
        match direction {
            Move::Up => Pos { x, y: y - 1 },
            Move::Down => Pos { x, y: y + 1 },
            Move::Left => Pos { x: x - 1, y },
            Move::Right => Pos { x: x + 1, y },
        }
    }
}

fn move_keeper(
    mut moves: MessageReader<Move>,
    mut keeper: Single<&mut Pos, With<Keeper>>,
    mut crates: Query<&mut Pos, (With<Crate>, Without<Keeper>)>,
    walls: Query<&Pos, (With<Wall>, Without<Keeper>, Without<Crate>)>,
    mut steps: ResMut<Steps>,
) {
    for direction in moves.read() {
        let target = keeper.step(*direction);
        if walls.iter().any(|wall| *wall == target) {
            continue;
        }
        let beyond = target.step(*direction);
        let blocked = walls.iter().any(|wall| *wall == beyond)
            || crates.iter().any(|other| *other == beyond);
        if let Some(mut pushed) = crates.iter_mut().find(|pos| **pos == target) {
            if blocked {
                continue;
            }
            *pushed = beyond;
        }
        **keeper = target;
        steps.0 += 1;
    }
}

fn detect_win(
    mut commands: Commands,
    goals: Query<&Pos, With<Goal>>,
    crates: Query<&Pos, With<Crate>>,
    steps: Res<Steps>,
) {
    let covered = |goal: &Pos| crates.iter().any(|pos| pos == goal);
    if !goals.is_empty() && goals.iter().all(covered) {
        commands.trigger(Solved { steps: steps.0 });
    }
}

fn on_solved(_solved: On<Solved>, mut next: ResMut<NextState<Phase>>) {
    next.set(Phase::Solved);
}

/// The whole game, as a plugin. It expects `StatesPlugin` to be there already.
fn sokoban(app: &mut App) {
    app.add_message::<Move>()
        .init_resource::<Steps>()
        .init_state::<Phase>()
        .add_systems(Startup, load_level)
        .add_systems(
            Update,
            (move_keeper, detect_win).chain().run_if(in_state(Phase::Playing)),
        )
        .add_observer(on_solved);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Level("######\n#@$ .#\n######\n"));
    app.add_plugins((StatesPlugin, sokoban));
    app.add_observer(|solved: On<Solved>| println!("Solved in {} steps!", solved.steps));
    for _ in 0..3 {
        app.world_mut().write_message(Move::Right);
        app.update();
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// The step count of every `Solved` event so far.
    #[derive(Resource, Default)]
    struct Fanfares(Vec<u32>);

    fn squares<T: Component>(world: &mut World) -> Vec<Pos> {
        let mut query = world.query_filtered::<&Pos, With<T>>();
        let mut squares: Vec<Pos> = query.iter(world).copied().collect();
        squares.sort();
        squares
    }

    /// Draws the world with the level symbols. `?` marks an impossible pile-up.
    fn render(world: &mut World) -> String {
        let walls = squares::<Wall>(world);
        let keepers = squares::<Keeper>(world);
        let crates = squares::<Crate>(world);
        let goals = squares::<Goal>(world);
        let width = walls.iter().map(|p| p.x + 1).max().unwrap_or(0);
        let height = walls.iter().map(|p| p.y + 1).max().unwrap_or(0);
        let mut picture = String::new();
        for y in 0..height {
            for x in 0..width {
                let count = |v: &[Pos]| v.iter().filter(|p| **p == Pos { x, y }).count();
                picture.push(match (count(&walls), count(&keepers), count(&crates), count(&goals)) {
                    (0, 0, 0, 0) => ' ',
                    (1, 0, 0, 0) => '#',
                    (0, 1, 0, 0) => '@',
                    (0, 1, 0, 1) => '+',
                    (0, 0, 1, 0) => '$',
                    (0, 0, 1, 1) => '*',
                    (0, 0, 0, 1) => '.',
                    _ => '?',
                });
            }
            picture.push('\n');
        }
        picture
    }

    #[track_caller]
    fn assert_board(app: &mut App, expected: &str, rule: &str) {
        let actual = render(app.world_mut());
        let legend = if actual.contains('?') {
            "(? = two things on one square that cannot share it, e.g. keeper and crate)\n"
        } else {
            ""
        };
        assert!(actual == expected, "{rule}\n\nexpected:\n{expected}\nbut the warehouse is:\n{actual}{legend}");
    }

    fn warehouse(level: &'static str) -> App {
        let mut app = App::new();
        app.insert_resource(Level(level)).add_plugins((StatesPlugin, sokoban));
        app.init_resource::<Fanfares>();
        app.add_observer(|solved: On<Solved>, mut fanfares: ResMut<Fanfares>| {
            fanfares.0.push(solved.steps);
        });
        app.update();
        app
    }

    /// Sends one message per frame.
    fn play(app: &mut App, moves: &[Move]) {
        for step in moves {
            app.world_mut().write_message(*step);
            app.update();
        }
    }

    fn fanfares(app: &App) -> &[u32] {
        &app.world().resource::<Fanfares>().0
    }

    fn phase(app: &App) -> Phase {
        *app.world().resource::<State<Phase>>().get()
    }

    #[test]
    fn a_complete_game() {
        use Move::*;
        let mut app = warehouse("######\n#@ . #\n# $$ #\n# .  #\n######\n");

        play(&mut app, &[Down, Right]);
        let refused = "######\n#  . #\n#@$$ #\n# .  #\n######\n";
        assert_board(&mut app, refused, "shoving two crates at once must be refused");

        play(&mut app, &[Up, Right, Down, Down]);
        let refused = "######\n#  . #\n# @$ #\n# *  #\n######\n";
        assert_board(&mut app, refused, "shoving a crate into the wall must be refused");
        assert!(fanfares(&app).is_empty(), "one goal is still empty: too early to celebrate");

        play(&mut app, &[Up, Right, Right, Down, Down, Left]);
        assert!(fanfares(&app).is_empty(), "one goal is still empty: too early to celebrate");
        play(&mut app, &[Up]);
        let solved = "######\n#  * #\n#  @ #\n# *  #\n######\n";
        assert_board(&mut app, solved, "both crates should be home");
        assert_eq!(
            fanfares(&app),
            [11],
            "`Solved` should fire in the frame of the winning push, with 11 steps \
             (13 orders, 2 of them refused)"
        );

        play(&mut app, &[Down, Left, Up]);
        assert_eq!(phase(&app), Phase::Solved, "`Solved` should lead to Phase::Solved");
        assert_board(&mut app, solved, "after closing time the keeper ignores all orders");
        assert_eq!(fanfares(&app).len(), 1, "`Solved` should fire exactly once");
    }

    #[test]
    fn standing_on_a_goal_is_not_enough() {
        let mut app = warehouse("######\n#@.$ #\n######\n");
        play(&mut app, &[Move::Right]);
        assert_board(&mut app, "######\n# +$ #\n######\n", "the keeper may stand on a goal");
        assert!(fanfares(&app).is_empty(), "a goal needs a crate, not a keeper");
        assert_eq!(phase(&app), Phase::Playing);
    }

    #[test]
    fn spare_crates_do_not_matter() {
        let mut app = warehouse("#######\n#$@$. #\n#######\n");
        play(&mut app, &[Move::Right]);
        assert_eq!(fanfares(&app), [1], "every goal is covered, the other crate is a spare");
    }

    #[test]
    fn the_order_is_not_left_to_luck() {
        use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings};
        let mut app = App::new();
        app.insert_resource(Level("")).add_plugins((StatesPlugin, sokoban));
        // Ask Bevy to reject two systems that touch the same data in no fixed order.
        let mut update = app.world_mut().resource_mut::<Schedules>().remove(Update).unwrap();
        update.set_build_settings(ScheduleBuildSettings {
            ambiguity_detection: LogLevel::Error,
            ..default()
        });
        let ordered = update.initialize(app.world_mut()).is_ok();
        assert!(ordered, "it must be guaranteed that detect_win runs after move_keeper");
    }

    #[test]
    fn the_event_is_what_closes_the_warehouse() {
        let mut app = warehouse("#####\n#@  #\n#####\n");
        app.world_mut().trigger(Solved { steps: 0 });
        app.update();
        assert_eq!(
            phase(&app),
            Phase::Solved,
            "the observer `on_solved` should move to Phase::Solved whenever `Solved` is triggered"
        );
    }

    #[test]
    fn no_goals_no_glory() {
        let mut app = warehouse("#####\n#@$ #\n#####\n");
        play(&mut app, &[Move::Right]);
        assert!(fanfares(&app).is_empty(), "a warehouse without goals cannot be solved");
        assert_eq!(phase(&app), Phase::Playing);
    }
}
