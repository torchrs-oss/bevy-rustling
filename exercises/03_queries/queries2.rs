//! queries2 -- "That'll Do, Dog"
//!
//! The shepherd whistles "walk on!" and EVERYTHING on the field shuffles west:
//! the sheep, the dog, even the gate. Time to be picky.
//!
//! A query takes a second type parameter, a *filter*, which narrows down which
//! entities match without fetching any data:
//!
//! * `With<Sheep>`                -- only entities that have `Sheep`
//! * `Without<Asleep>`            -- only entities that lack `Asleep`
//! * `(With<A>, Without<B>)`      -- a tuple means AND
//! * `Or<(With<A>, With<B>)>`     -- either one is enough
//!
//! ```ignore
//! Query<&mut Position, (With<Sheep>, Without<Asleep>)>
//! ```
//!
//! Your mission:
//! * `walk_on`: only sheep that are awake step west.
//! * `bark`: the dog barks once at every sheep that is `Lost` OR `Tangled`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Or.html

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;

#[derive(Component)]
struct Asleep;

#[derive(Component)]
struct Lost;

#[derive(Component)]
struct Tangled;

#[derive(Component)]
struct Position(i32);

/// How many times the dog has barked at this thing.
#[derive(Component)]
struct Barks(u32);

// TODO: only sheep that are not asleep should walk.
fn walk_on(mut query: Query<&mut Position>) {
    for mut position in &mut query {
        position.0 -= 1;
    }
}

// TODO: a sheep in either kind of trouble deserves one bark. Non-sheep get none.
fn bark(mut query: Query<&mut Barks, (With<Lost>, With<Tangled>)>) {
    for mut barks in &mut query {
        barks.0 += 1;
    }
}

fn spawn_field(mut commands: Commands) {
    commands.spawn((Sheep, Position(5), Barks(0)));
    commands.spawn((Sheep, Asleep, Position(7), Barks(0)));
    commands.spawn((Sheep, Lost, Position(9), Barks(0)));
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_field)
        .add_systems(Update, (walk_on, bark))
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_waking_sheep_walk() {
        let mut app = App::new();
        app.add_systems(Update, walk_on);
        let world = app.world_mut();
        let awake = world.spawn((Sheep, Position(5))).id();
        let asleep = world.spawn((Sheep, Asleep, Position(5))).id();
        let gate = world.spawn(Position(5)).id();
        app.update();

        let at = |e| app.world().get::<Position>(e).unwrap().0;
        assert_eq!(at(awake), 4, "an awake sheep should step west");
        assert_eq!(at(asleep), 5, "a sleeping sheep must not move");
        assert_eq!(at(gate), 5, "only sheep walk: the gate must stay where it is");
    }

    #[test]
    fn troubled_sheep_get_one_bark_each() {
        let mut app = App::new();
        app.add_systems(Update, bark);
        let world = app.world_mut();
        let fine = world.spawn((Sheep, Barks(0))).id();
        let lost = world.spawn((Sheep, Lost, Barks(0))).id();
        let tangled = world.spawn((Sheep, Tangled, Barks(0))).id();
        let both = world.spawn((Sheep, Lost, Tangled, Barks(0))).id();
        let frisbee = world.spawn((Lost, Barks(0))).id();
        app.update();

        let barks = |e| app.world().get::<Barks>(e).unwrap().0;
        assert_eq!(barks(fine), 0, "a sheep with no trouble gets no bark");
        assert_eq!(barks(lost), 1, "a lost sheep gets a bark");
        assert_eq!(barks(tangled), 1, "a tangled sheep gets a bark");
        assert_eq!(barks(both), 1, "doubly unlucky sheep are still barked at only once");
        assert_eq!(barks(frisbee), 0, "the dog does not bark at a lost frisbee");
    }
}
