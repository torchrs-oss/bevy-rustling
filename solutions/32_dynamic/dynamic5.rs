//! dynamic5 -- "The Mutation Ray"
//!
//! The grand finale. You type a formula, pull the lever, and the ray changes every
//! specimen that fits. `^Wings, Feathers, !Frozen, ?Moonglow` means: grow the wings of
//! everything that has feathers and is not frozen, more so if it glows.
//!
//! In the last query you only wanted to know *which* entities match. Now you want
//! their data, but no Rust type can say what the query fetches. Ask for a
//! `FilteredEntityMut` (or `FilteredEntityRef` to only read): an entity that lets you
//! touch exactly the components that the builder was given access to.
//!
//! ```ignore
//! let mut builder = QueryBuilder::<FilteredEntityMut>::new(world);
//! builder.with_id(a);                      // must have it, but NO access to the value
//! builder.ref_id(b);                       // must have it, may read it
//! builder.mut_id(c);                       // must have it, may read and write it
//! builder.optional(|b| { b.ref_id(d); });  // may read it, if it is there
//! ```
//!
//! The trap: without access, `get_by_id` returns `None`, just as if the entity did
//! not have the component. That promise is what lets Bevy run queries in parallel.
//!
//! `mod vat` holds the `unsafe` code again. New in there: `peek` and `peek_mut`, which
//! read and write a trait of a `FilteredEntityMut`. Both return an `Option`.
//!
//! Your mission: write `aim`, which builds the query, and `fire_ray`, which uses it. The
//! rules are in the comment of `fire_ray`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.FilteredEntityMut.html

use bevy::ecs::world::FilteredEntityMut;
use bevy::prelude::*;
use std::collections::HashMap;
use vat::{TraitId, peek, peek_mut};

/// The only place with `unsafe` code. Nothing to fix in here.
mod vat {
    use bevy::ecs::component::*;
    use bevy::ecs::world::FilteredEntityMut;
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

    pub fn register(world: &mut World, name: &str) -> TraitId {
        // SAFETY: the value is a `u64`: it needs no drop function, may be used from
        // any thread, and is not a relationship.
        let descriptor = unsafe {
            ComponentDescriptor::new_with_layout(
                name.to_string(),
                StorageType::Table,
                Layout::new::<u64>(),
                None, // the rest is explained in dynamic4
                true,
                false,
                ComponentCloneBehavior::Default,
                None,
            )
        };
        TraitId(world.register_component_with_descriptor(descriptor))
    }

    pub fn graft(world: &mut World, specimen: Entity, id: TraitId, strength: u64) {
        OwningPtr::make(strength, |ptr| {
            // SAFETY: a `TraitId` belongs to this world and always stands for a `u64`.
            unsafe { world.entity_mut(specimen).insert_by_id(id.0, ptr) };
        });
    }

    /// The strength of a trait. `None` if it is absent, or the query may not read it.
    pub fn peek(specimen: &FilteredEntityMut, id: TraitId) -> Option<u64> {
        let ptr = specimen.get_by_id(id.0)?;
        // SAFETY: a `TraitId` always stands for a `u64`.
        Some(unsafe { *ptr.deref::<u64>() })
    }

    /// Like `peek`, to change the strength. `None` if the query may not write it.
    pub fn peek_mut<'a>(who: &'a mut FilteredEntityMut, id: TraitId) -> Option<Mut<'a, u64>> {
        let untyped = who.get_mut_by_id(id.0)?;
        // SAFETY: a `TraitId` always stands for a `u64`.
        Some(unsafe { untyped.with_type::<u64>() })
    }
}

#[derive(Component)]
struct Specimen;

/// Every known trait, by name.
#[derive(Resource, Default)]
struct TraitBook(HashMap<String, TraitId>);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Term {
    /// `Name`: the specimen must have this trait.
    Needs,
    /// `!Name`: the specimen must not have this trait.
    Lacks,
    /// `^Name`: the specimen must have this trait, and it will grow.
    Grows,
    /// `?Name`: a catalyst. The specimen may have this trait or not.
    Catalyst,
}

/// Splits a formula: `"^Wings, !Frozen"` becomes `[(Grows, "Wings"), (Lacks, "Frozen")]`.
fn parse(formula: &str) -> Vec<(Term, &str)> {
    let read_term = |term: &str| match term.as_bytes()[0] {
        b'!' => Term::Lacks,
        b'^' => Term::Grows,
        b'?' => Term::Catalyst,
        _ => Term::Needs,
    };
    let terms = formula.split(',').map(str::trim).filter(|term| !term.is_empty());
    terms.map(|t| (read_term(t), t.trim_start_matches(['!', '^', '?']))).collect()
}

