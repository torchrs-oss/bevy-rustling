//! lifecycle5 -- "The Catalogue That Cannot Lie"
//!
//! "Do you have QA76.7?" To answer, the librarian used to walk past every shelf.
//! Now there is a card catalogue: look up a shelf mark, get the book. But a
//! catalogue is a second copy of the truth, and second copies go stale.
//!
//! In ECS terms: looking through a `Query` for one value costs a visit to every
//! entity, so you keep an *index*, a resource holding a `HashMap<value, Entity>`.
//! A system that refreshes the index leaves it wrong until that system runs. You now
//! have the pieces for an index that is right at *every* moment:
//!
//! * the key is an **immutable** component: it only changes by being replaced;
//! * `on_insert` files a card, with the new value;
//! * `on_discard` pulls the card, while the old value can still be read.
//!
//! One trap is left. When books A and B swap shelf marks, for a moment both have
//! the same mark:
//!
//!     A: "X" -> "Y"    pull card X, file card Y -> A   (B's card is overwritten)
//!     B: "Y" -> "X"    pull card Y ...                 but that is A's card now!
//!
//! So a book may only pull a card that still points at *itself*.
//!
//! Your mission: write both hooks, and attach them to `ShelfMark`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/immutable_components.rs

use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;
use std::collections::HashMap;

/// Where a book stands, such as "QA76.7".
#[derive(Component, Clone)]
#[component(immutable, on_insert = file_card, on_discard = pull_card)]
struct ShelfMark(String);

/// The index: one card per shelf mark, pointing at the book.
#[derive(Resource, Default)]
struct Catalogue {
    cards: HashMap<String, Entity>,
}

impl Catalogue {
    fn find(&self, mark: &str) -> Option<Entity> {
        self.cards.get(mark).copied()
    }
}

fn file_card(mut world: DeferredWorld, context: HookContext) {
    let ShelfMark(mark) = world.get::<ShelfMark>(context.entity).unwrap().clone();
    world
        .resource_mut::<Catalogue>()
        .cards
        .insert(mark, context.entity);
}

fn pull_card(mut world: DeferredWorld, context: HookContext) {
    let ShelfMark(mark) = world.get::<ShelfMark>(context.entity).unwrap().clone();
    let mut catalogue = world.resource_mut::<Catalogue>();
    if catalogue.find(&mark) == Some(context.entity) {
        catalogue.cards.remove(&mark);
    }
}

fn main() {
    let mut world = World::new();
    world.init_resource::<Catalogue>();
    let book = world.spawn(ShelfMark("QA76.7".into())).id();
    println!(
        "QA76.7 -> {:?}",
        world.resource::<Catalogue>().find("QA76.7")
    );
    world.entity_mut(book).insert(ShelfMark("PR2807".into()));
    println!("moved to PR2807:");
    println!(
        "QA76.7 -> {:?}",
        world.resource::<Catalogue>().find("QA76.7")
    );
    println!(
        "PR2807 -> {:?}",
        world.resource::<Catalogue>().find("PR2807")
    );
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> World {
        let mut world = World::new();
        world.init_resource::<Catalogue>();
        world
    }

    fn mark(text: &str) -> ShelfMark {
        ShelfMark(text.to_string())
    }

    fn find(world: &World, text: &str) -> Option<Entity> {
        world.resource::<Catalogue>().find(text)
    }

    #[test]
    fn every_shelved_book_has_a_card() {
        let mut world = library();
        let hamlet = world.spawn(mark("PR2807")).id();
        let rust = world.spawn(mark("QA76.7")).id();
        assert_eq!(
            find(&world, "PR2807"),
            Some(hamlet),
            "Hamlet should have a card"
        );
        assert_eq!(
            find(&world, "QA76.7"),
            Some(rust),
            "the Rust book should have a card"
        );
        assert_eq!(find(&world, "ZZ1"), None, "nothing stands at ZZ1");
    }

    #[test]
    fn a_moved_book_leaves_no_stale_card() {
        let mut world = library();
        let book = world.spawn(mark("PR2807")).id();
        world.entity_mut(book).insert(mark("PR9999"));
        assert_eq!(
            find(&world, "PR9999"),
            Some(book),
            "the book moved to PR9999"
        );
        assert_eq!(
            find(&world, "PR2807"),
            None,
            "the old card should be pulled"
        );
    }

    #[test]
    fn a_lost_book_leaves_no_card() {
        let mut world = library();
        let lost = world.spawn(mark("A1")).id();
        let unmarked = world.spawn(mark("B2")).id();
        assert_eq!(
            world.resource::<Catalogue>().cards.len(),
            2,
            "two books, two cards"
        );

        world.despawn(lost);
        world.entity_mut(unmarked).remove::<ShelfMark>();
        assert_eq!(
            find(&world, "A1"),
            None,
            "a despawned book should have no card"
        );
        assert_eq!(
            find(&world, "B2"),
            None,
            "a book without a mark should have no card"
        );
    }

    #[test]
    fn two_books_can_swap_places() {
        let mut world = library();
        let a = world.spawn(mark("X")).id();
        let b = world.spawn(mark("Y")).id();
        world.entity_mut(a).insert(mark("Y"));
        world.entity_mut(b).insert(mark("X"));
        assert_eq!(
            find(&world, "X"),
            Some(b),
            "book B should now be found at X"
        );
        assert_eq!(
            find(&world, "Y"),
            Some(a),
            "book A should be found at Y: did book B pull A's card when it left?"
        );
    }
}
