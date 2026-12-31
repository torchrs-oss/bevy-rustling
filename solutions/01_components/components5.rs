//! components5 -- "The Worker Kit"
//!
//! Spawning a worker means listing the same components over and over, and one
//! day somebody forgets one. A `Bundle` is a named set of components that
//! travel together:
//!
//! ```ignore
//! #[derive(Bundle)]
//! struct PictureBundle { frame: Frame, canvas: Canvas }
//!
//! world.spawn(PictureBundle { frame, canvas }); // same as spawn((frame, canvas))
//! ```
//!
//! A bundle is only packaging. The entity ends up with the separate components
//! (`Frame`, `Canvas`); there is no `PictureBundle` on it to look up later.
//!
//! Your mission: make `WorkerBundle` something Bevy can spawn. Then finish the
//! kit, because workers are leaving the hive without a `Stinger`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/bundle/trait.Bundle.html

use bevy::prelude::*;

#[derive(Component)]
struct Worker;

/// Milligrams of nectar in a bee's belly.
#[derive(Component, Debug, PartialEq)]
struct Nectar(u32);

/// Every worker has one, ready to defend the hive.
#[derive(Component)]
struct Stinger;

// Every field of a bundle is a component (or another bundle).
#[derive(Bundle)]
struct WorkerBundle {
    name: Name,
    worker: Worker,
    nectar: Nectar,
    stinger: Stinger,
}

/// A fresh worker: named, with an empty belly and a sharp stinger.
fn worker(name: &'static str) -> WorkerBundle {
    WorkerBundle {
        name: Name::new(name),
        worker: Worker,
        nectar: Nectar(0),
        stinger: Stinger,
    }
}

fn main() {
    let mut world = World::new();
    let bea = world.spawn(worker("Bea")).id();
    println!("Worker {:?} is kitted out.", world.get::<Name>(bea).map(Name::as_str));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workers_leave_fully_equipped() {
        let mut world = World::new();
        // `WorkerBundle` is a struct: its fields can be named.
        let kit = WorkerBundle {
            nectar: Nectar(0),
            ..worker("Bea")
        };
        let bea = world.spawn(kit).id();

        let name = world.get::<Name>(bea).map(Name::as_str);
        assert_eq!(name, Some("Bea"), "wrong name");
        assert!(world.get::<Worker>(bea).is_some(), "not marked as a Worker");
        assert_eq!(world.get::<Nectar>(bea), Some(&Nectar(0)), "wrong nectar");
        assert!(
            world.get::<Stinger>(bea).is_some(),
            "every worker needs a Stinger"
        );
    }
}
