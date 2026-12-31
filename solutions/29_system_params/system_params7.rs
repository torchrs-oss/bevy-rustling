//! system_params7 -- "The Grindstone"
//!
//! Market day is coming and all blades must shine. Pip builds a grindstone from
//! everything on the toolbelt: a named view, a named filter, a bundled parameter,
//! a generic system and a pipe.
//!
//! Two more kinds of parameter fit inside a derived one:
//!
//! ```ignore
//! #[derive(SystemParam)]
//! struct Oven<'w, 's, T: Component> {
//!     trays: ParamSet<'w, 's, (
//!         Query<'w, 's, &'static Heat>,
//!         Query<'w, 's, &'static mut Heat, With<T>>,
//!     )>,
//!     batches: Local<'s, u32>,
//! }
//! ```
//!
//! The `ParamSet` is for queries that would conflict, used through `self.trays.p0()`
//! and `self.trays.p1()` as you know it. The `Local` still belongs to the *system*
//! that uses the parameter: `bake::<Bread>` and `bake::<Cake>` count separately.
//!
//! The rules of the grindstone. In every round, `grind::<T>`:
//! 1. looks up the sharpest `Edge` of *all* blades, whatever their kind, and even
//!    if they are lent: that is the goal;
//! 2. adds 2 to the edge of each blade of kind `T` that is not `Lent`, or 5 if the
//!    blade is `Oiled`, but never goes above the goal;
//! 3. returns a `Report` with the round (1, 2, 3.. for each kind) and the number of
//!    blades that got sharper.
//!
//! Your mission: the five TODOs. Expect a panic about conflicting queries at first.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.SystemParam.html

use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[derive(Component)]
struct Knife;

#[derive(Component)]
struct Saw;

#[derive(Component)]
struct Edge(u32);

#[derive(Component)]
struct Oiled;

#[derive(Component)]
struct Lent;

#[derive(Debug, PartialEq)]
struct Report {
    round: u32,
    sharpened: usize,
}

#[derive(Resource, Default)]
struct Logbook(Vec<Report>);

#[derive(QueryData)]
#[query_data(mutable)]
struct Blade {
    edge: &'static mut Edge,
    oiled: Has<Oiled>,
}

#[derive(QueryFilter)]
struct OnBelt<T: Component> {
    _kind: With<T>,
    _here: Without<Lent>,
}

#[derive(SystemParam)]
struct Grindstone<'w, 's, T: Component> {
    blades: ParamSet<
        'w,
        's,
        (
            Query<'w, 's, &'static Edge>,
            Query<'w, 's, Blade, OnBelt<T>>,
        ),
    >,
    rounds: Local<'s, u32>,
}

impl<T: Component> Grindstone<'_, '_, T> {
    fn next_round(&mut self) -> Report {
        *self.rounds += 1;
        let goal = self.blades.p0().iter().map(|edge| edge.0).max().unwrap_or(0);

        let mut sharpened = 0;
        for mut blade in &mut self.blades.p1() {
            if blade.edge.0 < goal {
                let gain = if blade.oiled { 5 } else { 2 };
                blade.edge.0 = (blade.edge.0 + gain).min(goal);
                sharpened += 1;
            }
        }
        Report { round: *self.rounds, sharpened }
    }
}

fn grind<T: Component>(mut stone: Grindstone<T>) -> Report {
    stone.next_round()
}

fn write_log(In(report): In<Report>, mut log: ResMut<Logbook>) {
    log.0.push(report);
}

