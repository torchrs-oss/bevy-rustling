//! reflection5 -- "The Partial Witness"
//!
//! "He was tall, sir. With a hat. That is all I saw." A cabman never sees everything,
//! and that is fine: you add what he knows to the description you have. But the new
//! sergeant takes a clean sheet for every witness, and what we knew before is gone.
//!
//! A statement like that is no `Suspect`: most of the fields are missing. It is a
//! *dynamic* value, built at runtime, field by field:
//!
//! ```ignore
//! let mut patch = DynamicStruct::default();
//! patch.insert("cracks", 4u32);         // field names and types, as you like
//! teacup.try_apply(&patch)              // Err if a type does not fit
//! ```
//!
//! `try_apply` changes only the fields that the patch mentions. (`apply` does the
//! same, but panics if a type does not fit.) `ReflectComponent::insert`, on the other
//! hand, builds a whole new component: fields the patch lacks get default values.
//! To reach the existing component, use `ReflectComponent::reflect_mut`:
//!
//! ```ignore
//! stamp.reflect_mut(world.entity_mut(entity))   // Option<Mut<dyn Reflect>>
//! ```
//!
//! Types are strict here: a plain `4` is an `i32`, and does not fit a `u32` field.
//!
//! Your mission: write down what the cabman saw, and keep what others saw before him.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/dynamic_types.rs

use bevy::prelude::*;
use bevy::reflect::structs::DynamicStruct;

#[derive(Component, Reflect, Default, Debug, PartialEq)]
#[reflect(Component, Default)]
struct Suspect {
    height_cm: u32,
    wears_hat: bool,
    scar: String,
    limp: bool,
}

/// The cabman saw a man of 188 cm with a hat. He noticed nothing else.
fn cabmans_statement() -> DynamicStruct {
    let mut statement = DynamicStruct::default();
    // TODO: he also saw the hat. And check the type of the height.
    statement.insert("height_cm", 188);
    statement
}

/// Adds a statement to the component `short_name` of `entity`, and keeps everything
/// that the statement does not mention. Returns `false` if there is no such component
/// on the entity, or if the statement does not fit it.
fn record(world: &mut World, entity: Entity, short_name: &str, statement: &DynamicStruct) -> bool {
    let registry = world.resource::<AppTypeRegistry>().clone();
    let registry = registry.read();
    let Some(reflect_component) = registry
        .get_with_short_type_path(short_name)
        .and_then(|registration| registration.data::<ReflectComponent>())
    else {
        return false;
    };
    // TODO: this is the sergeant's clean sheet. Change the component that is there.
    reflect_component.insert(&mut world.entity_mut(entity), statement, &registry);
    true
}

fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let suspect = world.spawn(Suspect { scar: "left cheek".into(), limp: true, ..default() }).id();
    println!("Before: {:?}", world.get::<Suspect>(suspect).unwrap());
    let recorded = record(world, suspect, "Suspect", &cabmans_statement());
    println!("Recorded: {recorded}");
    println!("After:  {:?}", world.get::<Suspect>(suspect).unwrap());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Reflect, Default, Debug, PartialEq)]
    #[reflect(Component, Default)]
    struct Carriage {
        wheels: u32,
        colour: String,
    }

    #[test]
    fn old_clues_survive_a_new_statement() {
        let mut app = App::new();
        let world = app.world_mut();
        let entity = world.spawn(Carriage { wheels: 4, colour: "black".into() }).id();
        let mut statement = DynamicStruct::default();
        statement.insert("colour", "dark green".to_string());
        assert!(record(world, entity, "Carriage", &statement), "the statement fits a Carriage");
        assert_eq!(
            world.get::<Carriage>(entity),
            Some(&Carriage { wheels: 4, colour: "dark green".into() }),
            "nobody mentioned the wheels, so they should not have changed"
        );
    }

    #[test]
    fn the_cabmans_statement_is_recorded() {
        let mut app = App::new();
        let world = app.world_mut();
        let known = Suspect { height_cm: 0, wears_hat: false, scar: "left cheek".into(), limp: true };
        let entity = world.spawn(known).id();
        assert!(
            record(world, entity, "Suspect", &cabmans_statement()),
            "the statement should fit a Suspect: do the types of its fields match?"
        );
        assert_eq!(
            world.get::<Suspect>(entity),
            Some(&Suspect { height_cm: 188, wears_hat: true, scar: "left cheek".into(), limp: true }),
            "the height and the hat are new, the scar and the limp were known before"
        );
        assert!(
            cabmans_statement().field("scar").is_none() && cabmans_statement().field("limp").is_none(),
            "the cabman never mentioned a scar or a limp"
        );
    }

    #[test]
    fn nonsense_is_refused_without_a_panic() {
        let mut app = App::new();
        let world = app.world_mut();
        let entity = world.spawn(Carriage { wheels: 4, colour: "black".into() }).id();
        let mut nonsense = DynamicStruct::default();
        nonsense.insert("wheels", "round".to_string());
        assert!(
            !record(world, entity, "Carriage", &nonsense),
            "a String does not fit the field `wheels`, so `record` should return false"
        );
        assert_eq!(world.get::<Carriage>(entity).unwrap().wheels, 4);

        assert!(
            !record(world, entity, "Suspect", &cabmans_statement()),
            "this entity is no Suspect, so there is nothing to add the statement to"
        );
        assert!(world.get::<Suspect>(entity).is_none(), "a carriage should not become a Suspect");
    }
}
