//! intro2 -- "A Hero Needs Health"
//!
//! An `Entity` on its own is just an ID. It becomes *something* when you stick
//! `Component`s on it. Components are ordinary structs with `#[derive(Component)]`.
//! `commands.spawn(...)` creates an entity, and a tuple spawns it with several
//! components at once: `commands.spawn((A, B))`.
//!
//! Our hero exists, but has no `Health`. A hero without health is just a rumour.
//!
//! Your mission: spawn the hero with `Health(100)`.

use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;

/// A "marker" component: no data, it only says *what* an entity is.
#[derive(Component)]
struct Hero;

/// A component with data.
#[derive(Component, Debug, PartialEq)]
struct Health(u32);

fn spawn_hero(mut commands: Commands) {
    // A tuple of components spawns one entity that has all of them.
    commands.spawn((Hero, Health(100)));
}

/// A `Query` asks the World for every entity that has the listed components.
fn report(query: Query<&Health, With<Hero>>) {
    for health in &query {
        println!("The hero is ready, with {} HP!", health.0);
    }
}

fn main() {
    App::new()
        .add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()))
        .add_systems(Startup, spawn_hero)
        .add_systems(Update, report)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hero_is_spawned_with_full_health() {
        let mut app = App::new();
        app.add_systems(Startup, spawn_hero);
        app.update();

        let world = app.world_mut();
        let mut heroes = world.query_filtered::<Option<&Health>, With<Hero>>();
        let health = heroes.single(world).expect("there should be exactly one Hero");
        assert_eq!(health, Some(&Health(100)), "the hero's Health is wrong");
    }
}