/// Builds the query for these terms. It finds only the specimens that fit them all, and
/// may touch only traits that the terms name.
fn aim(
    world: &mut World,
    terms: &[(Term, TraitId)],
) -> QueryState<FilteredEntityMut<'static, 'static>, With<Specimen>> {
    let mut builder = QueryBuilder::<FilteredEntityMut, With<Specimen>>::new(world);
    for (term, id) in terms {
        let id = id.component_id();
        match term {
            Term::Needs => builder.with_id(id),
            Term::Lacks => builder.without_id(id),
            Term::Grows => builder.mut_id(id),
            Term::Catalyst => builder.optional(|b| {
                b.ref_id(id);
            }),
        };
    }
    builder.build()
}

/// Fires the ray at every `Specimen` that fits the formula.
///
/// 1. A name that is not in the `TraitBook` is an `Err` with that name. Nothing changes.
/// 2. A specimen is hit if it fits all `Needs`, `Lacks` and `Grows` terms.
///    A missing catalyst never saves a specimen from being hit.
/// 3. Each `Grows` trait of a specimen that is hit gains 1, plus the strengths of all
///    catalysts that this specimen has, as they were before the ray hit it.
/// 4. Returns how many specimens were hit.
fn fire_ray(world: &mut World, formula: &str) -> Result<usize, String> {
    let mut terms = Vec::new();
    for (term, name) in parse(formula) {
        let Some(&id) = world.resource::<TraitBook>().0.get(name) else {
            return Err(name.to_string());
        };
        terms.push((term, id));
    }

    let mut query = aim(world, &terms);
    let ids_of = |wanted: Term| {
        let matching = terms.iter().filter(move |(term, _)| *term == wanted);
        matching.map(|(_, id)| *id)
    };
    let mut hits = 0;
    for mut specimen in query.iter_mut(world) {
        let boost: u64 = ids_of(Term::Catalyst).filter_map(|id| peek(&specimen, id)).sum();
        for id in ids_of(Term::Grows) {
            if let Some(mut strength) = peek_mut(&mut specimen, id) {
                *strength += 1 + boost;
            }
        }
        hits += 1;
    }
    Ok(hits)
}

