//! queries4 -- "Get That One!"
//!
//! One sheep has wandered off. The dog has to pick it out and head its way.
//!
//! `Entity` can be asked for in a query just like a component, and gives you the
//! ID of each match: `Query<(Entity, &Position)>`. You can keep that ID in a
//! component of your own, and later look up that exact entity:
//!
//! ```ignore
//! match query.get(entity) {
//!     Ok(position) => { /* found it */ }
//!     Err(_) => { /* despawned, or it does not match this query */ }
//! }
//! ```
//!
//! Your mission:
//! * `pick_stray`: put the ID of the sheep with the largest `x` into the dog's
//!   `Chasing` (`None` if there are no sheep).
//! * `steer`: point the dog's `Heading` one step (-1, 0 or 1 on each axis) toward
//!   the sheep it is chasing. If it is chasing nothing, or that sheep is gone,
//!   the heading is 0, 0.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.get

use bevy::prelude::*;

#[derive(Component)]
struct Sheep;

#[derive(Component)]
struct Dog;

#[derive(Component)]
struct Position {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Chasing(Option<Entity>);

#[derive(Component, Debug, PartialEq)]
struct Heading {
    x: i32,
    y: i32,
}

fn pick_stray(
    mut dogs: Query<&mut Chasing, With<Dog>>,
    sheep: Query<(Entity, &Position), With<Sheep>>,
) {
    for mut chasing in &mut dogs {
        let stray = sheep.iter().max_by_key(|(_, position)| position.x);
        chasing.0 = stray.map(|(entity, _)| entity);
    }
}

fn steer(
    mut dogs: Query<(&Position, &Chasing, &mut Heading), With<Dog>>,
    sheep: Query<&Position, With<Sheep>>,
) {
    for (dog, chasing, mut heading) in &mut dogs {
        *heading = match chasing.0.map(|entity| sheep.get(entity)) {
            Some(Ok(target)) => Heading {
                x: (target.x - dog.x).signum(),
                y: (target.y - dog.y).signum(),
            },
            _ => Heading { x: 0, y: 0 },
        };
    }
}

fn spawn_field(mut commands: Commands) {
    commands.spawn((Dog, Position { x: 0, y: 0 }, Chasing(None), Heading { x: 0, y: 0 }));
    commands.spawn((Sheep, Position { x: 8, y: 3 }));
    commands.spawn((Sheep, Position { x: 2, y: 1 }));
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_field)
        .add_systems(Update, (pick_stray, steer).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn dog(world: &mut World, chasing: Option<Entity>) -> Entity {
        let at = Position { x: 4, y: 4 };
        world.spawn((Dog, at, Chasing(chasing), Heading { x: 9, y: 9 })).id()
    }

    #[test]
    fn the_dog_picks_the_easternmost_sheep() {
        let mut app = App::new();
        app.add_systems(Update, pick_stray);
        let world = app.world_mut();
        let dog = dog(world, None);
        world.spawn((Sheep, Position { x: 3, y: 0 }));
        let stray = world.spawn((Sheep, Position { x: 12, y: 0 })).id();
        world.spawn((Sheep, Position { x: 7, y: 0 }));
        world.spawn(Position { x: 50, y: 0 }); // a distant tree
        app.update();

        let chasing = app.world().get::<Chasing>(dog).unwrap().0;
        assert_eq!(chasing, Some(stray), "the dog should chase the sheep with the largest x");
    }

    #[test]
    fn the_dog_heads_for_its_sheep() {
        // The dog stands at (4, 4). Each case: where the sheep is, which way to go.
        for (x, y, dx, dy) in [(10, 4, 1, 0), (1, 9, -1, 1), (4, 1, 0, -1), (0, 0, -1, -1)] {
            let mut app = App::new();
            app.add_systems(Update, steer);
            let world = app.world_mut();
            world.spawn((Sheep, Position { x: 9, y: 9 }));
            let target = world.spawn((Sheep, Position { x, y })).id();
            let dog = dog(world, Some(target));
            app.update();
            assert_eq!(
                app.world().get::<Heading>(dog),
                Some(&Heading { x: dx, y: dy }),
                "one step on each axis toward the sheep in `Chasing`, at ({x}, {y})"
            );

            app.world_mut().despawn(target);
            app.update();
            assert_eq!(
                app.world().get::<Heading>(dog),
                Some(&Heading { x: 0, y: 0 }),
                "the sheep is gone: the dog should stop"
            );
        }
    }

    #[test]
    fn a_dog_chasing_nothing_stands_still() {
        let mut app = App::new();
        app.add_systems(Update, steer);
        let world = app.world_mut();
        world.spawn((Sheep, Position { x: 10, y: 9 }));
        let dog = dog(world, None);
        app.update();
        assert_eq!(
            app.world().get::<Heading>(dog),
            Some(&Heading { x: 0, y: 0 }),
            "`Chasing(None)`: the heading should be 0, 0"
        );
    }
}
