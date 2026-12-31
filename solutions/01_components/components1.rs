//! components1 -- "Labels for the Hive"
//!
//! Welcome to the beehive! Every bee is an *entity*: nothing but an ID. What a
//! bee is and what it carries are *components* stuck onto that ID. A component
//! is an ordinary Rust type that derives `Component`, and it can take any shape:
//!
//! ```ignore
//! #[derive(Component)] struct Drone;                  // marker: no data
//! #[derive(Component)] struct Age(u32);               // tuple struct
//! #[derive(Component)] struct Home { x: i32, y: i32 } // named fields
//! ```
//!
//! `world.spawn((A, B, C))` creates one entity holding all three, and `.id()`
//! tells you which entity that was. (`World` is the box holding all the data.)
//!
//! Your mission: the queen's three labels are plain Rust types, and Bevy will not
//! accept them yet. Turn each of them into a component.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html

use bevy::prelude::*;

// Marker, tuple struct and named fields: `derive(Component)` works on all three.

/// Marks the one and only queen.
#[derive(Component)]
struct Queen;

/// Milligrams of nectar in a bee's belly.
#[derive(Component, Debug, PartialEq)]
struct Nectar(u32);

/// A bee's wings.
#[derive(Component, Debug, PartialEq)]
struct Wings {
    beats_per_second: u32,
}

fn spawn_queen(world: &mut World) -> Entity {
    let wings = Wings {
        beats_per_second: 230,
    };
    world.spawn((Queen, Nectar(5), wings)).id()
}

fn main() {
    let mut world = World::new();
    let queen = spawn_queen(&mut world);
    println!("Her Majesty is entity {queen}.");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_queen_wears_all_her_labels() {
        let mut world = World::new();
        let queen = spawn_queen(&mut world);

        assert!(world.get::<Queen>(queen).is_some(), "the queen lost her crown");
        assert_eq!(world.get::<Nectar>(queen), Some(&Nectar(5)), "wrong nectar");
        let wings = Wings {
            beats_per_second: 230,
        };
        assert_eq!(world.get::<Wings>(queen), Some(&wings), "wrong wings");
    }
}
