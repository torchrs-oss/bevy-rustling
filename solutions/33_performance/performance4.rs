//! performance4 -- "The Parade"
//!
//! Once a year the ants parade before the Queen, largest first. At rehearsal the line
//! was perfect. Then one ant put on a hat, and suddenly she marched somewhere else.
//!
//! A query visits table after table, row after row. A new component moves an ant to
//! another table, and the last ant of the old table fills the gap she leaves. So the
//! order of a query is *not* the spawn order, and you must never rely on it. If the
//! order matters, ask for it:
//!
//! ```ignore
//! for (name, age) in query.iter().sort::<&Age>() { .. }        // needs `Age: Ord`
//! for name in query.iter().sort_by::<&Age>(|a, b| b.cmp(a)) { .. }   // descending
//! for mut food in query.iter_mut().sort::<(&Age, &Name)>() { .. }
//! ```
//!
//! The type in `::<..>` is what to compare. It can be any part of the query's data,
//! or `Entity`. A tuple compares its first item, then the second to break a tie.
//! Sorting has a price: it is done again on every call, so don't sort out of habit.
//!
//! Your mission:
//! 1. `parade`: largest ants first; ants of equal size in alphabetical order.
//! 2. `share_honey`: one drop each, hungriest (least `Energy`) first, until the pot is
//!    empty; again, ants with equal energy in alphabetical order.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.QueryIter.html#method.sort

use bevy::prelude::*;

#[derive(Component, PartialEq, Eq, PartialOrd, Ord)]
struct Size(u32);

#[derive(Component, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Energy(u32);

#[derive(Component)]
struct Hat;

/// Drops of honey left.
#[derive(Resource)]
struct HoneyPot(u32);

/// The names, in marching order.
#[derive(Resource, Default)]
struct Line(Vec<String>);

fn parade(ants: Query<(&Name, &Size)>, mut line: ResMut<Line>) {
    line.0.clear();
    // `b` before `a` for descending sizes, `a` before `b` for ascending names.
    let ants = ants
        .iter()
        .sort_by::<(&Size, &Name)>(|a, b| b.0.cmp(a.0).then(a.1.cmp(b.1)));
    for (name, _) in ants {
        line.0.push(name.to_string());
    }
}

fn share_honey(mut ants: Query<(&Name, &mut Energy)>, mut pot: ResMut<HoneyPot>) {
    // The order is settled before the first drop is served.
    for (_, mut energy) in ants.iter_mut().sort::<(&Energy, &Name)>() {
        if pot.0 == 0 {
            break;
        }
        pot.0 -= 1;
        energy.0 += 10;
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Line>()
        .insert_resource(HoneyPot(2))
        .add_systems(Update, (parade, share_honey));
    for (name, size) in [("Dot", 2), ("Bea", 3), ("Ivy", 1)] {
        app.world_mut()
            .spawn((Name::new(name), Size(size), Energy(size)));
    }
    app.update();
    println!("{:?}", app.world().resource::<Line>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn colony(ants: &[(&str, u32, u32)], honey: u32) -> (App, Vec<Entity>) {
        let mut app = App::new();
        app.init_resource::<Line>()
            .insert_resource(HoneyPot(honey))
            .add_systems(Update, (parade, share_honey));
        let ids = ants
            .iter()
            .map(|&(name, size, energy)| {
                let ant = (Name::new(name.to_string()), Size(size), Energy(energy));
                app.world_mut().spawn(ant).id()
            })
            .collect();
        (app, ids)
    }

    fn energy(app: &App, ants: &[Entity]) -> Vec<u32> {
        ants.iter()
            .map(|&ant| app.world().get::<Energy>(ant).unwrap().0)
            .collect()
    }

    #[test]
    fn a_hat_does_not_change_the_marching_order() {
        let ants = [("Ada", 9, 0), ("Bea", 7, 0), ("Cleo", 5, 0), ("Dot", 3, 0)];
        let (mut app, ids) = colony(&ants, 0);
        app.update();
        let rehearsal = app.world().resource::<Line>().0.clone();
        assert_eq!(rehearsal, ["Ada", "Bea", "Cleo", "Dot"], "largest first");

        app.world_mut().entity_mut(ids[0]).insert(Hat);
        app.update();
        assert_eq!(
            app.world().resource::<Line>().0,
            rehearsal,
            "Ada put on a hat, which moved her to another table. The line should not care"
        );
    }

    #[test]
    fn the_largest_lead_and_the_alphabet_breaks_ties() {
        let ants = [("Ivy", 4, 0), ("Zoe", 8, 0), ("Eve", 4, 0), ("Gus", 6, 0), ("Kit", 4, 0)];
        let (mut app, _) = colony(&ants, 0);
        app.update();
        assert_eq!(
            app.world().resource::<Line>().0,
            ["Zoe", "Gus", "Eve", "Ivy", "Kit"],
            "sizes are 8, 6, 4, 4, 4"
        );
    }

    #[test]
    fn the_hungriest_get_the_honey() {
        let ants = [("Ada", 1, 50), ("Zoe", 1, 3), ("Bea", 1, 20), ("Cleo", 1, 3), ("Dot", 1, 1)];
        let (mut app, ids) = colony(&ants, 2);
        app.update();
        assert_eq!(
            energy(&app, &ids),
            [50, 3, 20, 13, 11],
            "two drops: one for Dot (1), one for Cleo (3, and C comes before Z)"
        );
        app.insert_resource(HoneyPot(3));
        app.update();
        assert_eq!(
            energy(&app, &ids),
            [50, 13, 20, 23, 21],
            "three drops: Zoe (3), Dot (11), Cleo (13)"
        );
        assert_eq!(app.world().resource::<HoneyPot>().0, 0, "the pot should be empty");
    }
}
