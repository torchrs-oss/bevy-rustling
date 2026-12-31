//! conflicts5 -- "The Greedy Armourer"
//!
//! After the bout the armourer goes over every piece of equipment, fixing nicked
//! blades and dented masks, and notes the number of repairs in the `Workshop`
//! ledger. To rummage through anything at all, the system uses
//! `Query<EntityMut>`: mutable access to *every* component of each entity.
//!
//! In Bevy a resource is also a component, living on an entity of its own. So
//! "every component of every entity" includes the ledger, which the system also
//! asks for with `ResMut`: `error[B0002]`. Narrowing the query with `With<...>`
//! does not help, as Bevy cannot rule out that a resource entity has that
//! component too. Every resource entity carries the marker `IsResource`, found at
//! `bevy::ecs::resource::IsResource`, and a filter can leave those out.
//!
//! Your mission: keep the `EntityMut` query, but stop it from grabbing resources.
//! All of them, not just the ledger: whatever lives on a resource entity is none
//! of the armourer's business.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/resource/struct.IsResource.html

use bevy::ecs::resource::IsResource;
use bevy::prelude::*;

#[derive(Component)]
struct Blade {
    nicks: u32,
}

#[derive(Component)]
struct Mask {
    dents: u32,
}

#[derive(Resource, Default)]
struct Workshop {
    repairs: u32,
}

/// Fixes whatever is wrong with one item and returns the number of repairs.
fn repair(item: &mut EntityMut) -> u32 {
    let mut repairs = 0;
    if let Some(mut blade) = item.get_mut::<Blade>() {
        repairs += blade.nicks;
        blade.nicks = 0;
    }
    if let Some(mut mask) = item.get_mut::<Mask>() {
        repairs += mask.dents;
        mask.dents = 0;
    }
    repairs
}

fn armourer(mut items: Query<EntityMut, Without<IsResource>>, mut workshop: ResMut<Workshop>) {
    for mut item in &mut items {
        workshop.repairs += repair(&mut item);
    }
}

fn main() {
    let mut app = App::new();
    app.world_mut().spawn(Blade { nicks: 2 });
    app.init_resource::<Workshop>()
        .add_systems(Update, armourer)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// The club's trophy cabinet. Its entity also holds a nicked heirloom blade.
    #[derive(Resource)]
    struct TrophyCase;

    #[test]
    fn all_equipment_is_repaired_and_recorded() {
        let mut app = App::new();
        app.init_resource::<Workshop>().add_systems(Update, armourer);
        let world = app.world_mut();
        let foil = world.spawn(Blade { nicks: 3 }).id();
        let mask = world.spawn(Mask { dents: 2 }).id();
        let kit = world.spawn((Blade { nicks: 1 }, Mask { dents: 4 })).id();
        world.insert_resource(TrophyCase);
        let case = world
            .query_filtered::<Entity, With<TrophyCase>>()
            .single(world)
            .unwrap();
        world.entity_mut(case).insert(Blade { nicks: 9 });
        app.update();

        let world = app.world();
        assert_eq!(world.get::<Blade>(foil).unwrap().nicks, 0, "the foil is still nicked");
        assert_eq!(world.get::<Mask>(mask).unwrap().dents, 0, "the mask is still dented");
        assert_eq!(world.get::<Blade>(kit).unwrap().nicks, 0, "the kit's blade is still nicked");
        assert_eq!(world.get::<Mask>(kit).unwrap().dents, 0, "the kit's mask is still dented");
        assert_eq!(
            world.get::<Blade>(case).unwrap().nicks,
            9,
            "the armourer touched a resource entity: filter out all of them with `IsResource`"
        );
        assert_eq!(world.resource::<Workshop>().repairs, 10, "the ledger is wrong");
    }
}
