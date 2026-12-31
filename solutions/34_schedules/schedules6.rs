//! schedules6 -- "Slow-Motion Replay"
//!
//! The final of the Goose Race goes on television. The director wants three buttons:
//! STEP through a turn phase by phase, CONTINUE to the end of the turn, and PLAY
//! until somebody wins.
//!
//! One label type can name several schedules: with an enum, each variant is its own
//! schedule. Labels are plain values, so you can keep them in an array and loop over
//! them. That is all you need for a debugger that pauses *between* schedules: keep a
//! cursor to the next phase, and only run as many phases as the director asks for.
//!
//! (Bevy has a finer tool that pauses between single *systems*: the `Stepping`
//! resource. It needs the cargo feature `bevy_debug_stepping`, which this course does
//! not enable. Its buttons are the same: `step_frame` and `continue_frame`.)
//!
//! Your mission:
//! 1. Set up every phase schedule in `PHASES` with a single-threaded executor and
//!    with ambiguities as errors. Then settle what the detector finds in
//!    `Phase::Settle`: slide first, then crown the winner, then pass the die.
//! 2. Declare a schedule `Director` that runs once per frame between `Update` and
//!    `PostUpdate`, and put `direct` in it.
//! 3. Write `direct`. What it does depends on the `Remote`:
//!    - `Pause`: nothing.
//!    - `Step`: run the next phase, then set the remote to `Pause`.
//!    - `Continue`: run the phases that are left of this turn (a whole turn, if none
//!      has run yet), then set the remote to `Pause`.
//!    - `Play`: run phase after phase, turn after turn, until there is a `Winner`.
//!    `NextPhase` always points at the phase to run next; after the last phase comes
//!    the first. Once there is a winner, no phase runs any more, whatever the button.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_stepping.rs

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::{
    LogLevel, ScheduleBuildSettings, ScheduleLabel, SingleThreadedExecutor,
};
use bevy::prelude::*;
use std::collections::VecDeque;

/// The phases of a turn. Each variant is the label of its own schedule.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Phase {
    Roll,
    Move,
    Settle,
}

const PHASES: [Phase; 3] = [Phase::Roll, Phase::Move, Phase::Settle];

/// Index into `PHASES` of the phase that runs next.
#[derive(Resource, Default)]
struct NextPhase(usize);

/// The last button the director pressed.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Remote {
    #[default]
    Pause,
    Step,
    Continue,
    Play,
}

const HOME: u32 = 12;
/// A mud pool, right behind the finish. Whoever ends up in it slides back to
/// square 2, and has not won.
const MUD: u32 = 13;

/// The rolls to come.
#[derive(Resource)]
struct Die(VecDeque<u32>);

#[derive(Resource, Default)]
struct Rolled(u32);

/// The squares of the two geese.
#[derive(Resource, Default)]
struct Geese([u32; 2]);

/// Which goose is playing.
#[derive(Resource, Default)]
struct Current(usize);

#[derive(Resource, Default)]
struct Winner(Option<usize>);

fn roll(mut die: ResMut<Die>, mut rolled: ResMut<Rolled>) {
    rolled.0 = die.0.pop_front().expect("the die is worn out: too many turns were played");
}

fn waddle(rolled: Res<Rolled>, current: Res<Current>, mut geese: ResMut<Geese>) {
    geese.0[current.0] += rolled.0;
}

fn slide_in_mud(current: Res<Current>, mut geese: ResMut<Geese>) {
    if geese.0[current.0] == MUD {
        geese.0[current.0] = 2;
    }
}

fn crown_winner(current: Res<Current>, geese: Res<Geese>, mut winner: ResMut<Winner>) {
    if geese.0[current.0] >= HOME {
        winner.0 = Some(current.0);
    }
}

fn pass_the_die(mut current: ResMut<Current>) {
    current.0 = 1 - current.0;
}

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Director;

/// Runs one phase and moves the cursor to the following one.
fn run_next_phase(world: &mut World) {
    let next = world.resource::<NextPhase>().0;
    world.run_schedule(PHASES[next]);
    world.resource_mut::<NextPhase>().0 = (next + 1) % PHASES.len();
}

fn direct(world: &mut World) {
    let remote = *world.resource::<Remote>();
    if remote == Remote::Pause {
        return;
    }
    while world.resource::<Winner>().0.is_none() {
        run_next_phase(world);
        let turn_is_over = world.resource::<NextPhase>().0 == 0;
        if remote == Remote::Step || (remote == Remote::Continue && turn_is_over) {
            break;
        }
    }
    if remote != Remote::Play {
        world.insert_resource(Remote::Pause);
    }
}

fn goose_race(app: &mut App, rolls: &[u32]) {
    app.insert_resource(Die(rolls.iter().copied().collect()))
        .init_resource::<NextPhase>()
        .init_resource::<Remote>()
        .init_resource::<Rolled>()
        .init_resource::<Geese>()
        .init_resource::<Current>()
        .init_resource::<Winner>();
    for phase in PHASES {
        app.edit_schedule(phase, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        });
    }
    app.add_systems(Phase::Roll, roll);
    app.add_systems(Phase::Move, waddle);
    app.add_systems(Phase::Settle, (slide_in_mud, crown_winner, pass_the_die).chain());
    app.add_systems(Director, direct);
    app.world_mut()
        .resource_mut::<MainScheduleOrder>()
        .insert_after(Update, Director);
}

