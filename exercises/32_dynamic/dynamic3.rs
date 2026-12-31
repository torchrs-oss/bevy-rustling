//! dynamic3 -- "Wanted: Scales, No Fur"
//!
//! Customers walk in with the strangest wishes. "Something with scales, please. No
//! fur, I am allergic. And it should fly *or* swim." You cannot write a
//! `Query<Entity, (With<Scales>, Without<Fur>)>` for a wish you hear at noon, because
//! that type is fixed when the lab is compiled.
//!
//! A `QueryBuilder` puts a query together while the program runs:
//!
//! ```ignore
//! let mut builder = QueryBuilder::<Entity, With<Pet>>::new(world);
//! builder.with_id(tail);              // like With<Tail>
//! builder.without_id(bark);           // like Without<Bark>
//! builder.or(|any| {                  // like Or<(With<Meow>, With<Purr>)>
//!     any.with_id(meow);
//!     any.with_id(purr);
//! });
//! let mut query = builder.build();    // a normal `QueryState`
//! for pet in query.iter(world) { .. }
//! ```
//!
//! The types in `<..>` are the part you do know in advance: what the loop gives you
//! and which filter always applies. Every call after that narrows the query further.
//! (`With<Specimen>` matters: resources live on entities too, and "has no fur" is true
//! for every one of them!)
//!
//! Your mission: the clerk treats every rule as "must have". Teach him the others. He
//! hands over the finished query, so the query itself has to know all the rules.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/prelude/struct.QueryBuilder.html

use bevy::ecs::component::ComponentId;
use bevy::prelude::*;

#[derive(Component)]
struct Specimen;
#[derive(Component)]
struct Fur;
#[derive(Component)]
struct Scales;
#[derive(Component)]
struct Wings;
#[derive(Component)]
struct Fins;

/// One line of a customer's wish. A specimen must satisfy all lines.
enum Rule {
    /// The specimen has this trait.
    Has(ComponentId),
    /// The specimen does not have this trait.
    Lacks(ComponentId),
    /// The specimen has at least one of these traits.
    AnyOf(Vec<ComponentId>),
}

/// Turns a wish into a query that finds exactly the right specimens.
fn build_query(world: &mut World, wish: &[Rule]) -> QueryState<Entity, With<Specimen>> {
    let mut builder = QueryBuilder::<Entity, With<Specimen>>::new(world);
    for rule in wish {
        match rule {
            Rule::Has(id) => {
                builder.with_id(*id);
            }
            // TODO: "no fur, please" must not send the customer home with a bear.
            Rule::Lacks(id) => {
                builder.with_id(*id);
            }
            // TODO: one of these traits is enough.
            Rule::AnyOf(ids) => {
                for id in ids {
                    builder.with_id(*id);
                }
            }
        }
    }
    builder.build()
}

fn main() {
    let mut world = World::new();
    let scales = world.register_component::<Scales>();
    let fur = world.register_component::<Fur>();
    let wings = world.register_component::<Wings>();
    let fins = world.register_component::<Fins>();
    world.spawn((Specimen, Name::new("dragon"), Scales, Wings));
    world.spawn((Specimen, Name::new("carp"), Scales, Fins));
    world.spawn((Specimen, Name::new("lizard"), Scales));
    world.spawn((Specimen, Name::new("furry dragon"), Scales, Wings, Fur));

    let wish = [Rule::Has(scales), Rule::Lacks(fur), Rule::AnyOf(vec![wings, fins])];
    let mut query = build_query(&mut world, &wish);
    for specimen in query.iter(&world) {
        println!("May I suggest the {}?", world.get::<Name>(specimen).unwrap());
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use Rule::*;

    /// Runs a wish in a lab with six animals (and one winged lamp that is no specimen).
    fn names(wish: impl FnOnce([ComponentId; 4]) -> Vec<Rule>) -> Vec<String> {
        let mut world = World::new();
        let ids = [
            world.register_component::<Fur>(),
            world.register_component::<Scales>(),
            world.register_component::<Wings>(),
            world.register_component::<Fins>(),
        ];
        world.spawn((Specimen, Name::new("bear"), Fur));
        world.spawn((Specimen, Name::new("bat"), Fur, Wings));
        world.spawn((Specimen, Name::new("lizard"), Scales));
        world.spawn((Specimen, Name::new("dragon"), Scales, Wings));
        world.spawn((Specimen, Name::new("carp"), Scales, Fins));
        world.spawn((Specimen, Name::new("flying fish"), Scales, Wings, Fins));
        world.spawn((Name::new("winged lamp"), Wings));

        // The query itself must do all the choosing: nothing is filtered afterwards.
        let mut query = build_query(&mut world, &wish(ids));
        let mut names: Vec<_> = query
            .iter(&world)
            .map(|e| world.get::<Name>(e).expect("found a nameless entity").to_string())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn has_means_must_have() {
        let found = names(|[_, scales, wings, _]| vec![Has(scales), Has(wings)]);
        assert_eq!(found, ["dragon", "flying fish"], "wish: scales and wings");
    }

    #[test]
    fn lacks_means_must_not_have() {
        let found = names(|[fur, ..]| vec![Lacks(fur)]);
        assert_eq!(found, ["carp", "dragon", "flying fish", "lizard"], "wish: no fur");
    }

    #[test]
    fn any_of_means_at_least_one() {
        let found = names(|[_, _, wings, fins]| vec![AnyOf(vec![wings, fins])]);
        assert_eq!(found, ["bat", "carp", "dragon", "flying fish"], "wish: wings or fins");
    }

    #[test]
    fn all_lines_of_a_wish_count() {
        let found = names(|[fur, scales, wings, fins]| {
            vec![AnyOf(vec![wings, fins]), Has(scales), Lacks(fur)]
        });
        assert_eq!(
            found,
            ["carp", "dragon", "flying fish"],
            "wish: wings or fins, and scales, and no fur"
        );
        let found = names(|[fur, scales, wings, fins]| {
            vec![AnyOf(vec![fur, scales]), AnyOf(vec![wings, fins]), Lacks(fins)]
        });
        assert_eq!(
            found,
            ["bat", "dragon"],
            "wish: fur or scales, and wings or fins, but no fins"
        );
    }
}
