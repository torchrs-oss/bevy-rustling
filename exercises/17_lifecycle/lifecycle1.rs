//! lifecycle1 -- "No Book Without a Loan Slip"
//!
//! Welcome to the Grand Library, where the rules are older than the roof. The
//! first rule: every book has a loan slip. But the clerks spawn books in a
//! hundred different places, and somebody always forgets the slip.
//!
//! So do not ask the clerks: let the component ask. A component can *require*
//! others. Whenever it is inserted, any required component the entity does not
//! have yet is added along with it:
//!
//!     #[derive(Component)]
//!     #[require(Ink, Pages(100))]   // Ink::default() and Pages(100)
//!     struct Scroll;
//!
//! A bare name uses the type's `Default`; otherwise you write the value you want.
//!
//! Requirements are recursive: requiring `Scroll` also brings `Ink` and `Pages`.
//! When several sources disagree about a value, the most specific one wins:
//! a value given at spawn, then the component's own `#[require]`, then
//! requirements inherited from further down.
//!
//! Your mission: edit only the `#[require]` attributes, so that ordinary books may
//! be borrowed for 21 days, and rare books are books that may not leave at all.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html#required-components

use bevy::prelude::*;

/// How often the book has been borrowed. The default is zero.
#[derive(Component, Debug, Default, PartialEq)]
struct TimesBorrowed(u32);

/// The loan slip: how many days a reader may keep the book.
/// There is deliberately no `Default`: the library must decide.
#[derive(Component, Debug, PartialEq)]
struct LoanDays(u32);

// TODO: a book also needs `LoanDays`, 21 of them.
#[derive(Component, Default)]
#[require(TimesBorrowed)]
struct Book;

// TODO: a rare book is also a `Book`, but its `LoanDays` are 0.
#[derive(Component)]
struct RareBook;

fn main() {
    let mut world = World::new();
    world.spawn((Name::new("A Field Guide to Moss"), Book));
    world.spawn((Name::new("The First Folio"), RareBook));
    let mut slips = world.query::<(&Name, &LoanDays)>();
    for (name, days) in slips.iter(&world) {
        println!("{name}: may be borrowed for {} days", days.0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_brings_its_own_paperwork() {
        let mut world = World::new();
        let book = world.spawn(Book).id();
        assert_eq!(
            world.get::<TimesBorrowed>(book),
            Some(&TimesBorrowed(0)),
            "a new book should start with TimesBorrowed(0)"
        );
        assert_eq!(
            world.get::<LoanDays>(book),
            Some(&LoanDays(21)),
            "spawning just `Book` should bring a 21 day loan slip"
        );
    }

    #[test]
    fn a_rare_book_is_a_book_that_stays_in_the_library() {
        let mut world = World::new();
        let folio = world.spawn(RareBook).id();
        assert!(
            world.get::<Book>(folio).is_some(),
            "a RareBook should bring `Book` with it"
        );
        assert!(
            world.get::<TimesBorrowed>(folio).is_some(),
            "requirements are recursive: Book's paperwork should come too"
        );
        assert_eq!(
            world.get::<LoanDays>(folio),
            Some(&LoanDays(0)),
            "a rare book must not be lent out"
        );
    }

    #[test]
    fn the_librarian_can_still_make_an_exception() {
        let mut world = World::new();
        let bestseller = world.spawn((Book, LoanDays(7))).id();
        let favour = world.spawn((RareBook, LoanDays(1))).id();
        assert_eq!(
            world.get::<LoanDays>(bestseller),
            Some(&LoanDays(7)),
            "a value given at spawn should beat the required one"
        );
        assert_eq!(
            world.get::<LoanDays>(favour),
            Some(&LoanDays(1)),
            "a value given at spawn should beat the required one"
        );
    }
}
