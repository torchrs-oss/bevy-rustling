//! commands4 -- "Closing Time"
//!
//! Summoned creatures are only on loan. Each turn the hourglass of every guest
//! runs down by one, and when it reaches zero the guest must be banished,
//! entirely. No empty husks may be left lying on the floor.
//!
//! `commands.entity(id).despawn()` removes an entity and all its components.
//! It is perfectly safe to order this while looping over a query: the order is
//! deferred, so nothing disappears from under your feet mid-loop.
//!
//! A query can fetch the entity ID next to the components:
//! `Query<(Entity, &mut Hourglass)>`.
//!
//! Your mission: banish every guest whose hourglass has run out.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html#method.despawn

use bevy::prelude::*;

/// Turns left before the summoned guest has to leave.
#[derive(Component)]
struct Hourglass(u32);

/// Furniture. It was never summoned and is never banished.
#[derive(Component)]
struct Cauldron;

fn run_hourglasses(mut commands: Commands, mut guests: Query<(Entity, &mut Hourglass)>) {
    for (guest, mut hourglass) in &mut guests {
        hourglass.0 = hourglass.0.saturating_sub(1);

        if hourglass.0 == 0 {
            commands.entity(guest).despawn();
        }
    }
}

fn main() {
    App::new().add_systems(Update, run_hourglasses).run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guests_leave_when_their_time_is_up() {
        let mut app = App::new();
        app.add_systems(Update, run_hourglasses);
        let world = app.world_mut();
        let imp = world.spawn(Hourglass(1)).id();
        let djinn = world.spawn(Hourglass(3)).id();
        let cauldron = world.spawn(Cauldron).id();

        app.update();
        let world = app.world();
        assert!(world.get_entity(imp).is_err(), "the imp's time is up: despawn it");
        assert!(world.get_entity(djinn).is_ok(), "the djinn still has 2 turns");

        app.update();
        assert!(app.world().get_entity(djinn).is_ok(), "the djinn still has 1 turn");

        app.update();
        let world = app.world();
        assert!(world.get_entity(djinn).is_err(), "the djinn's time is up");
        assert!(world.get_entity(cauldron).is_ok(), "leave the furniture alone");
    }
}
