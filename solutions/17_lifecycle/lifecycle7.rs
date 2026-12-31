//! lifecycle7 -- "Opening Day"
//!
//! The Grand Library reopens, and this time the rules live in the components.
//! Readers ask by subject, so one subject now leads to *many* books. The index is a
//! map from subject to a *set* of entities.
//!
//! One new tool. Every component type has a storage:
//!
//!     #[derive(Component)]
//!     #[component(storage = "SparseSet")]
//!     struct Blinking;
//!
//! The default, `"Table"`, is fastest to iterate. `"SparseSet"` is faster to insert
//! and remove, which suits a marker that comes and goes all day. It is purely a
//! performance choice: queries, hooks and everything else behave the same.
//!
//! Your mission, the house rules:
//! 1. Spawning just `Book` brings `TimesBorrowed(0)` and `Subject("unsorted")`.
//! 2. `Subject` cannot be mutated, and `SubjectIndex` always agrees with it. A
//!    subject that has no books left has no entry in the index.
//! 3. `OnLoan` is stored in a sparse set. Each new loan adds 1 to the `TimesBorrowed`
//!    of that book; inserting `OnLoan` on a book already on loan does not.
//! 4. `retire_unread` disables every book that has never been borrowed.
//! 5. `answer_reader` lists the books of the requested subject that are available:
//!    not on loan and not retired. It should start from the index.
//!
//! Hooks run for required components too, so rule 1 will even index lazy clerks' books.
//! Retiring a book does *not* touch the index: `Subject` is still there.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html

use bevy::ecs::{entity_disabling::Disabled, lifecycle::HookContext, world::DeferredWorld};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

#[derive(Component, Debug, Default, PartialEq)]
struct TimesBorrowed(u32);

