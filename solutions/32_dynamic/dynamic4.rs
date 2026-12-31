//! dynamic4 -- "Traits Nobody Has Heard Of"
//!
//! Tonight's potions grow traits that exist in no source file: "Moonglow",
//! "Third Elbow". There is no Rust struct for them, and there never will be.
//!
//! A component does not need a Rust type. `world.register_component_with_descriptor`
//! takes a `ComponentDescriptor` (a name, a memory layout, a storage type) and returns
//! a fresh `ComponentId`. This is how scripting languages and mods add components.
//!
//! The price: Bevy can no longer check that your bytes match the layout, so writing a
//! value by id is `unsafe`. The usual answer is to lock the `unsafe` in a small module
//! with a safe front door. That is `mod vat` below: read it, but leave it alone. All
//! its traits hold one `u64`, and only `vat` can make a `TraitId`. Removing needs no
//! value, so it is safe: `world.entity_mut(e).remove_by_id(component_id)`.
//!
//! (If a Rust type does exist, prefer reflection: `ReflectComponent::insert` is safe.)
//!
//! The trap: a Rust type is registered once, but a descriptor has no type to recognise.
//! Registering "Moonglow" twice gives you two unrelated components of the same name!
//!
//! Your mission: keep one id per name in the `TraitBook`, and make "shed" work.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/dynamic.rs

use bevy::prelude::*;
use std::collections::HashMap;
use vat::TraitId;

/// The only place with `unsafe` code. Nothing to fix in here.
mod vat {
    use bevy::ecs::component::*;
    use bevy::prelude::*;
    use bevy::ptr::OwningPtr;
    use std::alloc::Layout;

    /// The id of a trait made by `register`, so its value is known to be a `u64`.
    /// Like any `ComponentId`, use it only in the world that it came from.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct TraitId(ComponentId);

    impl TraitId {
        pub fn component_id(self) -> ComponentId {
            self.0
        }
    }

    /// Registers a NEW component, even if there already is one with this name.
    pub fn register(world: &mut World, name: &str) -> TraitId {
        // SAFETY: the value is a `u64`: it needs no drop function, may be used from
        // any thread, and is not a relationship.
        let descriptor = unsafe {
            ComponentDescriptor::new_with_layout(
                name.to_string(),
                StorageType::Table,
                Layout::new::<u64>(),
                None,  // no drop function
                true,  // mutable
                false, // no summary tick (a change detection optimisation)
                ComponentCloneBehavior::Default,
                None, // not a relationship
            )
        };
        TraitId(world.register_component_with_descriptor(descriptor))
    }

    /// Gives the specimen the trait, or overwrites the strength it had.
    pub fn graft(world: &mut World, specimen: Entity, id: TraitId, strength: u64) {
        OwningPtr::make(strength, |ptr| {
            // SAFETY: a `TraitId` belongs to this world and always stands for a `u64`,
            // which is what `ptr` points at.
            unsafe { world.entity_mut(specimen).insert_by_id(id.0, ptr) };
        });
    }

    pub fn strength(world: &World, specimen: Entity, id: TraitId) -> Option<u64> {
        let ptr = world.get_by_id(specimen, id.0)?;
        // SAFETY: a `TraitId` always stands for a `u64`.
        Some(unsafe { *ptr.deref::<u64>() })
    }
}

/// Every trait discovered so far, by name.
#[derive(Resource, Default)]
struct TraitBook(HashMap<String, TraitId>);