/// Grinds all blades of kind `T`, and logs every report.
fn grindstone<T: Component>(app: &mut App) {
    app.init_resource::<Logbook>();
    app.add_systems(Update, grind::<T>.pipe(write_log));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(grindstone::<Knife>);
    app.world_mut().spawn((Knife, Edge(1)));
    app.world_mut().spawn((Knife, Edge(1), Oiled));
    app.world_mut().spawn((Saw, Edge(8)));
    for _ in 0..5 {
        app.update();
    }
    println!("{:#?}", app.world().resource::<Logbook>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn edge(app: &App, blade: Entity) -> u32 {
        app.world().get::<Edge>(blade).unwrap().0
    }

    #[test]
    fn blades_approach_the_sharpest_one() {
        let mut app = App::new();
        app.add_plugins(grindstone::<Knife>);
        let world = app.world_mut();
        let dry = world.spawn((Knife, Edge(1))).id();
        let oiled = world.spawn((Knife, Edge(1), Oiled)).id();
        let best = world.spawn((Knife, Edge(8))).id();

        app.update();
        assert_eq!(edge(&app, dry), 3, "a dry blade gains 2");
        assert_eq!(edge(&app, oiled), 6, "an oiled blade gains 5");
        assert_eq!(edge(&app, best), 8, "nothing is sharper than the goal");
        app.update();
        assert_eq!(edge(&app, dry), 5, "a dry blade gains 2");
        assert_eq!(edge(&app, oiled), 8, "an oiled blade should stop at the goal");
    }

    #[test]
    fn lent_and_other_blades_only_set_the_goal() {
        let mut app = App::new();
        app.add_plugins(grindstone::<Knife>);
        let world = app.world_mut();
        let knife = world.spawn((Knife, Edge(4), Oiled)).id();
        let lent = world.spawn((Knife, Edge(6), Lent)).id();
        let saw = world.spawn((Saw, Edge(3))).id();
        app.update();
        assert_eq!(edge(&app, knife), 6, "the lent knife sets the goal: 6");
        assert_eq!(edge(&app, lent), 6, "a lent knife is not here to be ground");
        assert_eq!(edge(&app, saw), 3, "nobody asked to grind the saws");

        app.world_mut().spawn((Saw, Edge(20)));
        app.update();
        assert_eq!(edge(&app, knife), 11, "the sharp saw sets the goal: 20");
        assert_eq!(edge(&app, lent), 6, "a lent knife is not here to be ground");
        assert_eq!(edge(&app, saw), 3, "nobody asked to grind the saws");
    }

    #[test]
    fn every_round_is_logged() {
        let mut app = App::new();
        app.add_plugins(grindstone::<Knife>);
        app.world_mut().spawn((Knife, Edge(5)));
        app.world_mut().spawn((Knife, Edge(4)));
        app.world_mut().spawn((Knife, Edge(1), Oiled));
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(
            app.world().resource::<Logbook>().0,
            [
                Report { round: 1, sharpened: 2 },
                Report { round: 2, sharpened: 0 },
                Report { round: 3, sharpened: 0 },
            ],
            "round 1 sharpens two knives, after that all are at the goal"
        );
        // Piped systems count as one, named after all the systems in it.
        let mut systems = app.get_schedule(Update).unwrap().systems().unwrap();
        assert!(
            systems.any(|(_, s)| s.name().contains("grind<") && s.name().contains("write_log")),
            "`grind` should return its report, and `pipe` should hand it to `write_log`"
        );
    }

    #[test]
    fn every_kind_counts_its_own_rounds() {
        let mut app = App::new();
        app.add_plugins(grindstone::<Knife>);
        app.update();
        app.update();
        app.add_plugins(grindstone::<Saw>);
        app.update();

        let mut rounds: Vec<u32> =
            app.world().resource::<Logbook>().0.iter().map(|r| r.round).collect();
        rounds.sort(); // the two kinds run in no particular order
        assert_eq!(rounds, [1, 1, 2, 3], "knives: rounds 1, 2 and 3. Saws: round 1");
    }

    #[test]
    fn the_grindstone_works_in_any_system() {
        let mut world = World::new();
        world.spawn((Knife, Edge(9)));
        world.spawn((Knife, Edge(1)));
        world.spawn((Knife, Edge(1), Lent));
        let on_belt = world.query_filtered::<(), OnBelt<Knife>>().iter(&world).count();
        assert_eq!(on_belt, 2, "`OnBelt<Knife>` should leave out the lent knife");

        fn borrow_it(mut stone: Grindstone<Knife>) -> Report {
            stone.next_round()
        }
        for round in [1, 2] {
            let report = world.run_system_cached(borrow_it).unwrap();
            let expected = Report { round, sharpened: 1 };
            assert_eq!(report, expected, "`next_round` itself should count and grind");
        }
    }
}