fn main() {
    let mut app = App::new();
    goose_race(&mut app, &[5, 7, 6, 4, 3]);
    for button in [Remote::Step, Remote::Step, Remote::Continue, Remote::Play] {
        app.insert_resource(button);
        app.update();
        println!("{button:?}: geese on squares {:?}", app.world().resource::<Geese>().0);
    }
    println!("Winner: {:?}", app.world().resource::<Winner>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::thread::current;

    /// What ran, in order. Behind a `Mutex`, so that writing it is never ambiguous.
    #[derive(Resource, Default)]
    struct Tape(Mutex<Vec<&'static str>>);

    fn record(what: &'static str) -> impl FnMut(Res<Tape>) {
        move |tape| tape.0.lock().unwrap().push(what)
    }

    fn new_game(rolls: &[u32]) -> App {
        let mut app = App::new();
        goose_race(&mut app, rolls);
        app.init_resource::<Tape>()
            .add_systems(Phase::Roll, record("roll"))
            .add_systems(Phase::Move, record("move"))
            .add_systems(Phase::Settle, record("settle"));
        app
    }

    /// Presses a button (or none), runs one frame, and returns what ran in it.
    fn frame(app: &mut App, button: Option<Remote>) -> Vec<&'static str> {
        if let Some(button) = button {
            app.insert_resource(button);
        }
        app.update();
        std::mem::take(&mut *app.world().resource::<Tape>().0.lock().unwrap())
    }

    const NOTHING: [&str; 0] = [];

    #[test]
    fn step_runs_one_phase_per_press() {
        let mut app = new_game(&[5, 4, 1, 1]);
        assert_eq!(frame(&mut app, None), NOTHING, "nobody pressed a button yet");
        for phase in ["roll", "move", "settle", "roll"] {
            assert_eq!(
                frame(&mut app, Some(Remote::Step)),
                [phase],
                "STEP should run exactly the next phase"
            );
            assert_eq!(frame(&mut app, None), NOTHING, "after a STEP, the game should pause");
        }
        assert_eq!(app.world().resource::<Geese>().0, [5, 0]);
    }

    #[test]
    fn continue_finishes_the_turn() {
        let mut app = new_game(&[5, 4, 1, 1]);
        frame(&mut app, Some(Remote::Step));
        assert_eq!(
            frame(&mut app, Some(Remote::Continue)),
            ["move", "settle"],
            "CONTINUE after one STEP should run what is left of the turn"
        );
        assert_eq!(frame(&mut app, None), NOTHING, "after CONTINUE, the game should pause");
        assert_eq!(
            frame(&mut app, Some(Remote::Continue)),
            ["roll", "move", "settle"],
            "CONTINUE between two turns should run a whole turn"
        );
        assert_eq!(app.world().resource::<Geese>().0, [5, 4]);
    }

    #[test]
    fn play_runs_to_victory_and_no_further() {
        // Goose 1 runs into the mud (7 + 6 = 13), slides back to 2, and still wins.
        let mut app = new_game(&[5, 7, 4, 6, 2, 10, 6, 6]);
        frame(&mut app, Some(Remote::Step));
        let tape = frame(&mut app, Some(Remote::Play));
        assert_eq!(app.world().resource::<Geese>().0, [11, 12], "the geese stand wrong");
        assert_eq!(app.world().resource::<Winner>().0, Some(1), "goose 1 should have won");
        assert_eq!(tape.len(), 17, "six turns of three phases, less the one STEP: {tape:?}");

        for button in [Remote::Play, Remote::Step, Remote::Continue] {
            assert_eq!(
                frame(&mut app, Some(button)),
                NOTHING,
                "the game is won, so {button:?} should not run anything"
            );
        }
    }

    #[test]
    fn the_director_works_between_update_and_post_update() {
        let mut app = new_game(&[5, 4, 1, 1]);
        app.add_systems(PostUpdate, record("PostUpdate"));
        app.add_systems(Update, record("Update"));
        assert_eq!(
            frame(&mut app, Some(Remote::Step)),
            ["Update", "roll", "PostUpdate"],
            "the phase should run after `Update` and before `PostUpdate`"
        );
        let usual = MainScheduleOrder::default().labels;
        let mut added = app.world().resource::<MainScheduleOrder>().labels.clone();
        added.retain(|label| !usual.contains(label));
        assert_eq!(added.len(), 1, "`Director` should be the one new label on Bevy's list");
        assert!(
            app.get_schedule(added[0]).is_some_and(|director| director.systems_len() == 1),
            "`direct` should be in the new schedule {added:?}"
        );
    }

    #[test]
    fn every_phase_is_strict_and_single_threaded() {
        for phase in PHASES {
            let mut app = new_game(&[1]);
            let schedule = app.get_schedule(phase).expect("the phase has no schedule");
            assert_eq!(
                schedule.get_build_settings().ambiguity_detection,
                LogLevel::Error,
                "ambiguities in {phase:?} should be errors"
            );
            let caller = current().id();
            app.add_systems(phase, move || {
                assert_eq!(current().id(), caller, "{phase:?} ran on a worker thread");
            });
            // If this panics with a list of pairs, they are still to be settled.
            app.world_mut().run_schedule(phase);
        }
    }
}
