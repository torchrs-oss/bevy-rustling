//! change_detection3 -- "New, Moved, or Quiet?"
//!
//! The curator wants a better report. For each exhibit: is it a NEW one, was it
//! MOVED, or did nothing happen? And she wants to know how many were quiet, so
//! she knows you actually looked at them.
//!
//! A filter such as `Changed<T>` hides the entities that don't match. To visit
//! *everything* and still ask what happened, fetch `Ref<T>` instead of `&T`. It
//! reads like `&T` and also answers questions:
//!
//! ```ignore
//! fn look(query: Query<Ref<Health>>) {
//!     for health in &query {
//!         health.is_added();   // did it arrive since this system last ran?
//!         health.is_changed(); // was it written? (also true if just added)
//!     }
//! }
//! ```
//!
//! Your mission: in `patrol`, write "NEW <name>" for an exhibit that has just
//! arrived, "MOVED <name>" for one whose `Room` was otherwise written, and add 1
//! to `Report::quiet` for each of the rest.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs

use bevy::prelude::*;

/// The room an exhibit is in.
#[derive(Component)]
struct Room(u32);

#[derive(Resource, Default)]
struct Report {
    lines: Vec<String>,
    quiet: u32,
}

fn patrol(exhibits: Query<(&Name, Ref<Room>)>, mut report: ResMut<Report>) {
    for (name, room) in &exhibits {
        // Test `is_added` first: a new component is also a changed one.
        if room.is_added() {
            report.lines.push(format!("NEW {name}"));
        } else if room.is_changed() {
            report.lines.push(format!("MOVED {name}"));
        } else {
            report.quiet += 1;
        }
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Report>().add_systems(Update, patrol);
    app.world_mut().spawn((Name::new("Amber Mask"), Room(1)));
    app.update();
    app.update();
    let report = app.world().resource::<Report>();
    println!("{:?}, quiet: {}", report.lines, report.quiet);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one frame and returns (sorted lines, quiet count) for that frame.
    fn round(app: &mut App) -> (Vec<String>, u32) {
        *app.world_mut().resource_mut::<Report>() = Report::default();
        app.update();
        let report = app.world().resource::<Report>();
        let mut lines = report.lines.clone();
        lines.sort();
        (lines, report.quiet)
    }

    #[test]
    fn the_curator_gets_the_right_report() {
        let mut app = App::new();
        app.init_resource::<Report>().add_systems(Update, patrol);
        app.world_mut().spawn((Name::new("Amber Mask"), Room(1)));
        let vase = app.world_mut().spawn((Name::new("Blue Vase"), Room(2))).id();

        let (lines, quiet) = round(&mut app);
        assert_eq!(
            lines,
            ["NEW Amber Mask", "NEW Blue Vase"],
            "first round: everything is NEW (and NEW wins over MOVED)"
        );
        assert_eq!(quiet, 0);

        let (lines, quiet) = round(&mut app);
        assert!(lines.is_empty(), "nothing happened, yet you wrote {lines:?}");
        assert_eq!(quiet, 2, "both exhibits were quiet");

        app.world_mut().get_mut::<Room>(vase).unwrap().0 = 3;
        app.world_mut().spawn((Name::new("Clay Owl"), Room(1)));
        let (lines, quiet) = round(&mut app);
        assert_eq!(
            lines,
            ["MOVED Blue Vase", "NEW Clay Owl"],
            "the vase moved and the owl is new"
        );
        assert_eq!(quiet, 1, "only the mask was quiet");

        app.world_mut().get_mut::<Room>(vase).unwrap().0 = 3;
        let (lines, quiet) = round(&mut app);
        assert_eq!(
            lines,
            ["MOVED Blue Vase"],
            "lifted and put back: writing `Room` counts, even with the same number"
        );
        assert_eq!(quiet, 2);
    }
}
