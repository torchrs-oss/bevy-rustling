//! lifecycle4 -- "Written in Ink"
//!
//! The dial was right for a week. Then the bookbinder came, put heavy leather
//! covers on the worn books, and the dial never moved. The shelf did.
//!
//! The binder's system changes weights through `&mut Weight`. That writes straight
//! into memory: nothing is inserted and nothing discarded, so *no hook runs*.
//!
//! You could ask everyone to please never do that. Or you can make it impossible:
//!
//!     #[derive(Component)]
//!     #[component(immutable)]
//!     struct Fingerprint(u64);
//!
//! An immutable component can be read, inserted, replaced and removed, but
//! `Query<&mut Fingerprint>` does not even compile. The only way to change it is to
//! put a new value in place of the old one, and that runs `on_discard` and `on_insert`.
//!
//! Your mission: make `Weight` immutable. The compiler will then point at the
//! culprit: rewrite `bind_in_leather` so that it *replaces* the weight. (The error,
//! `type mismatch resolving <Weight as Component>::Mutability == Mutable`, means
//! "you asked for `&mut` on an immutable component".)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/immutable_components.rs

use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;

/// The dial: total weight of everything on the shelf.
#[derive(Resource, Default)]
struct ShelfLoad(i32);

// TODO: nobody may change a weight behind the dial's back.
#[derive(Component)]
#[component(on_insert = load, on_discard = unload)]
struct Weight(i32);

/// A worn book, waiting for the binder.
#[derive(Component)]
struct Worn;

fn load(mut world: DeferredWorld, context: HookContext) {
    let weight = world.get::<Weight>(context.entity).unwrap().0;
    world.resource_mut::<ShelfLoad>().0 += weight;
}

fn unload(mut world: DeferredWorld, context: HookContext) {
    let weight = world.get::<Weight>(context.entity).unwrap().0;
    world.resource_mut::<ShelfLoad>().0 -= weight;
}

/// Leather covers make every worn book 2 heavier, and good as new.
// TODO: read the old weight, and insert a new one in its place.
fn bind_in_leather(mut commands: Commands, mut worn: Query<(Entity, &mut Weight), With<Worn>>) {
    for (book, mut weight) in &mut worn {
        weight.0 += 2;
        commands.entity(book).remove::<Worn>();
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<ShelfLoad>()
        .add_systems(Update, bind_in_leather);
    app.world_mut().spawn((Weight(3), Worn));
    println!(
        "before the binder: {}",
        app.world().resource::<ShelfLoad>().0
    );
    app.update();
    println!(
        "after the binder:  {}",
        app.world().resource::<ShelfLoad>().0
    );
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dial_notices_the_binder() {
        let mut app = App::new();
        app.init_resource::<ShelfLoad>()
            .add_systems(Update, bind_in_leather);
        let atlas = app.world_mut().spawn((Weight(3), Worn)).id();
        let novel = app.world_mut().spawn(Weight(1)).id();
        let tome = app.world_mut().spawn((Weight(7), Worn)).id();
        app.update();
        app.update();

        let world = app.world_mut();
        assert_eq!(
            world.get::<Weight>(atlas).unwrap().0,
            5,
            "the worn atlas should be bound exactly once, going from 3 to 5"
        );
        assert_eq!(
            world.get::<Weight>(novel).unwrap().0,
            1,
            "the novel was not worn and should be left alone"
        );
        assert_eq!(
            world.get::<Weight>(tome).unwrap().0,
            9,
            "leather adds 2 to the old weight, whatever it was: the tome weighed 7"
        );
        assert_eq!(
            world.resource::<ShelfLoad>().0,
            15,
            "the books weigh 5 + 1 + 9, but the dial was not told"
        );

        world.despawn(atlas);
        assert_eq!(
            world.resource::<ShelfLoad>().0,
            10,
            "only the novel and the tome are left"
        );
    }

    #[test]
    fn weights_are_written_in_ink() {
        let mut world = World::new();
        let id = world.register_component::<Weight>();
        assert!(
            !world.components().get_info(id).unwrap().mutable(),
            "`Weight` can still be changed through `&mut`: make the component immutable"
        );
    }
}
