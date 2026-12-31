//! commands7 -- "The Grand Summoning"
//!
//! Tonight's ritual has a strict timetable:
//!
//!     now          the `Portal` opens
//!     after 1 s    a `Demon` steps out
//!     after 2 s    that demon is `Bound`
//!     after 3 s    portal and demon vanish, and the chronicle records "sealed"
//!
//! One system can order all of it at once with delayed commands:
//!
//!     let mut delayed = commands.delayed();
//!     let owl = delayed.secs(5.0).spawn(Owl).id();  // usable right away
//!     delayed.secs(8.0).entity(owl).despawn();
//!
//! `delayed.secs(t)` behaves like `Commands` whose orders wait `t` seconds,
//! counted from now (not from the previous step). It needs Bevy's time plugin,
//! which is part of `MinimalPlugins`. While `delayed` is alive it borrows
//! `commands`, so give your immediate orders first.
//!
//! Your mission: write the whole timetable into `grand_ritual`. Writing in the
//! chronicle is not a built-in command, so queue a closure for it.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/delayed_commands.rs

use bevy::prelude::*;

#[derive(Component)]
struct Portal;

#[derive(Component)]
struct Demon;

#[derive(Component)]
struct Bound;

#[derive(Resource, Default)]
struct Chronicle(Vec<&'static str>);

fn grand_ritual(mut commands: Commands) {
    let portal = commands.spawn(Portal).id();

    let mut delayed = commands.delayed();
    let demon = delayed.secs(1.0).spawn(Demon).id();
    delayed.secs(2.0).entity(demon).insert(Bound);

    let mut finale = delayed.secs(3.0);
    finale.entity(portal).despawn();
    finale.entity(demon).despawn();
    finale.queue(|world: &mut World| {
        world.resource_mut::<Chronicle>().0.push("sealed");
    });
}

fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .init_resource::<Chronicle>()
        .add_systems(Startup, grand_ritual)
        .update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// An app whose clock advances exactly a quarter of a second per update.
    fn ritual_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)))
            .init_resource::<Chronicle>()
            .add_systems(Startup, grand_ritual);
        app.update(); // the ritual is ordered at time 0
        app
    }

    fn wait_until(app: &mut App, seconds: f32) {
        while app.world().resource::<Time>().elapsed_secs() < seconds {
            app.update();
        }
    }

    /// Returns (portals, demons, bound demons).
    fn census(app: &mut App) -> (usize, usize, usize) {
        let world = app.world_mut();
        let portals = world.query::<&Portal>().iter(world).count();
        let demons = world.query::<&Demon>().iter(world).count();
        let mut bound = world.query_filtered::<(), (With<Demon>, With<Bound>)>();
        (portals, demons, bound.iter(world).count())
    }

    #[test]
    fn the_ritual_follows_the_timetable() {
        let mut app = ritual_app();
        assert_eq!(census(&mut app), (1, 0, 0), "at 0 s: only the portal");

        wait_until(&mut app, 0.75);
        assert_eq!(census(&mut app), (1, 0, 0), "before 1 s: no demon yet");

        wait_until(&mut app, 1.25);
        assert_eq!(census(&mut app), (1, 1, 0), "after 1 s: an unbound demon");

        wait_until(&mut app, 2.25);
        assert_eq!(census(&mut app), (1, 1, 1), "after 2 s: the demon is Bound");

        wait_until(&mut app, 2.75);
        assert_eq!(census(&mut app), (1, 1, 1), "before 3 s: nothing vanishes yet");
        assert!(app.world().resource::<Chronicle>().0.is_empty(), "too early to seal");

        wait_until(&mut app, 3.25);
        assert_eq!(census(&mut app), (0, 0, 0), "after 3 s: portal and demon are gone");
        assert_eq!(app.world().resource::<Chronicle>().0, ["sealed"]);
    }
}
