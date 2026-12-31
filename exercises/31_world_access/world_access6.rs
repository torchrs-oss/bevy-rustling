//! world_access6 -- "Weight Limits"
//!
//! Two safety checks before the show: how much stands on the trapdoor, and how hard the
//! ropes above the stage are pulling. The formulas come from the safety inspector as
//! two helper functions, and the report accepts only `Kilos` that they have worked out.
//! But helpers are fussy:
//! `total_weight` wants a `Query<&Weight>`, and your system has a
//! `Query<(&Name, &Weight), With<OnTrapdoor>>`. That is a different type.
//!
//! Adding a second, plain `Query<&Weight>` parameter is a trap: it matches *everything*
//! with a weight, on the trapdoor or not. You want your own query, seen through a lens
//! that shows less of each entity:
//!
//!     fn system(mut heroes: Query<(&Health, &Name), With<Hero>>) {
//!         let mut lens = heroes.transmute_lens::<&Health>();
//!         average(lens.query());      // a Query<&Health>, still only over heroes
//!     }
//!
//! A `QueryLens` can also show more, by joining two queries. The result covers the
//! entities found in *both*:
//!
//!     let mut lens: QueryLens<(&Health, &Armor)> = healths.join(&mut armors);
//!     defence(lens.query());
//!
//! A lens can never reach data that the original queries did not ask for: that panics.
//! Making one costs a little work, so make it once per system, not once per entity.
//!
//! Your mission: feed both helpers through lenses. Leave the helpers as they are, and
//! do not add any queries. In `check_ropes`, the two queries that are there must do.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.transmute_lens

use bevy::ecs::system::QueryLens;
use bevy::prelude::*;
use inspector::{total_weight, worst_rope, Kilos};

#[derive(Component)]
struct Weight(u32);

/// Hangs from the ceiling on this many ropes.
#[derive(Component)]
struct Ropes(u32);

#[derive(Component)]
struct OnTrapdoor;

#[derive(Resource, Default)]
struct SafetyReport {
    trapdoor: Kilos,
    worst_rope: Kilos,
}

/// The inspector's formulas. Nothing to fix in here.
mod inspector {
    use super::*;

    /// A certified weight. Only the two formulas can work one out.
    #[derive(Default)]
    pub struct Kilos(u32);

    impl Kilos {
        pub fn get(&self) -> u32 {
            self.0
        }
    }

    /// The sum of all weights, plus 10 for each object.
    pub fn total_weight(things: Query<&Weight>) -> Kilos {
        Kilos(things.iter().map(|weight| weight.0 + 10).sum())
    }

    /// The highest weight carried by a single rope.
    pub fn worst_rope(hanging: Query<(&Weight, &Ropes)>) -> Kilos {
        let per_rope = hanging.iter().map(|(weight, ropes)| weight.0 / ropes.0);
        Kilos(per_rope.max().unwrap_or(0))
    }
}

fn check_trapdoor(
    mut standing: Query<(&Name, &Weight), With<OnTrapdoor>>,
    everything: Query<&Weight>,
    mut report: ResMut<SafetyReport>,
) {
    for (name, _) in &standing {
        println!("On the trapdoor: {name}");
    }
    // TODO: this weighs the whole theatre. Weigh only what is `standing` on the
    // trapdoor, through a lens. Then `everything` can go.
    report.trapdoor = total_weight(everything);
}

fn check_ropes(
    mut weights: Query<&Weight>,
    mut ropes: Query<&Ropes>,
    mut report: ResMut<SafetyReport>,
) {
    // TODO: join the two queries, and pass the result to `worst_rope`.
    report.worst_rope = Kilos::default();
}

fn main() {
    App::new()
        .init_resource::<SafetyReport>()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Name::new("Mephisto"), Weight(80), OnTrapdoor));
            commands.spawn((Name::new("grand piano"), Weight(400)));
            commands.spawn((Name::new("papier-mache moon"), Weight(60), Ropes(2)));
        })
        .add_systems(Update, (check_trapdoor, check_ropes).chain())
        .add_systems(Last, |report: Res<SafetyReport>| {
            println!("Trapdoor load: {} kg", report.trapdoor.get());
            println!("Worst rope: {} kg", report.worst_rope.get());
        })
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::System;

    fn theatre() -> App {
        let mut app = App::new();
        app.init_resource::<SafetyReport>()
            .add_systems(Update, (check_trapdoor, check_ropes));
        app
    }

    fn report(app: &mut App) -> &SafetyReport {
        app.update();
        app.world().resource::<SafetyReport>()
    }

    #[test]
    fn only_the_trapdoor_is_weighed() {
        let mut app = theatre();
        let world = app.world_mut();
        world.spawn((Name::new("Mephisto"), Weight(80), OnTrapdoor));
        world.spawn((Name::new("cauldron"), Weight(45), OnTrapdoor));
        world.spawn((Name::new("grand piano"), Weight(400)));
        world.spawn((Name::new("moon"), Weight(60), Ropes(2)));
        assert_eq!(
            report(&mut app).trapdoor.get(),
            (80 + 10) + (45 + 10),
            "only Mephisto and the cauldron stand on the trapdoor (10 extra for each)"
        );
    }

    #[test]
    fn the_worst_rope_is_found() {
        let mut app = theatre();
        let world = app.world_mut();
        world.spawn((Weight(60), Ropes(2)));
        world.spawn((Weight(200), Ropes(4)));
        world.spawn((Weight(90), Ropes(3)));
        // Not hanging, and a rope with nothing on it: neither is in both queries.
        world.spawn(Weight(400));
        world.spawn(Ropes(1));
        assert_eq!(
            report(&mut app).worst_rope.get(),
            50,
            "200 kg on 4 ropes is the worst: only things with both `Weight` and `Ropes` count"
        );
    }

    #[test]
    fn the_two_queries_are_joined() {
        let mut world = World::new();
        world.init_resource::<SafetyReport>();
        let both = [world.register_component::<Weight>(), world.register_component::<Ropes>()];
        let access = IntoSystem::into_system(check_ropes).initialize(&mut world);
        for query in access.to_filtered_access_set().filtered_accesses() {
            assert!(
                !both.iter().all(|id| query.required().contains(*id)),
                "no query of `check_ropes` should ask for `Weight` and `Ropes` together: \
                 `join` the two that are there"
            );
        }
    }
}
