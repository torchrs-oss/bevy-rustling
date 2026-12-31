//! systems3 -- "Turn the Crank"
//!
//! Tock has no battery. It moves only while somebody turns the crank, and each
//! turn of the crank is one *frame*.
//!
//! An `App` is just a value you own. Nothing in it happens by itself:
//!
//! * `app.update()` runs one frame: every `Update` system gets one run (and on
//!   the first frame, the `Startup` systems go first).
//! * `app.run()` hands the whole app over to its "runner", which decides how
//!   many frames to play. A game calls it once, at the end of `main`.
//!
//! Calling `update` yourself gives you total control of time, which is exactly
//! how the tests in this course watch your game, one frame at a time.
//!
//! Your mission: the crank is slipping. However many turns are asked for, Tock
//! only gets one. Make `crank` play exactly `turns` frames.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/app/struct.App.html#method.update

use bevy::prelude::*;

/// How many steps Tock has walked.
#[derive(Component)]
struct Steps(u32);

fn build_tock(mut commands: Commands) {
    commands.spawn(Steps(0));
}

fn walk(mut walkers: Query<&mut Steps>) {
    for mut steps in &mut walkers {
        steps.0 += 1;
        println!("Tock takes step number {}", steps.0);
    }
}

fn assemble(app: &mut App) {
    app.add_systems(Startup, build_tock);
    app.add_systems(Update, walk);
}

/// Turn the crank `turns` times: one frame per turn.
fn crank(app: &mut App, turns: u32) {
    // TODO: play `turns` frames, not just one.
    app.update();
}

fn main() {
    let mut app = App::new();
    assemble(&mut app);
    crank(&mut app, 4);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Frames(u32);

    fn steps_taken(app: &mut App) -> u32 {
        let world = app.world_mut();
        world.query::<&Steps>().single(world).map(|s| s.0).expect("there should be one Tock")
    }

    #[test]
    fn every_turn_of_the_crank_is_one_step() {
        let mut app = App::new();
        assemble(&mut app);
        app.init_resource::<Frames>()
            .add_systems(Last, |mut frames: ResMut<Frames>| frames.0 += 1);

        crank(&mut app, 3);
        assert_eq!(steps_taken(&mut app), 3, "3 turns should give 3 steps");
        crank(&mut app, 7);
        assert_eq!(steps_taken(&mut app), 10, "7 more turns should give 10 steps in total");
        crank(&mut app, 0);
        assert_eq!(steps_taken(&mut app), 10, "0 turns should not move Tock at all");
        let frames = app.world().resource::<Frames>().0;
        assert_eq!(frames, 10, "each turn of the crank should play one whole frame");
    }
}
