//! lifecycle2 -- "The Counter at the Loan Desk"
//!
//! A brass counter on the loan desk shows how many books are out. It has to be
//! right whoever lends the book, and also when a book meets its end in a bathtub.
//!
//! A component *hook* is a function that belongs to a component type and runs at a
//! moment in that component's life, at once, whoever caused it:
//!
//!     #[derive(Component)]
//!     #[component(on_add = light_up, on_remove = go_dark)]
//!     struct Lamp;
//!
//!     fn light_up(mut world: DeferredWorld, context: HookContext) { /* .. */ }
//!
//! * `on_add`    -- the entity did not have the component, and now it does.
//! * `on_insert` -- a value was put in place, *even if it replaced an old one*.
//! * `on_remove` -- the component is about to leave: removed, or entity despawned.
//!
//! `context.entity` says which entity it is about. `DeferredWorld` is a `&mut World`
//! that can read and change data, but not spawn, insert or remove directly (for
//! that it has `commands()`).
//! You have met observers for these moments. A type has at most one hook of each
//! kind: it is part of what the component *is*, not something others subscribe to.
//!
//! Your mission: the counter goes up when a loan is renewed, and never comes down.
//! Attach the right hooks to `Borrowed`, and write the missing one.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/component_hooks.rs

use bevy::ecs::{lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;

#[derive(Component)]
struct Book;

/// The brass counter: how many books are out right now?
#[derive(Resource, Default)]
struct LoanDesk {
    books_out: i32,
}

/// On a book that is out. Renewing a loan inserts a fresh `Borrowed` over the old one.
// TODO: count a book when its loan *begins*, not each time it is renewed,
// and make sure `take_back` runs when the loan ends.
#[derive(Component)]
#[component(on_insert = lend_out)]
struct Borrowed {
    days_left: u32,
}

fn lend_out(mut world: DeferredWorld, _context: HookContext) {
    world.resource_mut::<LoanDesk>().books_out += 1;
}

fn take_back(mut world: DeferredWorld, _context: HookContext) {
    // TODO: one book fewer is out.
}

fn main() {
    let mut world = World::new();
    world.init_resource::<LoanDesk>();
    let book = world.spawn((Book, Borrowed { days_left: 21 })).id();
    println!("lent:     {} out", world.resource::<LoanDesk>().books_out);
    world.entity_mut(book).insert(Borrowed { days_left: 21 });
    println!("renewed:  {} out", world.resource::<LoanDesk>().books_out);
    world.entity_mut(book).remove::<Borrowed>();
    println!("returned: {} out", world.resource::<LoanDesk>().books_out);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> World {
        let mut world = World::new();
        world.init_resource::<LoanDesk>();
        world
    }

    fn books_out(world: &World) -> i32 {
        world.resource::<LoanDesk>().books_out
    }

    #[test]
    fn renewing_is_not_borrowing_twice() {
        let mut world = library();
        let book = world.spawn(Book).id();
        assert_eq!(books_out(&world), 0, "nothing has been lent yet");

        world.entity_mut(book).insert(Borrowed { days_left: 21 });
        assert_eq!(books_out(&world), 1, "one book was lent");

        world.entity_mut(book).insert(Borrowed { days_left: 14 });
        assert_eq!(
            books_out(&world),
            1,
            "the loan was renewed, but it is still only one book"
        );
        assert_eq!(world.get::<Borrowed>(book).unwrap().days_left, 14);
    }

    #[test]
    fn returned_books_are_counted_back_in() {
        let mut world = library();
        let first = world.spawn((Book, Borrowed { days_left: 21 })).id();
        world.spawn((Book, Borrowed { days_left: 21 }));
        assert_eq!(books_out(&world), 2, "two books were lent");

        world.entity_mut(first).remove::<Borrowed>();
        assert_eq!(books_out(&world), 1, "one of the two books came back");

        world.entity_mut(first).insert(Borrowed { days_left: 21 });
        assert_eq!(books_out(&world), 2, "the returned book was lent again");
    }

    #[test]
    fn a_drowned_book_is_no_longer_out() {
        let mut world = library();
        let book = world.spawn((Book, Borrowed { days_left: 3 })).id();
        world.entity_mut(book).despawn();
        assert_eq!(
            books_out(&world),
            0,
            "despawning the book should end its loan too"
        );
    }
}
