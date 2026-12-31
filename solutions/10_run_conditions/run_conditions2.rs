//! run_conditions2 -- "The Foghorn and the Empty Sea"
//!
//! The lighthouse now has a foghorn and a speaking trumpet. The horn needs to
//! know how thick the `Fog` is, but on clear days there is no `Fog` resource at
//! all, and a system that asks for a missing `Res` is an error. The keeper also
//! keeps shouting "Ahoy!" at an ocean with no ships on it.
//!
//! You do not have to write every condition yourself. The prelude has a set of
//! ready-made ones (Bevy calls them `common_conditions`), for example:
//!
//! * `resource_exists::<R>`       -- the resource `R` is in the world
//! * `resource_equals(value)`     -- the resource equals `value`
//! * `any_with_component::<C>`    -- at least one entity has a `C`
//! * `run_once`                   -- true the first time only
//!
//! They go inside `run_if` just like your own:
//! `open_shop.run_if(resource_exists::<Shopkeeper>)`
//!
//! Your mission: sound the horn only when there is fog, and hail only when
//! there is a ship to hear it.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/common_conditions/index.html

use bevy::prelude::*;

/// Only present in the world on foggy days.
#[derive(Resource)]
struct Fog {
    thickness: u32,
}

#[derive(Component)]
struct Ship;

#[derive(Resource, Default)]
struct Noise {
    blasts: u32,
    hails: u32,
}

/// One blast per unit of fog thickness.
fn sound_foghorn(fog: Res<Fog>, mut noise: ResMut<Noise>) {
    noise.blasts += fog.thickness;
}

fn hail_ships(mut noise: ResMut<Noise>) {
    noise.hails += 1;
}

fn lighthouse(app: &mut App) {
    app.init_resource::<Noise>()
        .add_systems(
            Update,
            (
                sound_foghorn.run_if(resource_exists::<Fog>),
                hail_ships.run_if(any_with_component::<Ship>),
            ),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lighthouse);
    app.world_mut().insert_resource(Fog { thickness: 2 });
    app.world_mut().spawn(Ship);
    app.update();
    let noise = app.world().resource::<Noise>();
    println!("{} blast(s), {} hail(s).", noise.blasts, noise.hails);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::ScheduleCleanupPolicy;
    use bevy::ecs::system::RunSystemOnce;

    fn noise(app: &App) -> (u32, u32) {
        let noise = app.world().resource::<Noise>();
        (noise.blasts, noise.hails)
    }

    /// Asserts that `lighthouse` adds this very system to `Update`.
    fn assert_scheduled<M>(system: impl IntoSystemSet<M>, rule: &str) {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        let policy = ScheduleCleanupPolicy::RemoveSystemsOnly;
        let found = app.remove_systems_in_set(Update, system, policy);
        assert!(found.is_ok_and(|count| count > 0), "{rule}");
    }

    #[test]
    fn a_clear_empty_sea_is_quiet() {
        let mut app = App::new();
        app.add_plugins(lighthouse);
        app.update();
        assert_eq!(noise(&app), (0, 0), "(blasts, hails): no fog and no ships");
    }

    #[test]
    fn the_horn_follows_the_fog_and_the_hail_follows_the_ships() {
        let mut app = App::new();
        app.add_plugins(lighthouse);

        app.world_mut().insert_resource(Fog { thickness: 3 });
        app.update();
        assert_eq!(noise(&app), (3, 0), "(blasts, hails): fog, but no ships");

        app.world_mut().remove_resource::<Fog>();
        let ship = app.world_mut().spawn(Ship).id();
        app.update();
        assert_eq!(noise(&app), (3, 1), "(blasts, hails): a ship, but no fog");

        app.world_mut().despawn(ship);
        app.update();
        assert_eq!(noise(&app), (3, 1), "(blasts, hails): the ship has sailed away");
    }

    #[test]
    fn the_systems_are_unchanged() {
        let mut world = World::new();
        world.init_resource::<Noise>();
        world.run_system_once(hail_ships).unwrap();
        assert_eq!(
            world.resource::<Noise>().hails,
            1,
            "keep the rule out of `hail_ships`: use a run condition"
        );
        assert!(
            world.run_system_once(sound_foghorn).is_err(),
            "`sound_foghorn` should still require `Res<Fog>`: gate it with a run condition"
        );
        let rule = "schedule `sound_foghorn` and `hail_ships` themselves, each with a run condition";
        assert_scheduled(sound_foghorn, rule);
        assert_scheduled(hail_ships, rule);
    }
}
