//! change_detection6 -- "The Empty Pedestals"
//!
//! Things are vanishing. Some exhibits are taken off display (their `OnDisplay`
//! component is removed), others disappear altogether (the entity is despawned).
//! `Changed` cannot help: there is nothing left to query.
//!
//! The `RemovedComponents<T>` system parameter lists the entities that lost a
//! `T`, whether by removal or by despawn:
//!
//! ```ignore
//! fn mourn(mut removed: RemovedComponents<Ghost>) {
//!     for entity in removed.read() { /* each removal shows up once */ }
//! }
//! ```
//!
//! You only get the `Entity`: the component's value is gone, and the entity may
//! be gone too. Like a message reader, each system reads at its own pace, but
//! removals are only kept for about two frames.
//!
//! Your mission: make `report_missing` note every entity that stops being on
//! display, once.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/struct.RemovedComponents.html

use bevy::prelude::*;

#[derive(Component)]
struct OnDisplay;

/// The entities that have left their pedestals.
#[derive(Resource, Default)]
struct Missing(Vec<Entity>);

fn report_missing(mut removed: RemovedComponents<OnDisplay>, mut missing: ResMut<Missing>) {
    for entity in removed.read() {
        missing.0.push(entity);
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Missing>()
        .add_systems(Update, report_missing);
    let idol = app.world_mut().spawn(OnDisplay).id();
    app.update();
    app.world_mut().despawn(idol);
    app.update();
    println!("missing: {:?}", app.world().resource::<Missing>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn missing(app: &App) -> Vec<Entity> {
        let mut list = app.world().resource::<Missing>().0.clone();
        list.sort();
        list
    }

    fn sorted(mut list: Vec<Entity>) -> Vec<Entity> {
        list.sort();
        list
    }

    #[test]
    fn every_disappearance_is_noted_once() {
        let mut app = App::new();
        app.init_resource::<Missing>()
            .add_systems(Update, report_missing);
        let idol = app.world_mut().spawn(OnDisplay).id();
        let crown = app.world_mut().spawn(OnDisplay).id();
        let globe = app.world_mut().spawn(OnDisplay).id();
        // A crate in the basement, never on display.
        app.world_mut().spawn_empty();

        app.update();
        assert!(missing(&app).is_empty(), "nothing is missing yet");

        app.world_mut().entity_mut(idol).remove::<OnDisplay>();
        app.world_mut().despawn(crown);
        app.update();
        assert_eq!(
            missing(&app),
            sorted(vec![idol, crown]),
            "the idol was taken off display and the crown was despawned"
        );

        app.update();
        app.update();
        assert_eq!(missing(&app).len(), 2, "each disappearance is noted only once");

        app.world_mut().despawn(globe);
        app.update();
        assert_eq!(missing(&app), sorted(vec![idol, crown, globe]));

        // Put up and taken away again before anybody looked.
        let flash = app.world_mut().spawn(OnDisplay).id();
        app.world_mut().despawn(flash);
        app.update();
        assert_eq!(
            missing(&app),
            sorted(vec![idol, crown, globe, flash]),
            "gone between two rounds is still gone: ask `RemovedComponents`"
        );
    }
}
