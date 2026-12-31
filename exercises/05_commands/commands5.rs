//! commands5 -- "Names in the Grimoire"
//!
//! At midnight the wizard banishes every spirit marked for exile, then blesses
//! every name written in the grimoire. But the grimoire is old: some of those
//! names belong to spirits that are long gone, or are leaving this very moment.
//! Blessing thin air makes the whole tower explode.
//!
//! A command can fail when it is finally carried out. Calling `insert` on an
//! entity that no longer exists is an error, and by default a command error
//! panics. Some commands have a forgiving twin that shrugs and does nothing:
//! `try_insert`, `try_remove`, `try_despawn`.
//!
//! (`commands.get_entity(id)` returns an `Err` for an entity that is already
//! gone. It cannot foresee a despawn that is still waiting in the queue.)
//!
//! Your mission: bless every spirit that is still around after midnight, and
//! survive the names of those that are not.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/error_handling.rs

use bevy::prelude::*;

#[derive(Component)]
struct Exiled;

#[derive(Component)]
struct Blessed;

/// Every spirit the wizard has ever written down.
#[derive(Resource)]
struct Grimoire(Vec<Entity>);

fn midnight(
    mut commands: Commands,
    exiled: Query<Entity, With<Exiled>>,
    grimoire: Res<Grimoire>,
) {
    for spirit in &exiled {
        commands.entity(spirit).despawn();
    }

    // TODO: some of these spirits no longer exist by the time the order is
    // carried out. Bless the others without blowing up.
    for &spirit in &grimoire.0 {
        commands.entity(spirit).insert(Blessed);
    }
}

fn main() {
    App::new()
        .insert_resource(Grimoire(Vec::new()))
        .add_systems(Update, midnight)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midnight_passes_without_explosions() {
        let mut app = App::new();
        app.add_systems(Update, midnight);
        let world = app.world_mut();
        let long_gone = world.spawn_empty().id();
        world.despawn(long_gone);
        let leaving = world.spawn(Exiled).id();
        let casper = world.spawn_empty().id();
        let boo = world.spawn_empty().id();
        world.insert_resource(Grimoire(vec![long_gone, casper, leaving, boo]));

        app.update();

        let world = app.world();
        assert!(world.get_entity(leaving).is_err(), "exiled spirits must be despawned");
        for spirit in [casper, boo] {
            assert!(
                world.get::<Blessed>(spirit).is_some(),
                "every spirit still around must be Blessed"
            );
        }
    }
}
