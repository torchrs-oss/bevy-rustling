//! change_detection1 -- "Who Touched the Paintings?"
//!
//! Your first night as a museum guard. The job is to report every painting that
//! somebody has touched. So far you report *every painting, every frame*, and
//! the day manager has stopped reading your notes.
//!
//! Bevy records when each component was last written. The `Changed<T>` query
//! filter keeps only the entities whose `T` was written since *this system last
//! ran*:
//!
//! ```ignore
//! fn react(query: Query<&Health, Changed<Health>>) { /* only the news */ }
//! ```
//!
//! A newly added component counts as changed too, so on your first round every
//! painting is news. After that, only the ones that somebody moved.
//!
//! Your mission: make `inspect` report only the paintings whose `Tilt` changed.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/change_detection.rs

use bevy::prelude::*;

/// How crooked a painting hangs, in degrees.
#[derive(Component)]
struct Tilt(i32);

/// The guard's notebook.
#[derive(Resource, Default)]
struct Notebook(Vec<String>);

fn inspect(paintings: Query<&Name>, mut notebook: ResMut<Notebook>) {
    // TODO: only paintings whose `Tilt` changed since the last round belong in
    // the notebook.
    for name in &paintings {
        notebook.0.push(name.to_string());
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Notebook>().add_systems(Update, inspect);
    app.world_mut().spawn((Name::new("Mona Lisa"), Tilt(0)));
    app.update();
    app.update();
    println!("{:?}", app.world().resource::<Notebook>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one frame and returns what was written during it, sorted.
    fn round(app: &mut App) -> Vec<String> {
        app.world_mut().resource_mut::<Notebook>().0.clear();
        app.update();
        let mut notes = app.world().resource::<Notebook>().0.clone();
        notes.sort();
        notes
    }

    #[test]
    fn only_touched_paintings_are_reported() {
        let mut app = App::new();
        app.init_resource::<Notebook>().add_systems(Update, inspect);
        app.world_mut().spawn((Name::new("Mona Lisa"), Tilt(0)));
        let scream = app.world_mut().spawn((Name::new("The Scream"), Tilt(0))).id();

        assert_eq!(
            round(&mut app),
            ["Mona Lisa", "The Scream"],
            "on the first round every painting is new, so every one is news"
        );
        assert!(
            round(&mut app).is_empty(),
            "nobody touched anything, so the notebook should stay empty"
        );

        app.world_mut().get_mut::<Tilt>(scream).unwrap().0 = 5;
        assert_eq!(
            round(&mut app),
            ["The Scream"],
            "only The Scream was tilted"
        );
        assert!(
            round(&mut app).is_empty(),
            "that tilt was already reported on the previous round"
        );

        app.world_mut().get_mut::<Tilt>(scream).unwrap().0 = 5;
        assert_eq!(
            round(&mut app),
            ["The Scream"],
            "touched and left at the same angle: writing `Tilt` is a change (use `Changed`)"
        );
    }
}
