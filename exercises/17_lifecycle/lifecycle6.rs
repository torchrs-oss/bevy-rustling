//! lifecycle6 -- "The Restoration Room"
//!
//! Damaged books go down to the restoration room. Readers must not find them on the
//! open shelves, but they still exist: despawning them would lose their data, and
//! the insurance company wants *every* book counted.
//!
//! Insert the built-in `Disabled` component, and an entity becomes invisible to
//! every query that does not mention `Disabled`. All its data stays put, and
//! removing `Disabled` brings it back:
//!
//!     Query<&Book>                     only the enabled books
//!     Query<&Book, With<Disabled>>     only the disabled books
//!     Query<&Book, Allow<Disabled>>    all books, disabled or not
//!
//! The classic trap: a system meant to *wake* a disabled entity cannot see it either,
//! unless its query says so. (Going straight to an entity by its ID, as in
//! `commands.entity(id)`, always works: only queries are filtered.)
//!
//! Your mission: send damaged books to restoration, get the restorer to see her own
//! patients, and give the insurance company an honest number.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/entity_disabling.rs

use bevy::ecs::entity_disabling::Disabled;
use bevy::prelude::*;

#[derive(Component)]
struct Book;

/// How many days of restoration the book still needs.
#[derive(Component)]
struct Damaged(u32);

/// How many books the readers can find.
#[derive(Resource, Default)]
struct OpenShelves(usize);

/// How many books the library owns.
#[derive(Resource, Default)]
struct Insured(usize);

/// Every evening, damaged books leave the open shelves.
fn send_to_restoration(mut commands: Commands, damaged: Query<Entity, With<Damaged>>) {
    for book in &damaged {
        // TODO: hide this book from ordinary queries.
    }
}

/// Every day, one day of work on each book in the restoration room.
// TODO: the restorer works on the hidden books only.
fn restore(mut commands: Commands, mut patients: Query<(Entity, &mut Damaged)>) {
    for (book, mut damage) in &mut patients {
        damage.0 -= 1;
        if damage.0 == 0 {
            // TODO: a finished book must also return to the open shelves.
            commands.entity(book).remove::<Damaged>();
        }
    }
}

fn count_open_shelves(books: Query<&Book>, mut open: ResMut<OpenShelves>) {
    open.0 = books.iter().count();
}

// TODO: the insurance covers all books, wherever they are.
fn count_for_insurance(books: Query<&Book>, mut insured: ResMut<Insured>) {
    insured.0 = books.iter().count();
}

fn library_plugin(app: &mut App) {
    app.init_resource::<OpenShelves>()
        .init_resource::<Insured>()
        .add_systems(
            Update,
            (
                restore,
                send_to_restoration,
                (count_open_shelves, count_for_insurance),
            )
                .chain(),
        );
}

fn main() {
    let mut app = App::new();
    app.add_plugins(library_plugin);
    app.world_mut().spawn(Book);
    app.world_mut().spawn((Book, Damaged(2)));
    for day in 1..=3 {
        app.update();
        let open = app.world().resource::<OpenShelves>().0;
        let insured = app.world().resource::<Insured>().0;
        println!("day {day}: {open} on the shelves, {insured} insured");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Two healthy books, and one that needs two days of work.
    fn library() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(library_plugin);
        app.world_mut().spawn(Book);
        app.world_mut().spawn(Book);
        let torn = app.world_mut().spawn((Book, Damaged(2))).id();
        (app, torn)
    }

    #[test]
    fn damaged_books_are_hidden_from_readers() {
        let (mut app, torn) = library();
        app.update();
        assert_eq!(
            app.world().resource::<OpenShelves>().0,
            2,
            "readers should find only the two healthy books"
        );
        let book = app.world().get_entity(torn);
        assert!(
            book.is_ok_and(|book| book.contains::<Book>() && book.contains::<Damaged>()),
            "the torn book should be hidden, not destroyed or stripped"
        );
        assert!(
            app.world().entity(torn).contains::<Disabled>(),
            "hide the torn book with the built-in `Disabled` component"
        );
    }

    #[test]
    fn the_insurance_counts_every_book() {
        let (mut app, _) = library();
        for day in 1..=4 {
            app.update();
            assert_eq!(
                app.world().resource::<Insured>().0,
                3,
                "day {day}: the library owns three books, in restoration or not"
            );
        }
        app.world_mut().spawn(Book);
        app.world_mut().spawn((Book, Disabled));
        app.update();
        assert_eq!(
            app.world().resource::<Insured>().0,
            5,
            "two books were bought (one of them disabled): count them, do not assume three"
        );
    }

    #[test]
    fn restored_books_return_after_two_days_of_work() {
        let (mut app, torn) = library();
        app.update(); // evening of day 1: sent down
        assert_eq!(
            app.world().get::<Damaged>(torn).map(|damage| damage.0),
            Some(2),
            "the restorer should only work on books that are in the restoration room"
        );

        app.update(); // first day of work
        assert_eq!(
            app.world().get::<Damaged>(torn).map(|damage| damage.0),
            Some(1),
            "after one day of work, one more should be left: can the restorer see the book?"
        );
        assert_eq!(
            app.world().resource::<OpenShelves>().0,
            2,
            "it is not finished yet"
        );

        app.update(); // second day of work
        assert!(
            app.world().get::<Damaged>(torn).is_none(),
            "after two days of work the book is as good as new"
        );
        assert_eq!(
            app.world().resource::<OpenShelves>().0,
            3,
            "the restored book should be back on the open shelves"
        );
    }
}
