//! change_detection7 -- "The Night Shift"
//!
//! Final exam: run the security desk. Each frame the desk decides on a `Status`,
//! and the radio announces it *only when it is different from before*. A guard
//! who says "all calm" sixty times a second gets reassigned to the car park.
//!
//! Resources have change detection too: `ResMut` has `set_if_neq`, `Res` has
//! `is_changed()`, and the run condition `resource_changed::<R>` does that check
//! for a whole system:
//!
//! ```ignore
//! app.add_systems(Update, redraw.run_if(resource_changed::<Score>));
//! ```
//!
//! Your mission:
//! * `assess`: set `Status::Alert` if, since its last run, an exhibit was moved
//!   (its `Position` was written; hanging up a new one does not count) or an
//!   `Exhibit` was removed or despawned. Otherwise set `Status::Calm`.
//! * `announce` must only report when the `Status` really changes (the opening
//!   "Calm" of the night included).
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/removal_detection.rs

use bevy::prelude::*;

#[derive(Component)]
struct Exhibit;

#[derive(Component)]
struct Position(i32);

#[derive(Resource, Default, Debug, PartialEq, Clone, Copy)]
enum Status {
    #[default]
    Calm,
    Alert,
}

/// Everything said over the radio tonight.
#[derive(Resource, Default)]
struct Radio(Vec<Status>);

fn assess(
    mut status: ResMut<Status>,
    positions: Query<Ref<Position>, With<Exhibit>>,
    mut removed: RemovedComponents<Exhibit>,
) {
    let moved = positions.iter().any(|p| p.is_changed() && !p.is_added());
    // `count` reads every removal, so none is left over for the next frame.
    let vanished = removed.read().count() > 0;

    status.set_if_neq(if moved || vanished {
        Status::Alert
    } else {
        Status::Calm
    });
}

fn announce(status: Res<Status>, mut radio: ResMut<Radio>) {
    radio.0.push(*status);
}

fn night_shift(app: &mut App) {
    app.init_resource::<Status>()
        .init_resource::<Radio>()
        .add_systems(
            Update,
            (assess, announce.run_if(resource_changed::<Status>)).chain(),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(night_shift);
    let idol = app.world_mut().spawn((Exhibit, Position(0))).id();
    app.update();
    app.world_mut().despawn(idol);
    app.update();
    app.update();
    println!("radio: {:?}", app.world().resource::<Radio>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use Status::{Alert, Calm};

    /// In how many frames `Status` was flagged as changed.
    #[derive(Resource, Default)]
    struct Flagged(usize);

    fn watch_status(status: Res<Status>, mut flagged: ResMut<Flagged>) {
        flagged.0 += usize::from(status.is_changed());
    }

    /// Runs one frame and returns (status, everything said so far).
    fn frame(app: &mut App) -> (Status, Vec<Status>) {
        app.update();
        let world = app.world();
        (*world.resource::<Status>(), world.resource::<Radio>().0.clone())
    }

    #[test]
    fn the_desk_reports_news_and_only_news() {
        let mut app = App::new();
        app.add_plugins(night_shift)
            .init_resource::<Flagged>()
            .add_systems(PostUpdate, watch_status);
        let idol = app.world_mut().spawn((Exhibit, Position(0))).id();
        let crown = app.world_mut().spawn((Exhibit, Position(5))).id();

        assert_eq!(frame(&mut app), (Calm, vec![Calm]), "opening announcement");
        assert_eq!(frame(&mut app), (Calm, vec![Calm]), "nothing new: radio silence");

        app.world_mut().get_mut::<Position>(idol).unwrap().0 = 1;
        assert_eq!(
            frame(&mut app),
            (Alert, vec![Calm, Alert]),
            "the idol moved: alert in the same frame"
        );
        assert_eq!(
            frame(&mut app),
            (Calm, vec![Calm, Alert, Calm]),
            "nothing moved since: calm again"
        );

        let owl = app.world_mut().spawn((Exhibit, Position(9))).id();
        assert_eq!(
            frame(&mut app),
            (Calm, vec![Calm, Alert, Calm]),
            "hanging up a new exhibit is not an incident"
        );

        app.world_mut().despawn(crown);
        assert_eq!(
            frame(&mut app),
            (Alert, vec![Calm, Alert, Calm, Alert]),
            "the crown is gone: alert"
        );

        app.world_mut().get_mut::<Position>(idol).unwrap().0 = 2;
        app.world_mut().entity_mut(idol).remove::<Exhibit>();
        assert_eq!(
            frame(&mut app),
            (Alert, vec![Calm, Alert, Calm, Alert]),
            "still an alert, which is not news"
        );
        assert_eq!(
            frame(&mut app),
            (Calm, vec![Calm, Alert, Calm, Alert, Calm]),
            "each removal is an incident for one frame only (did you read them all?)"
        );

        app.world_mut().get_mut::<Position>(owl).unwrap().0 = 9;
        let (status, _) = frame(&mut app);
        assert_eq!(status, Alert, "lifted and put back: its `Position` was written");
        assert_eq!(frame(&mut app).0, Calm);

        let flash = app.world_mut().spawn((Exhibit, Position(1))).id();
        app.world_mut().despawn(flash);
        let (status, said) = frame(&mut app);
        assert_eq!(status, Alert, "despawned between two frames: still an incident");
        assert_eq!(
            app.world().resource::<Flagged>().0,
            said.len(),
            "`Status` was flagged in frames where it did not change: use `set_if_neq`"
        );
    }
}