fn main() {
    let mut world = World::new();
    let mut book = TraitBook::default();
    for name in ["Wings", "Moonglow"] {
        book.0.insert(name.to_string(), vat::register(&mut world, name));
    }
    let (wings, glow) = (book.0["Wings"], book.0["Moonglow"]);
    world.insert_resource(book);
    let moth = world.spawn(Specimen).id();
    vat::graft(&mut world, moth, wings, 2);
    vat::graft(&mut world, moth, glow, 10);

    println!("hits: {:?}", fire_ray(&mut world, "^Wings, ?Moonglow"));
    println!("hits: {:?}", fire_ray(&mut world, "^Wings, !Moonglow"));
    println!("hits: {:?}", fire_ray(&mut world, "^Whiskers"));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    struct Lab(World);

    impl Lab {
        fn new() -> Self {
            let mut world = World::new();
            let names = ["Wings", "Claws", "Feathers", "Frozen", "Moonglow", "Venom"];
            let book = names.map(|name| (name.to_string(), vat::register(&mut world, name)));
            world.insert_resource(TraitBook(HashMap::from(book)));
            Lab(world)
        }

        fn id(&self, name: &str) -> TraitId {
            self.0.resource::<TraitBook>().0[name]
        }

        fn specimen(&mut self, traits: &[(&str, u64)]) -> Entity {
            let specimen = self.0.spawn(Specimen).id();
            for (name, strength) in traits {
                let id = self.id(name);
                vat::graft(&mut self.0, specimen, id, *strength);
            }
            specimen
        }

        fn strength(&mut self, specimen: Entity, name: &str) -> Option<u64> {
            let id = self.id(name);
            peek(&FilteredEntityMut::from(self.0.entity_mut(specimen)), id)
        }
    }

    #[test]
    fn needs_and_lacks_choose_the_targets() {
        let mut lab = Lab::new();
        let owl = lab.specimen(&[("Wings", 5), ("Feathers", 1)]);
        let bat = lab.specimen(&[("Wings", 5)]);
        let ice_owl = lab.specimen(&[("Wings", 5), ("Feathers", 1), ("Frozen", 1)]);
        let hen = lab.specimen(&[("Feathers", 1)]);

        assert_eq!(fire_ray(&mut lab.0, "^Wings, Feathers, !Frozen"), Ok(1), "only the owl fits");
        assert_eq!(lab.strength(owl, "Wings"), Some(6), "the owl's wings grow by 1");
        assert_eq!(lab.strength(owl, "Feathers"), Some(1), "`Feathers` is only a condition");
        assert_eq!(lab.strength(bat, "Wings"), Some(5), "the bat has no feathers");
        assert_eq!(lab.strength(ice_owl, "Wings"), Some(5), "the ice owl is frozen");
        assert_eq!(lab.strength(hen, "Wings"), None, "the ray grows traits, it adds none");
    }

    #[test]
    fn catalysts_help_but_are_not_required() {
        let mut lab = Lab::new();
        let plain = lab.specimen(&[("Wings", 1)]);
        let glowing = lab.specimen(&[("Wings", 1), ("Moonglow", 10)]);
        let both = lab.specimen(&[("Wings", 1), ("Moonglow", 10), ("Venom", 100)]);

        let hits = fire_ray(&mut lab.0, "^Wings, ?Moonglow, ?Venom");
        assert_eq!(hits, Ok(3), "a specimen without a catalyst is still hit");
        assert_eq!(lab.strength(plain, "Wings"), Some(2), "no catalyst: grow by 1");
        let hint = "grow by 1 + 10 (does your query have access to the catalyst?)";
        assert_eq!(lab.strength(glowing, "Wings"), Some(12), "{hint}");
        assert_eq!(lab.strength(both, "Wings"), Some(112), "both: grow by 1 + 10 + 100");
        assert_eq!(lab.strength(both, "Venom"), Some(100), "a catalyst is not used up");
    }

    #[test]
    fn catalysts_count_as_they_were_before_the_ray() {
        for formula in ["^Moonglow, ^Claws, ?Moonglow", "?Moonglow, ^Claws, ^Moonglow"] {
            let mut lab = Lab::new();
            let imp = lab.specimen(&[("Claws", 2), ("Moonglow", 3)]);
            assert_eq!(fire_ray(&mut lab.0, formula), Ok(1), "the imp fits `{formula}`");
            assert_eq!(lab.strength(imp, "Claws"), Some(6), "2 + 1 + 3 with `{formula}`");
            assert_eq!(lab.strength(imp, "Moonglow"), Some(7), "3 + 1 + 3 with `{formula}`");
        }
    }

    #[test]
    fn an_unknown_trait_jams_the_ray() {
        let mut lab = Lab::new();
        let bat = lab.specimen(&[("Wings", 5)]);
        let result = fire_ray(&mut lab.0, "^Wings, ?Whiskers");
        assert_eq!(result, Err("Whiskers".to_string()), "`Whiskers` is not in the book");
        assert_eq!(lab.strength(bat, "Wings"), Some(5), "a jammed ray changes nothing");
    }

    #[test]
    fn only_specimens_are_hit() {
        let mut lab = Lab::new();
        let visitor = lab.specimen(&[("Claws", 1)]);
        lab.0.entity_mut(visitor).remove::<Specimen>();
        assert_eq!(fire_ray(&mut lab.0, "^Claws"), Ok(0), "the visitor is no `Specimen`");
        assert_eq!(lab.strength(visitor, "Claws"), Some(1), "do not zap the visitors");
        assert_eq!(fire_ray(&mut lab.0, "!Frozen"), Ok(0), "resources are no `Specimen`s");
    }

    #[test]
    fn the_query_does_the_aiming() {
        let mut lab = Lab::new();
        let owl = lab.specimen(&[("Wings", 5), ("Feathers", 1), ("Moonglow", 3), ("Venom", 9)]);
        lab.specimen(&[("Wings", 5)]);
        lab.specimen(&[("Wings", 5), ("Feathers", 1), ("Frozen", 1)]);
        let [wings, glow, venom] = ["Wings", "Moonglow", "Venom"].map(|name| lab.id(name));
        let terms = parse("^Wings, Feathers, !Frozen, ?Moonglow");
        let terms: Vec<_> = terms.into_iter().map(|(term, name)| (term, lab.id(name))).collect();

        let mut query = aim(&mut lab.0, &terms);
        let mut found: Vec<_> = query.iter_mut(&mut lab.0).collect();
        assert_eq!(found.len(), 1, "the query itself should find the owl and nothing else");
        assert_eq!(found[0].id(), owl, "only the owl fits");
        assert!(peek_mut(&mut found[0], wings).is_some(), "wings grow: ask for write access");
        assert_eq!(peek(&found[0], glow), Some(3), "a catalyst counts: ask for read access");
        assert_eq!(peek(&found[0], venom), None, "no access to traits outside the formula");
    }
}
