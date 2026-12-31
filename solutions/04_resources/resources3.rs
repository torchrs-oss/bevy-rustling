//! resources3 -- "A Key for Every Box"
//!
//! The bank needs one numbered key per safe deposit box. How many boxes there
//! are is written in the `Charter`, which differs from branch to branch.
//!
//! `Default::default()` takes no arguments, so it cannot look anything up.
//! `init_resource` actually asks for the `FromWorld` trait, which receives
//! the whole `World`:
//!
//! ```ignore
//! impl FromWorld for Sign {
//!     fn from_world(world: &mut World) -> Self {
//!         let name = world.resource::<BankName>().0.clone();
//!         Sign(format!("Welcome to {name}"))
//!     }
//! }
//! ```
//!
//! Every `Default` type gets `FromWorld` for free, so a type has one or the
//! other, never both.
//!
//! Your mission: make `init_resource` cut the keys `1, 2, ..., boxes`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/trait.FromWorld.html

use bevy::prelude::*;

#[derive(Resource)]
struct Charter {
    boxes: u32,
}

#[derive(Resource)]
struct KeyRack {
    keys: Vec<u32>,
}

impl FromWorld for KeyRack {
    fn from_world(world: &mut World) -> Self {
        let boxes = world.resource::<Charter>().boxes;
        KeyRack {
            keys: (1..=boxes).collect(),
        }
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Charter { boxes: 5 })
        .init_resource::<KeyRack>();
    println!("Keys on the rack: {:?}", app.world().resource::<KeyRack>().keys);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn rack_for(boxes: u32) -> Vec<u32> {
        let mut app = App::new();
        app.insert_resource(Charter { boxes })
            .init_resource::<KeyRack>();
        app.world().resource::<KeyRack>().keys.clone()
    }

    #[test]
    fn a_small_branch_gets_three_keys() {
        assert_eq!(rack_for(3), vec![1, 2, 3], "one key per box in the charter");
    }

    #[test]
    fn a_big_branch_gets_twelve_keys() {
        assert_eq!(rack_for(12), (1..=12).collect::<Vec<_>>(), "read the charter!");
    }
}
