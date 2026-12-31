//! schedules2 -- "The Referee Nobody Called"
//!
//! The Goose Race has a referee. She checks the board after the players have
//! moved (`Update`) and before the scoreboard is painted (`PostUpdate`). Her
//! systems are in a schedule of her own, `Referee`, and yet geese are cheating
//! freely: she never shows up, and nothing even warns you about it.
//!
//! Every frame, Bevy goes through a list of schedule labels and runs them in turn.
//! That list is a resource, `MainScheduleOrder`:
//!
//! ```text
//! first frame only:  PreStartup, Startup, PostStartup
//! every frame:       First, PreUpdate, RunFixedMainLoop, Update, SpawnScene,
//!                    PostUpdate, Last
//! ```
//!
//! `app.add_systems(MyLabel, ..)` creates the schedule, but does not put its label
//! on the list. You do that with the methods of the resource:
//!
//! ```ignore
//! let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
//! order.insert_after(First, MyLabel);              // the every-frame list
//! order.insert_startup_after(Startup, MyOther);    // the first-frame list
//! ```
//!
//! There are `insert_before` and `insert_startup_before` as well. Do it while you
//! build the app: during a frame the resource is in use and not in the world.
//! (`FixedMainScheduleOrder` does the same for the `FixedUpdate` family.)
//!
//! Your mission: call the referee every frame, and give the game a startup
//! schedule of its own for unboxing, between `PreStartup` and `Startup`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_schedule.rs

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

/// Runs once per frame, after `Update` and before `PostUpdate`.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Referee;

/// Runs once, between `PreStartup` and `Startup`.
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Unboxing;

/// The number of squares on the board.
#[derive(Resource)]
struct Board(u32);

#[derive(Component)]
struct Goose {
    square: u32,
}

#[derive(Resource, Default)]
struct Scoreboard(Vec<u32>);

fn unpack_board(mut commands: Commands) {
    commands.insert_resource(Board(20));
}

/// The geese line up, but only if there is a board to stand on.
fn line_up(mut commands: Commands, board: Option<Res<Board>>) {
    if board.is_some() {
        commands.spawn(Goose { square: 0 });
    }
}

/// This goose is in a hurry.
fn waddle(mut geese: Query<&mut Goose>) {
    for mut goose in &mut geese {
        goose.square += 15;
    }
}

/// No goose may leave the board.
fn call_back_runaways(board: Res<Board>, mut geese: Query<&mut Goose>) {
    for mut goose in &mut geese {
        goose.square = goose.square.min(board.0);
    }
}

fn paint_scoreboard(geese: Query<&Goose>, mut scoreboard: ResMut<Scoreboard>) {
    scoreboard.0 = geese.iter().map(|goose| goose.square).collect();
}

fn goose_race(app: &mut App) {
    app.init_resource::<Scoreboard>()
        .add_systems(Unboxing, unpack_board)
        .add_systems(Startup, line_up)
        .add_systems(Update, waddle)
        .add_systems(Referee, call_back_runaways)
        .add_systems(PostUpdate, paint_scoreboard);
    let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
    order.insert_after(Update, Referee);
    order.insert_startup_after(PreStartup, Unboxing);
}

fn main() {
    let mut app = App::new();
    goose_race(&mut app);
    for _ in 0..3 {
        app.update();
        println!("Scoreboard: {:?}", app.world().resource::<Scoreboard>().0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Diary(Vec<&'static str>);

    fn note(what: &'static str) -> impl FnMut(ResMut<Diary>) {
        move |mut diary| diary.0.push(what)
    }

    #[test]
    fn the_referee_comes_between_update_and_post_update() {
        let mut app = App::new();
        goose_race(&mut app);
        app.init_resource::<Diary>()
            .add_systems(PostUpdate, note("PostUpdate"))
            .add_systems(Referee, note("Referee"))
            .add_systems(Update, note("Update"));
        app.update();
        app.update();
        assert_eq!(
            app.world().resource::<Diary>().0,
            ["Update", "Referee", "PostUpdate", "Update", "Referee", "PostUpdate"],
            "the referee should be called exactly once per frame, between `Update` and `PostUpdate`"
        );
        let labels = &app.world().resource::<MainScheduleOrder>().labels;
        assert!(
            labels.contains(&Referee.intern()),
            "Bevy itself should call the referee, so `Referee` belongs on its list: {labels:?}"
        );
    }

    #[derive(Resource, Default)]
    struct BoardSeen(Vec<(&'static str, bool)>);

    fn look(when: &'static str) -> impl FnMut(Option<Res<Board>>, ResMut<BoardSeen>) {
        move |board, mut seen| seen.0.push((when, board.is_some()))
    }

    #[test]
    fn the_board_is_unboxed_between_pre_startup_and_startup() {
        let mut app = App::new();
        goose_race(&mut app);
        app.init_resource::<BoardSeen>()
            .add_systems(PreStartup, look("PreStartup"))
            .add_systems(Startup, look("Startup"));
        app.update();
        assert_eq!(
            app.world().resource::<BoardSeen>().0,
            [("PreStartup", false), ("Startup", true)],
            "(when, is there a board?): the board should be unpacked after `PreStartup` \
             and before `Startup`"
        );
        let labels = &app.world().resource::<MainScheduleOrder>().startup_labels;
        assert_eq!(
            labels.len(),
            4,
            "the startup list should have one new schedule on it: {labels:?}"
        );
        let unboxing = app.get_schedule(labels[1]);
        assert!(
            unboxing.is_some_and(|schedule| schedule.systems_len() == 1),
            "your new startup schedule should come second, with `unpack_board` in it: {labels:?}"
        );
    }

    #[test]
    fn the_scoreboard_never_shows_a_runaway_goose() {
        let mut app = App::new();
        goose_race(&mut app);
        for expected in [15, 20, 20] {
            app.update();
            assert_eq!(
                app.world().resource::<Scoreboard>().0,
                [expected],
                "one goose should be on the scoreboard, and never past square 20"
            );
        }
    }
}
