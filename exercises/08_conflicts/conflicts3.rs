//! conflicts3 -- "Two Scorekeepers"
//!
//! Each touch raises the score, and the commentator announces it with the old
//! and the new value. Someone hired two scorekeepers for one scoreboard: one
//! only reads it (`Res`), one writes it (`ResMut`). Bevy panics with
//! `error[B0002]`.
//!
//! The borrowing rule covers resources as well as queries: in one system you may
//! have any number of `Res<T>`, *or* exactly one `ResMut<T>`, never both. A
//! `ResMut<T>` can read as well as write, so one is all you ever need. To
//! remember an old value, copy it into an ordinary variable.
//!
//! (Bevy's error text also suggests query filters such as `Without`. Those are
//! for queries; here two parameters name the very same resource.)
//!
//! Your mission: award the touch with a single scorekeeper.
//!
//! Further reading: https://bevy.org/learn/errors/b0002

use bevy::prelude::*;

#[derive(Resource)]
struct Score(u32);

#[derive(Resource, Default)]
struct Commentary(Vec<String>);

// TODO: `Score` may only be asked for once. The commentary must stay the same.
fn award_touch(before: Res<Score>, mut score: ResMut<Score>, mut commentary: ResMut<Commentary>) {
    score.0 += 1;
    commentary.0.push(format!("Touch! {} -> {}", before.0, score.0));
}

fn main() {
    App::new()
        .insert_resource(Score(0))
        .init_resource::<Commentary>()
        .add_systems(Update, award_touch)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_touch_is_scored_and_announced() {
        let mut app = App::new();
        app.insert_resource(Score(3))
            .init_resource::<Commentary>()
            .add_systems(Update, award_touch);
        app.update();
        app.world_mut().resource_mut::<Score>().0 = 10; // the referee corrects the board
        app.update();

        assert_eq!(app.world().resource::<Score>().0, 11, "one point per touch");
        assert_eq!(
            app.world().resource::<Commentary>().0,
            ["Touch! 3 -> 4", "Touch! 10 -> 11"],
            "each line should show the score before and after the touch"
        );
    }
}
