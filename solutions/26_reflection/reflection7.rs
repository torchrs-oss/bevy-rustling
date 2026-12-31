//! reflection7 -- "The Great Inspection"
//!
//! The last night of the case. Every suspect stands in the drawing room, and the
//! detective walks along the row with her glass. She wants *everything* about each
//! of them, on one list. She does not know beforehand what she will find.
//!
//! You are going to build a small entity inspector, like those in game editors.
//!
//! * Which components? `registry.iter()` gives you every registration. Those with a
//!   `ReflectComponent` can be asked about an entity:
//!   `stamp.reflect(world.entity(e))` is `None` if the entity lacks that component.
//! * What is it called? `registration.type_info().type_path_table().short_path()`
//! * What is inside? `reflect_ref()` tells you which kind of value you have:
//!
//! ```ignore
//! match value.reflect_ref() {
//!     ReflectRef::Struct(s) => {}       // s.field_len(), s.name_at(i), s.field_at(i)
//!     ReflectRef::TupleStruct(t) => {}  // t.field_len(), t.field(i)
//!     _ => {}                           // numbers, text, lists, enums, ...
//! }
//! ```
//!
//! The rules of the list (`tests` has examples):
//! 1. There are lines for every component on the entity that has a `ReflectComponent`.
//!    Other components are skipped.
//! 2. A struct or a tuple struct is opened, and so are the ones inside it, however
//!    deep. The line starts with the short name of the component, then the path:
//!    `Coat.pocket.coins`, or `Height.0` for a tuple struct.
//! 3. Anything else is not opened. Its line is the path, ` = `, and the value
//!    formatted with `{:?}`: `Coat.pocket.coins = 3`.
//! 4. A component without any fields gets a line with only its name: `Butler`.
//! 5. The lines are sorted alphabetically (the registry has no useful order).
//!
//! Your mission: write `inspect`. A recursive helper function is a good idea.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/reflection/reflection_types.rs

use bevy::prelude::*;
use bevy::reflect::ReflectRef;

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Butler;

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Height(f32);

#[derive(Component, Reflect)]
#[reflect(Component)]
struct Coat {
    colour: String,
    pocket: Pocket,
}

#[derive(Reflect)]
struct Pocket {
    coins: u32,
    papers: Vec<String>,
}

/// Not reflected: nobody can see this through the glass.
#[derive(Component)]
struct Guilt(u32);

fn describe(path: String, value: &dyn PartialReflect, lines: &mut Vec<String>) {
    let fields: Vec<(String, &dyn PartialReflect)> = match value.reflect_ref() {
        ReflectRef::Struct(s) => (0..s.field_len())
            .map(|i| (s.name_at(i).unwrap().to_string(), s.field_at(i).unwrap()))
            .collect(),
        ReflectRef::TupleStruct(t) => {
            (0..t.field_len()).map(|i| (i.to_string(), t.field(i).unwrap())).collect()
        }
        _ => {
            lines.push(format!("{path} = {value:?}"));
            return;
        }
    };
    if fields.is_empty() {
        lines.push(path);
        return;
    }
    for (name, field) in fields {
        describe(format!("{path}.{name}"), field, lines);
    }
}

/// Lists everything that reflection can see on `entity`.
fn inspect(world: &World, entity: Entity) -> Vec<String> {
    let registry = world.resource::<AppTypeRegistry>().read();
    let mut lines = Vec::new();
    for registration in registry.iter() {
        let Some(component) = registration
            .data::<ReflectComponent>()
            .and_then(|reflect_component| reflect_component.reflect(world.entity(entity)))
        else {
            continue;
        };
        let name = registration.type_info().type_path_table().short_path();
        describe(name.to_string(), component.as_partial_reflect(), &mut lines);
    }
    lines.sort();
    lines
}

fn main() {
    let mut app = App::new();
    let pocket = Pocket { coins: 3, papers: vec!["train ticket".into()] };
    let coat = Coat { colour: "grey".into(), pocket };
    let suspect = app.world_mut().spawn((Butler, Height(1.88), coat, Guilt(100))).id();
    println!("The detective's list:");
    for line in inspect(app.world(), suspect) {
        println!("  {line}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Reflect)]
    #[reflect(Component)]
    enum Mood {
        Calm,
        Nervous { sweat: u32 },
    }

    #[derive(Component, Reflect)]
    #[reflect(Component)]
    struct Luggage(Trunk, u32);

    #[derive(Reflect)]
    struct Trunk {
        lock: Lock,
        label: String,
    }

    #[derive(Reflect)]
    struct Lock(bool);

    /// Reflected, but without `#[reflect(Component)]`.
    #[derive(Component, Reflect)]
    struct Whisper(u32);

    #[track_caller]
    fn check(components: impl Bundle, expected: &[&str], rule: &str) {
        let mut app = App::new();
        app.world_mut().spawn((Butler, Height(9.9), Mood::Calm)); // somebody else
        let suspect = app.world_mut().spawn(components).id();
        let lines = inspect(app.world(), suspect);
        let mut sorted = lines.clone();
        sorted.sort();
        assert_eq!(sorted, expected, "{rule} (compared after sorting)");
        assert_eq!(lines, expected, "the right lines, but they are not sorted (rule 5)");
    }

    #[test]
    fn fields_are_listed_with_their_values() {
        check(Height(1.5), &["Height.0 = 1.5"], "a tuple struct is opened by position");
        let pocket = Pocket { coins: 3, papers: vec!["ticket".into()] };
        check(
            Coat { colour: "grey".into(), pocket },
            &[
                "Coat.colour = \"grey\"",
                "Coat.pocket.coins = 3",
                "Coat.pocket.papers = [\"ticket\"]",
            ],
            "structs are opened, structs inside them too, but lists are not",
        );
    }

    #[test]
    fn unknown_components_are_opened_to_the_bottom() {
        let trunk = Trunk { lock: Lock(true), label: "Dover".into() };
        check(
            (Luggage(trunk, 2), Mood::Nervous { sweat: 5 }),
            &[
                "Luggage.0.label = \"Dover\"",
                "Luggage.0.lock.0 = true",
                "Luggage.1 = 2",
                "Mood = Nervous { sweat: 5 }",
            ],
            "structs are opened however deep it goes, but an enum is not opened (rules 2 and 3)",
        );
    }

    #[test]
    fn a_component_without_fields_is_only_a_name() {
        check((Height(2.0), Butler), &["Butler", "Height.0 = 2.0"], "no fields, only a name (rule 4)");
    }

    #[test]
    fn what_cannot_be_reflected_is_skipped() {
        check((Guilt(100), Whisper(3), Butler), &["Butler"], "skip what has no ReflectComponent");
        check((), &[], "there is nothing to say about an empty entity");
    }
}
