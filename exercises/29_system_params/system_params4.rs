//! system_params4 -- "One Spring Fits All Blades"
//!
//! A pocketknife has one spring design that works for every blade. Pip takes stock
//! of each kind of tool, and so far has a system that counts knives. Copying it for
//! saws, and again for corkscrews, would be silly.
//!
//! A system is a function, and functions can be generic:
//!
//! ```ignore
//! fn bury<T: Component>(things: Query<Entity, With<T>>, mut commands: Commands) { .. }
//!
//! app.add_systems(Update, (bury::<Bone>, bury::<Treasure>));
//! ```
//!
//! Bevy cannot guess `T`, so you name it when you register the system. Every choice
//! of `T` makes a separate system, with its own queries and its own `Local`s.
//!
//! Resources can be generic too. `Stock<Knife>` and `Stock<Saw>` below are two
//! different types, so they are two different resources. (`PhantomData` is there
//! because Rust wants every type parameter to be used by some field.)
//!
//! Your mission: make `take_stock` generic, and let `track` set it up for any kind.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/generic_system.rs

use bevy::prelude::*;
use std::marker::PhantomData;

#[derive(Component)]
struct Knife;

#[derive(Component)]
struct Saw;

/// How many tools of kind `T` Pip owns.
#[derive(Resource)]
struct Stock<T: Component> {
    count: usize,
    kind: PhantomData<T>,
}

impl<T: Component> Default for Stock<T> {
    fn default() -> Self {
        Stock { count: 0, kind: PhantomData }
    }
}

// TODO: this only works for knives. Make it work for any component `T`.
fn take_stock(tools: Query<(), With<Knife>>, mut stock: ResMut<Stock<Knife>>) {
    stock.count = tools.iter().count();
}

/// Starts keeping stock of tools of kind `T`.
fn track<T: Component>(app: &mut App) {
    // TODO: whatever `T` is, this always counts knives.
    app.init_resource::<Stock<Knife>>()
        .add_systems(Update, take_stock);
}

fn main() {
    let mut app = App::new();
    // A generic function that takes `&mut App` is a generic plugin.
    app.add_plugins((track::<Knife>, track::<Saw>));
    app.world_mut().spawn(Knife);
    app.world_mut().spawn(Knife);
    app.world_mut().spawn(Saw);
    app.update();
    for (name, stock) in [
        ("knives", app.world().get_resource::<Stock<Knife>>().map(|s| s.count)),
        ("saws", app.world().get_resource::<Stock<Saw>>().map(|s| s.count)),
    ] {
        println!("{name}: {stock:?}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// A tool that `take_stock` has never heard of.
    #[derive(Component)]
    struct Corkscrew;

    fn count<T: Component>(app: &App) -> usize {
        let kind = std::any::type_name::<T>().rsplit("::").next().unwrap();
        app.world()
            .get_resource::<Stock<T>>()
            .unwrap_or_else(|| panic!("`track::<{kind}>` did not create a `Stock<{kind}>`"))
            .count
    }

    #[test]
    fn a_new_kind_of_tool_can_be_tracked() {
        let mut app = App::new();
        app.add_plugins(track::<Corkscrew>);
        app.world_mut().spawn(Corkscrew);
        app.world_mut().spawn(Knife);
        app.update();
        assert_eq!(count::<Corkscrew>(&app), 1, "there is one corkscrew");
        assert!(
            !app.world().contains_resource::<Stock<Knife>>(),
            "nobody asked to keep track of knives"
        );
    }

    #[test]
    fn every_kind_has_its_own_count() {
        let mut app = App::new();
        app.add_plugins((track::<Knife>, track::<Saw>));
        app.world_mut().spawn_batch([Knife, Knife, Knife]);
        app.world_mut().spawn_batch([Saw, Saw]);
        let both = app.world_mut().spawn((Knife, Saw)).id();
        app.update();
        assert_eq!(count::<Knife>(&app), 4, "wrong number of knives");
        assert_eq!(count::<Saw>(&app), 3, "wrong number of saws");

        app.world_mut().entity_mut(both).remove::<Saw>();
        app.update();
        assert_eq!(count::<Knife>(&app), 4, "wrong number of knives");
        assert_eq!(count::<Saw>(&app), 2, "one saw blade was snapped off");
    }
}
