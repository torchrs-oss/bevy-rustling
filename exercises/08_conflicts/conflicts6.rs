//! conflicts6 -- "The Grand Final"
//!
//! Some parameters do more than fetch data: they decide whether the system runs.
//!
//! * `Single<D, F>`     runs only if exactly one entity matches.
//! * `Populated<D, F>`  is a `Query` that runs only if at least one matches.
//! * `Option<Single<..>>` always runs, and is `None` instead of skipping.
//!
//! A skip is *silent*: no panic, no log. That is handy when intended and baffling
//! when not. (`Single` is still a query, so the B0001 rule applies to it too.)
//!
//! Your mission: run the final. The rules for each system are:
//!
//! 1. `advance`: the Red and Blue fencers each step one metre towards the other.
//! 2. `catch_breath`: *every* fencer regains 1 stamina.
//! 3. `tick_clock`: the clock counts frames, but only while at least one fencer
//!    is in the hall.
//! 4. `announce`: every frame the herald says either `<name> is the champion!`
//!    or, if there is no champion, `No champion yet.`
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fallible_params.rs

use bevy::prelude::*;

#[derive(Component)]
struct Fencer;

#[derive(Component)]
struct Red;

#[derive(Component)]
struct Blue;

#[derive(Component)]
struct Champion;

#[derive(Component)]
struct Position(i32);

#[derive(Component)]
struct Stamina(u32);

#[derive(Resource, Default)]
struct BoutClock(u32);

#[derive(Resource, Default)]
struct Herald(String);

// TODO: this panics. Make the two parameters provably disjoint.
fn advance(
    mut red: Single<&mut Position, With<Red>>,
    mut blue: Single<&mut Position, With<Blue>>,
) {
    red.0 += 1;
    blue.0 -= 1;
}

// TODO: with two fencers in the hall, nobody gets any rest. Why?
fn catch_breath(mut stamina: Single<&mut Stamina, With<Fencer>>) {
    stamina.0 += 1;
}

// TODO: the clock runs even when the hall is empty. Add a parameter that makes
// Bevy skip this system while there is no `Fencer`.
fn tick_clock(mut clock: ResMut<BoutClock>) {
    clock.0 += 1;
}

// TODO: announce the `Name` of the `Champion`, or that there is none yet.
fn announce(mut herald: ResMut<Herald>) {}

fn open_the_hall(mut commands: Commands) {
    commands.spawn((Fencer, Red, Position(-2), Stamina(3)));
    commands.spawn((Fencer, Blue, Position(2), Stamina(3)));
}

fn main() {
    App::new()
        .init_resource::<BoutClock>()
        .init_resource::<Herald>()
        .add_systems(Startup, open_the_hall)
        .add_systems(Update, (advance, catch_breath, tick_clock, announce))
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_finalists_advance() {
        let mut app = App::new();
        app.add_systems(Update, advance);
        let red = app.world_mut().spawn((Fencer, Red, Position(-3))).id();
        let blue = app.world_mut().spawn((Fencer, Blue, Position(3))).id();
        app.update();

        assert_eq!(app.world().get::<Position>(red).unwrap().0, -2, "Red should step forward");
        assert_eq!(app.world().get::<Position>(blue).unwrap().0, 2, "Blue should step forward");
    }

    #[test]
    fn every_fencer_catches_their_breath() {
        let mut app = App::new();
        app.add_systems(Update, catch_breath);
        let world = app.world_mut();
        let first = world.spawn((Fencer, Stamina(2))).id();
        let second = world.spawn((Fencer, Stamina(6))).id();
        let spectator = world.spawn(Stamina(0)).id();
        app.update();

        let stamina = |e| app.world().get::<Stamina>(e).unwrap().0;
        assert_eq!(stamina(first), 3, "the first fencer got no rest");
        assert_eq!(stamina(second), 7, "the second fencer got no rest");
        assert_eq!(stamina(spectator), 0, "only fencers should rest");
    }

    #[test]
    fn the_clock_only_runs_while_someone_is_fencing() {
        let mut app = App::new();
        app.init_resource::<BoutClock>().add_systems(Update, tick_clock);
        app.update();
        assert_eq!(app.world().resource::<BoutClock>().0, 0, "the hall is still empty");
        assert!(
            app.world_mut().run_system_once(tick_clock).is_err(),
            "Bevy should skip `tick_clock` in an empty hall, because of one of its parameters"
        );

        app.world_mut().spawn(Fencer);
        app.update();
        app.world_mut().spawn(Fencer);
        app.update();
        assert_eq!(app.world().resource::<BoutClock>().0, 2, "the clock should have run twice");
    }

    #[test]
    fn the_herald_always_has_something_to_say() {
        let mut app = App::new();
        app.init_resource::<Herald>().add_systems(Update, announce);
        app.update();
        assert_eq!(app.world().resource::<Herald>().0, "No champion yet.");

        let winner = app.world_mut().spawn((Name::new("Zorra"), Champion)).id();
        app.world_mut().spawn(Name::new("Bruno"));
        app.update();
        assert_eq!(app.world().resource::<Herald>().0, "Zorra is the champion!");

        app.world_mut().despawn(winner);
        app.update();
        assert_eq!(app.world().resource::<Herald>().0, "No champion yet.");

        app.world_mut().spawn((Name::new("Inigo"), Champion));
        app.update();
        assert_eq!(
            app.world().resource::<Herald>().0,
            "Inigo is the champion!",
            "announce the champion's own `Name`"
        );
    }
}