#[derive(Component)]
#[require(TimesBorrowed, Subject("unsorted"))]
struct Book;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[component(immutable, on_insert = file_subject, on_discard = unfile_subject)]
struct Subject(&'static str);

fn file_subject(mut world: DeferredWorld, context: HookContext) {
    let Subject(subject) = *world.get::<Subject>(context.entity).unwrap();
    let mut index = world.resource_mut::<SubjectIndex>();
    index.0.entry(subject).or_default().insert(context.entity);
}

fn unfile_subject(mut world: DeferredWorld, context: HookContext) {
    let Subject(subject) = *world.get::<Subject>(context.entity).unwrap();
    let mut index = world.resource_mut::<SubjectIndex>();
    if let Some(books) = index.0.get_mut(subject) {
        books.remove(&context.entity);
        if books.is_empty() {
            index.0.remove(subject);
        }
    }
}

#[derive(Resource, Default)]
struct SubjectIndex(HashMap<&'static str, HashSet<Entity>>);

#[derive(Component)]
#[component(storage = "SparseSet", on_add = count_loan)]
struct OnLoan;

fn count_loan(mut world: DeferredWorld, context: HookContext) {
    if let Some(mut times) = world.get_mut::<TimesBorrowed>(context.entity) {
        times.0 += 1;
    }
}

/// The subject the reader at the desk is asking for.
#[derive(Resource)]
struct Request(&'static str);

/// The books handed to the reader, in any order.
#[derive(Resource, Default)]
struct Answer(Vec<Entity>);

fn retire_unread(mut commands: Commands, books: Query<(Entity, &TimesBorrowed), With<Book>>) {
    for (book, times) in &books {
        if times.0 == 0 {
            commands.entity(book).insert(Disabled);
        }
    }
}

fn answer_reader(
    request: Res<Request>,
    index: Res<SubjectIndex>,
    // Retired books are `Disabled`, so this query does not contain them.
    available: Query<(), (With<Book>, Without<OnLoan>)>,
    mut answer: ResMut<Answer>,
) {
    answer.0.clear();
    if let Some(books) = index.0.get(request.0) {
        let books = books.iter().copied();
        answer
            .0
            .extend(books.filter(|book| available.contains(*book)));
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<SubjectIndex>()
        .init_resource::<Answer>()
        .insert_resource(Request("botany"))
        .add_systems(Update, (retire_unread, answer_reader).chain());
    let moss = app
        .world_mut()
        .spawn((Book, Subject("botany"), OnLoan))
        .id();
    app.world_mut().spawn((Book, Subject("botany")));
    app.world_mut().entity_mut(moss).remove::<OnLoan>();
    app.update();
    println!(
        "available on botany: {:?}",
        app.world().resource::<Answer>().0
    );
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::component::StorageType;
    use bevy::ecs::system::RunSystemOnce;

    fn library() -> World {
        let mut world = World::new();
        world.init_resource::<SubjectIndex>();
        world.init_resource::<Answer>();
        world
    }

    fn indexed(world: &World, subject: &str) -> Vec<Entity> {
        let books = world.resource::<SubjectIndex>().0.get(subject);
        let mut books: Vec<Entity> = books.into_iter().flatten().copied().collect();
        books.sort();
        books
    }

    fn ask(world: &mut World, subject: &'static str) -> Vec<Entity> {
        world.insert_resource(Request(subject));
        world.run_system_once(answer_reader).unwrap();
        let mut books = world.resource::<Answer>().0.clone();
        books.sort();
        books
    }

    fn sorted<const N: usize>(mut books: [Entity; N]) -> Vec<Entity> {
        books.sort();
        books.to_vec()
    }

    #[test]
    fn rule_1_books_bring_their_paperwork() {
        let mut world = library();
        let book = world.spawn(Book).id();
        assert_eq!(
            world.get::<TimesBorrowed>(book),
            Some(&TimesBorrowed(0)),
            "spawning `Book` should bring `TimesBorrowed(0)`"
        );
        assert_eq!(
            world.get::<Subject>(book),
            Some(&Subject("unsorted")),
            "spawning `Book` should bring `Subject(\"unsorted\")`"
        );
    }

    #[test]
    fn rule_2_the_subject_index_is_always_right() {
        let mut world = library();
        let moss = world.spawn((Book, Subject("botany"))).id();
        let fern = world.spawn((Book, Subject("botany"))).id();
        let lazy = world.spawn(Book).id();
        assert_eq!(
            indexed(&world, "botany"),
            sorted([moss, fern]),
            "both botany books should be in the index"
        );
        assert_eq!(
            indexed(&world, "unsorted"),
            [lazy],
            "the default subject counts too"
        );

        world.entity_mut(lazy).insert(Subject("botany"));
        world.entity_mut(moss).insert(Subject("poetry"));
        assert_eq!(
            indexed(&world, "botany"),
            sorted([fern, lazy]),
            "moss left, lazy joined"
        );
        assert_eq!(
            indexed(&world, "poetry"),
            [moss],
            "moss turned out to be poetry"
        );

        world.despawn(moss);
        world.entity_mut(fern).remove::<Subject>();
        assert_eq!(
            indexed(&world, "botany"),
            [lazy],
            "fern has no subject any more"
        );
        let mut subjects: Vec<_> = world.resource::<SubjectIndex>().0.keys().collect();
        subjects.sort();
        assert_eq!(
            subjects,
            [&"botany"],
            "subjects without books should have no entry"
        );

        let id = world.register_component::<Subject>();
        assert!(
            !world.components().get_info(id).unwrap().mutable(),
            "`Subject` should be immutable, or the index can be bypassed"
        );
    }

    #[test]
    fn rule_3_loans_are_counted_and_stored_sparsely() {
        let mut world = library();
        let book = world.spawn(Book).id();
        world.entity_mut(book).insert(OnLoan);
        world.entity_mut(book).insert(OnLoan);
        assert_eq!(
            world.get::<TimesBorrowed>(book),
            Some(&TimesBorrowed(1)),
            "one loan, although `OnLoan` was inserted twice"
        );
        world.entity_mut(book).remove::<OnLoan>();
        world.entity_mut(book).insert(OnLoan);
        assert_eq!(
            world.get::<TimesBorrowed>(book),
            Some(&TimesBorrowed(2)),
            "a second loan"
        );

        let id = world.register_component::<OnLoan>();
        let storage = world.components().get_info(id).unwrap().storage_type();
        assert_eq!(
            storage,
            StorageType::SparseSet,
            "`OnLoan` comes and goes all day"
        );
    }

    #[test]
    fn rule_4_unread_books_are_retired() {
        let mut world = library();
        let read = world.spawn((Book, TimesBorrowed(3))).id();
        let unread = world.spawn((Book, TimesBorrowed(0))).id();
        world.run_system_once(retire_unread).unwrap();
        assert!(
            !world.entity(read).contains::<Disabled>(),
            "a popular book stays"
        );
        assert!(
            world.entity(unread).contains::<Disabled>(),
            "an unread book is disabled"
        );
    }

    #[test]
    fn rule_5_readers_only_get_available_books() {
        let mut world = library();
        let botany = Subject("botany");
        let moss = world.spawn((Book, botany, TimesBorrowed(4))).id();
        let fern = world.spawn((Book, botany, TimesBorrowed(1))).id();
        let dull = world.spawn((Book, botany, TimesBorrowed(0))).id();
        world.spawn((Book, Subject("poetry"), TimesBorrowed(9)));
        assert_eq!(
            ask(&mut world, "botany"),
            sorted([moss, fern, dull]),
            "all are in"
        );

        world.entity_mut(fern).insert(OnLoan);
        assert_eq!(
            ask(&mut world, "botany"),
            sorted([moss, dull]),
            "fern is on loan"
        );

        world.run_system_once(retire_unread).unwrap();
        assert_eq!(
            ask(&mut world, "botany"),
            [moss],
            "the dull book was retired"
        );
        assert_eq!(
            indexed(&world, "botany"),
            sorted([moss, fern, dull]),
            "lent and retired books still have a subject, so they stay in the index"
        );
        assert_eq!(
            ask(&mut world, "astrology"),
            [],
            "no such subject in this library"
        );

        world.resource_mut::<SubjectIndex>().0.clear();
        assert_eq!(
            ask(&mut world, "botany"),
            [],
            "`answer_reader` should look in the index instead of searching every book"
        );
    }
}
