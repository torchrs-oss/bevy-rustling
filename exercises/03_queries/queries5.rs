//! queries5 -- "One Shepherd, One Dog"
//!
//! Trial rules: one shepherd, one dog. The judge has to say when that is broken.
//!
//! When exactly one entity should match, there are two tools:
//!
//! * `Single<D, F>` as a system parameter gives you the item directly, with no
//!   loop. If zero entities (or two or more) match, Bevy silently SKIPS the
//!   whole system.
//! * `query.single()` (or `single_mut()`) returns a `Result`, so your code can
//!   decide what to do. The errors are `QuerySingleError::NoEntities(_)` and
//!   `QuerySingleError::MultipleEntities(_)`.
//!
//! Your mission:
//! * `obey`: a "Come by!" moves the dog one step, but only when there is exactly
//!   one shepherd and exactly one dog.
//! * `judge`: always deliver a verdict: `Ready`, `NoDog` or `TooManyDogs`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Single.html

use bevy::ecs::query::QuerySingleError;
use bevy::prelude::*;

#[derive(Component)]
struct Shepherd;

#[derive(Component)]
struct Dog;

#[derive(Component)]
struct Judge;

#[derive(Component)]
struct ComeBy;

#[derive(Component)]
struct Position(i32);

#[derive(Component, Debug, PartialEq)]
enum Verdict {
    Pending,
    Ready,
    NoDog,
    TooManyDogs,
}

// TODO: with two shepherds shouting, or two dogs, nobody should move.
fn obey(
    calls: Query<&ComeBy, With<Shepherd>>,
    mut dogs: Query<&mut Position, With<Dog>>,
) {
    for _call in &calls {
        for mut position in &mut dogs {
            position.0 += 1;
        }
    }
}

// TODO: this system never runs when the rules are broken, which is exactly when
// the judge is needed. Make it report what is wrong.
fn judge(_dog: Single<&Dog>, mut verdict: Single<&mut Verdict, With<Judge>>) {
    **verdict = Verdict::Ready;
}

fn spawn_trial(mut commands: Commands) {
    commands.spawn((Shepherd, ComeBy));
    commands.spawn((Dog, Position(0)));
    commands.spawn((Judge, Verdict::Pending));
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_trial)
        .add_systems(Update, (obey, judge))
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn steps(shepherds: usize, dogs: usize) -> Vec<i32> {
        let mut app = App::new();
        app.add_systems(Update, obey);
        let world = app.world_mut();
        for _ in 0..shepherds {
            world.spawn((Shepherd, ComeBy));
        }
        let dogs: Vec<Entity> = (0..dogs).map(|_| world.spawn((Dog, Position(0))).id()).collect();
        app.update();
        dogs.iter().map(|&dog| app.world().get::<Position>(dog).unwrap().0).collect()
    }

    #[test]
    fn the_dog_obeys_only_a_clear_call() {
        assert_eq!(steps(1, 1), [1], "one shepherd, one dog: the dog takes one step");
        assert_eq!(steps(0, 1), [0], "no shepherd: the dog waits");
        assert_eq!(steps(2, 1), [0], "two shepherds: the dog is confused and waits");
        assert_eq!(steps(1, 2), [0, 0], "two dogs: neither moves");
    }

    #[test]
    fn the_judge_always_has_a_verdict() {
        let mut app = App::new();
        app.add_systems(Update, judge);
        let judge = app.world_mut().spawn((Judge, Verdict::Pending)).id();

        app.update();
        assert_eq!(app.world().get(judge), Some(&Verdict::NoDog), "no dog on the field");

        let rex = app.world_mut().spawn(Dog).id();
        app.update();
        assert_eq!(app.world().get(judge), Some(&Verdict::Ready), "one dog on the field");

        app.world_mut().spawn(Dog);
        app.update();
        assert_eq!(app.world().get(judge), Some(&Verdict::TooManyDogs), "two dogs on the field");

        app.world_mut().despawn(rex);
        app.update();
        assert_eq!(app.world().get(judge), Some(&Verdict::Ready), "back to one dog");
    }
}
