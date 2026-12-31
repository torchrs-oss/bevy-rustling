//! queries1 -- "Sheep That Stay Put"
//!
//! Welcome to the sheepdog trial! Before the dog can herd anything, the sheep
//! have to be able to walk.
//!
//! A `Query` is how a system asks the World for components. Name what you want,
//! and how you want it:
//!
//! * `Query<&Position>`                 -- read every `Position`
//! * `Query<&mut Position>`             -- change every `Position`
//! * `Query<(&mut Position, &Stride)>`  -- only entities that have BOTH
//!
//! To change things you loop with `&mut query`, and the item binding needs `mut`:
//! `for (mut position, stride) in &mut query { ... }`.
//!
//! Your mission: the sheep think they are walking, but they never get anywhere.
//! Make `walk` really move them.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Position {
    x: i32,
    y: i32,
}

/// How far a sheep walks each frame.
#[derive(Component)]
struct Stride {
    x: i32,
    y: i32,
}

// TODO: every entity with a `Stride` should really move by that much each frame.
fn walk(query: Query<(&Position, &Stride)>) {
    for (position, stride) in &query {
        let mut next = *position; // a copy of the sheep's position...
        next.x += stride.x;
        next.y += stride.y; // ...which is forgotten right here
    }
}

fn spawn_flock(mut commands: Commands) {
    commands.spawn((Position { x: 0, y: 0 }, Stride { x: 1, y: 0 }));
    commands.spawn((Position { x: 5, y: 5 }, Stride { x: 0, y: -1 }));
}

fn report(query: Query<&Position>) {
    for position in &query {
        println!("A sheep stands at {}, {}", position.x, position.y);
    }
}

fn main() {
    App::new()
        .add_systems(Startup, spawn_flock)
        .add_systems(Update, (walk, report).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheep_walk_and_fence_posts_do_not() {
        let mut app = App::new();
        app.add_systems(Update, walk);
        let world = app.world_mut();
        let east = world.spawn((Position { x: 0, y: 0 }, Stride { x: 1, y: 0 })).id();
        let south = world.spawn((Position { x: 5, y: 5 }, Stride { x: 0, y: -2 })).id();
        let west = world.spawn((Position { x: -4, y: 2 }, Stride { x: -3, y: 4 })).id();
        let post = world.spawn(Position { x: 9, y: 9 }).id();

        app.update();
        app.update();

        let at = |e| *app.world().get::<Position>(e).unwrap();
        assert_eq!(at(east), Position { x: 2, y: 0 }, "the first sheep should have walked east twice");
        assert_eq!(at(south), Position { x: 5, y: 1 }, "the second sheep should have walked south twice");
        assert_eq!(at(west), Position { x: -10, y: 10 }, "every sheep walks by its own Stride");
        assert_eq!(at(post), Position { x: 9, y: 9 }, "fence posts have no Stride and must not move");
    }
}
