//! commands2 -- "The Spirit That Got Away"
//!
//! The rule of the circle: every spirit must be bound the moment it appears.
//! The wizard summons one, then binds every unbound spirit in sight. Yet each
//! night, the newest spirit is loose and rattling the teacups.
//!
//! Commands are DEFERRED. `commands.spawn(..)` only writes an order into a
//! queue. The order is carried out later (at the latest when the schedule
//! finishes), so for the rest of THIS system the new entity is not in any query:
//!
//!     commands.spawn(Ghost);
//!     ghosts.iter().count(); // does not include that ghost!
//!
//! You can still give further orders about it, because `spawn` hands you its
//! `EntityCommands` (and its `.id()`) immediately. Orders run in the sequence
//! you gave them.
//!
//! Your mission: no spirit may be unbound when the night is over, neither the
//! new one nor any stray that was already wandering about.
//!
//! One law of the circle: the summoning is sacred. A spirit always appears as a
//! `Spirit` and nothing else; binding it is a second order.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html

use bevy::prelude::*;

#[derive(Component)]
struct Spirit;

#[derive(Component)]
struct Bound;

fn summon_and_bind(mut commands: Commands, unbound: Query<Entity, (With<Spirit>, Without<Bound>)>) {
    // The newcomer is not in any query yet, so give the order right here.
    commands.spawn(Spirit).insert(Bound);

    // Strays that already exist are found by the query.
    for spirit in &unbound {
        commands.entity(spirit).insert(Bound);
    }
}

fn main() {
    App::new().add_systems(Update, summon_and_bind).run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Returns (all spirits, unbound spirits).
    fn head_count(app: &mut App) -> (usize, usize) {
        let world = app.world_mut();
        let all = world.query_filtered::<(), With<Spirit>>().iter(world).count();
        let mut loose = world.query_filtered::<(), (With<Spirit>, Without<Bound>)>();
        (all, loose.iter(world).count())
    }

    /// Counts spirits that were already bound in the very order that made them.
    #[derive(Resource, Default)]
    struct BornBound(usize);

    #[test]
    fn the_new_spirit_is_bound_at_once() {
        let mut app = App::new();
        app.init_resource::<BornBound>()
            .add_systems(Update, summon_and_bind)
            .add_observer(
                |add: On<Add<Spirit>>, bound: Query<(), With<Bound>>, mut born: ResMut<BornBound>| {
                    born.0 += usize::from(bound.contains(add.entity));
                },
            );

        for night in 1..=3 {
            app.update();
            let (all, loose) = head_count(&mut app);
            assert_eq!(all, night, "exactly one spirit is summoned each night");
            assert_eq!(loose, 0, "a spirit is loose after night {night}");
            assert_eq!(
                app.world().resource::<BornBound>().0,
                0,
                "a spirit appears as `Spirit` alone: bind it with a second order"
            );
        }
    }

    #[test]
    fn strays_are_bound_too() {
        let mut app = App::new();
        app.add_systems(Update, summon_and_bind);
        app.world_mut().spawn(Spirit);
        app.update();

        let (all, loose) = head_count(&mut app);
        assert_eq!(all, 2, "one stray plus one newly summoned spirit");
        assert_eq!(loose, 0, "the stray (or the newcomer) is still loose");
    }
}
