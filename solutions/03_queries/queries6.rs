//! queries6 -- "Roll Call"
//!
//! The shepherd carries a list of sheep IDs and calls them in order. Some of
//! those sheep have since vanished, and the current headcount never notices.
//!
//! `query.iter_many(list)` looks up each `Entity` of a list, in the list's order.
//! It yields one `Result` per ID, so a failed lookup is not lost:
//!
//! ```ignore
//! for result in query.iter_many(&list) {
//!     match result {
//!         Ok(item) => { /* found */ }
//!         Err(_) => { /* not in this query */ }
//!     }
//! }
//! ```
//!
//! Adding `.matched()` to the iterator throws the errors away. Handy when you
//! don't care, but today we do.
//!
//! Your mission: fill in the shepherd's `Report`: the names of the sheep that
//! answered, in roll-call order, and the number that did not.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.iter_many

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;

/// The shepherd's list of sheep, in the order they are called.
#[derive(Component)]
struct RollCall(Vec<Entity>);

#[derive(Component, Default)]
struct Report {
    present: Vec<String>,
    missing: u32,
}

fn roll_call(
    mut shepherds: Query<(&RollCall, &mut Report)>,
    sheep: Query<&Name, With<Sheep>>,
) {
    for (roll, mut report) in &mut shepherds {
        report.present.clear();
        report.missing = 0;
        for answer in sheep.iter_many(&roll.0) {
            match answer {
                Ok(name) => report.present.push(name.to_string()),
                Err(_) => report.missing += 1,
            }
        }
    }
}

fn spawn_trial(mut commands: Commands) {
    let dolly = commands.spawn((Sheep, Name::new("Dolly"))).id();
    let shaun = commands.spawn((Sheep, Name::new("Shaun"))).id();
    commands.spawn((RollCall(vec![shaun, dolly]), Report::default()));
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_trial)
        .add_systems(Update, roll_call)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_on_the_list_is_accounted_for() {
        let mut app = App::new();
        app.add_systems(Update, roll_call);
        let world = app.world_mut();
        let dolly = world.spawn((Sheep, Name::new("Dolly"))).id();
        let shaun = world.spawn((Sheep, Name::new("Shaun"))).id();
        let timmy = world.spawn((Sheep, Name::new("Timmy"))).id();
        let wolf = world.spawn(Name::new("Wolf in disguise")).id();
        world.spawn((Sheep, Name::new("Stranger"))); // not on the list
        world.despawn(timmy);
        let roll = RollCall(vec![shaun, timmy, dolly, wolf]);
        let shepherd = world.spawn((roll, Report::default())).id();

        let second = RollCall(vec![dolly, timmy]);
        let other = world.spawn((second, Report::default())).id();

        app.update();
        app.update();

        let report = app.world().get::<Report>(shepherd).unwrap();
        assert_eq!(report.present, ["Shaun", "Dolly"], "present sheep, in roll-call order");
        assert_eq!(report.missing, 2, "a despawned lamb and a non-sheep did not answer");
        let report = app.world().get::<Report>(other).unwrap();
        assert_eq!(report.present, ["Dolly"], "each shepherd has a list of their own");
        assert_eq!(report.missing, 1, "count the IDs on this list that did not answer");
    }
}