enum Dose {
    Grow(&'static str, u64),
    Shed(&'static str),
}

/// The id for this name. A new name is registered and written into the book.
fn discover(world: &mut World, name: &str) -> TraitId {
    if let Some(&known) = world.resource::<TraitBook>().0.get(name) {
        return known;
    }
    let id = vat::register(world, name);
    world.resource_mut::<TraitBook>().0.insert(name.to_string(), id);
    id
}

fn drink(world: &mut World, specimen: Entity, potion: &[Dose]) {
    for dose in potion {
        match dose {
            Dose::Grow(name, strength) => {
                let id = discover(world, name);
                vat::graft(world, specimen, id, *strength);
            }
            Dose::Shed(name) => {
                if let Some(&id) = world.resource::<TraitBook>().0.get(*name) {
                    world.entity_mut(specimen).remove_by_id(id.component_id());
                }
            }
        }
    }
}

fn main() {
    let mut world = World::new();
    world.init_resource::<TraitBook>();
    let igor = world.spawn(Name::new("Igor")).id();
    drink(&mut world, igor, &[Dose::Grow("Moonglow", 3), Dose::Grow("Third Elbow", 1)]);
    drink(&mut world, igor, &[Dose::Grow("Moonglow", 9), Dose::Shed("Third Elbow")]);
    for (id, info) in world.inspect_entity(igor).unwrap() {
        println!("{id:?}: {}", info.name());
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use Dose::*;

    fn lab() -> (World, Entity, Entity) {
        let mut world = World::new();
        world.init_resource::<TraitBook>();
        let igor = world.spawn(Name::new("Igor")).id();
        let olga = world.spawn(Name::new("Olga")).id();
        (world, igor, olga)
    }

    /// How many components with this name the specimen really has.
    fn count_on(world: &World, specimen: Entity, name: &str) -> usize {
        let components = world.inspect_entity(specimen).unwrap();
        components.filter(|(_, info)| &*info.name() == name).count()
    }

    fn strength(world: &World, specimen: Entity, name: &str) -> Option<u64> {
        let id = *world.resource::<TraitBook>().0.get(name)?;
        vat::strength(world, specimen, id)
    }

    #[test]
    fn a_second_dose_replaces_the_first() {
        let (mut world, igor, _) = lab();
        drink(&mut world, igor, &[Grow("Moonglow", 3)]);
        drink(&mut world, igor, &[Grow("Moonglow", 9)]);
        assert_eq!(
            count_on(&world, igor, "Moonglow"),
            1,
            "Igor glows twice: `Moonglow` was registered again as a second component"
        );
        assert_eq!(strength(&world, igor, "Moonglow"), Some(9), "the last dose counts");
    }

    #[test]
    fn everyone_grows_the_same_trait() {
        let (mut world, igor, olga) = lab();
        drink(&mut world, igor, &[Grow("Gills", 1)]);
        let first = world.resource::<TraitBook>().0["Gills"];
        drink(&mut world, olga, &[Grow("Gills", 5), Grow("Tail", 2)]);
        let second = world.resource::<TraitBook>().0["Gills"];
        assert_eq!(first, second, "Olga's `Gills` must have the same id as Igor's");
        assert_eq!(strength(&world, igor, "Gills"), Some(1), "Igor's gills are unchanged");
        assert_eq!(strength(&world, olga, "Gills"), Some(5), "Olga has gills of her own");
        assert_ne!(second, world.resource::<TraitBook>().0["Tail"], "a tail is not a gill");
    }

    #[test]
    fn shedding_removes_only_that_trait_from_only_that_specimen() {
        let (mut world, igor, olga) = lab();
        drink(&mut world, igor, &[Grow("Tail", 1), Grow("Horns", 2)]);
        drink(&mut world, olga, &[Grow("Tail", 7)]);
        drink(&mut world, igor, &[Shed("Tail")]);
        assert_eq!(count_on(&world, igor, "Tail"), 0, "Igor should have shed his tail");
        assert_eq!(strength(&world, igor, "Horns"), Some(2), "Igor keeps his horns");
        assert_eq!(strength(&world, olga, "Tail"), Some(7), "Olga keeps her tail");
        assert!(world.get::<Name>(igor).is_some(), "Igor keeps his name");

        drink(&mut world, igor, &[Grow("Tail", 4)]);
        assert_eq!(strength(&world, igor, "Tail"), Some(4), "the tail should grow back");
    }

    #[test]
    fn shedding_an_unknown_trait_does_nothing() {
        let (mut world, igor, _) = lab();
        drink(&mut world, igor, &[Shed("Halo")]);
        assert!(world.resource::<TraitBook>().0.is_empty(), "`Halo` was never discovered");
        let mut registered = world.components().iter_registered();
        assert!(
            !registered.any(|(_, info)| &*info.name() == "Halo"),
            "shedding must not register a component"
        );
    }
}
