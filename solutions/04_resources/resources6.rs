//! resources6 -- "The Midnight Head Count"
//!
//! The auditor counts everyone in the vault by counting entities. She keeps
//! finding far more "people" than there are, though nobody else is there.
//!
//! The secret: in Bevy, resources live on entities too. Each resource is a
//! component on an entity of its own, which also carries the marker
//! `IsResource` (`bevy::ecs::resource::IsResource`). A broad query such as
//! `Query<Entity>` matches those entities like any others, including the
//! ones Bevy creates for its own resources. A query filter can leave them
//! out.
//!
//! Your mission (the whole chapter at once):
//! * count only the real occupants, whatever components they have (or lack);
//! * audit only while an `AuditOrder` resource exists;
//! * number the audits 1, 2, 3, ... skipping frames without an order;
//! * record `(audit number, head count)` in the `AuditBook`;
//! * the book's `title` is `"Audit book of <bank name>"`, taken from the
//!   `Charter` when the book is created;
//! * `open_audit` must not overwrite a book that already exists.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/resource/struct.IsResource.html

use bevy::ecs::resource::IsResource;
use bevy::prelude::*;

#[derive(Resource)]
struct Charter {
    bank_name: &'static str,
}

#[derive(Resource)]
struct AuditOrder;

#[derive(Resource)]
struct AuditBook {
    title: String,
    entries: Vec<(u32, usize)>,
}

impl FromWorld for AuditBook {
    fn from_world(world: &mut World) -> Self {
        let bank_name = world.resource::<Charter>().bank_name;
        AuditBook {
            title: format!("Audit book of {bank_name}"),
            entries: Vec::new(),
        }
    }
}

fn night_audit(
    everyone: Query<Entity, Without<IsResource>>,
    order: Option<Res<AuditOrder>>,
    mut audits: Local<u32>,
    mut book: ResMut<AuditBook>,
) {
    if order.is_none() {
        return;
    }
    *audits += 1;
    let heads = everyone.iter().count();
    book.entries.push((*audits, heads));
}

fn open_audit(app: &mut App) {
    app.init_resource::<AuditBook>()
        .add_systems(Update, night_audit);
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Charter { bank_name: "Bevy" })
        .insert_resource(AuditOrder);
    app.world_mut().spawn_empty();
    open_audit(&mut app);
    app.update();
    let book = app.world().resource::<AuditBook>();
    println!("{}: {:?}", book.title, book.entries);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Someone with a component the auditor has never heard of.
    #[derive(Component)]
    struct Stranger;

    /// Yet another resource: not a person!
    #[derive(Resource)]
    struct Paperwork;

    fn bank() -> App {
        let mut app = App::new();
        app.insert_resource(Charter { bank_name: "Ferris" });
        open_audit(&mut app);
        app
    }

    fn entries(app: &App) -> Vec<(u32, usize)> {
        app.world().resource::<AuditBook>().entries.clone()
    }

    #[test]
    fn only_real_occupants_are_counted() {
        let mut app = bank();
        app.insert_resource(AuditOrder);
        app.world_mut().spawn_empty();
        app.world_mut().spawn(Stranger);
        app.world_mut().spawn(Name::new("Bob"));
        app.update();
        assert_eq!(entries(&app), [(1, 3)], "three occupants are in the vault");
    }

    #[test]
    fn audits_happen_only_on_order_and_are_numbered() {
        let mut app = bank();
        app.update();
        assert_eq!(entries(&app), [], "no order, no audit");
        app.insert_resource(AuditOrder);
        app.world_mut().spawn(Stranger);
        app.update();
        app.world_mut().remove_resource::<AuditOrder>();
        app.update();
        app.insert_resource(AuditOrder).insert_resource(Paperwork);
        app.world_mut().spawn(Stranger);
        app.update();
        assert_eq!(entries(&app), [(1, 1), (2, 2)], "wrong audit book");
    }

    #[test]
    fn the_book_is_named_after_the_bank() {
        for bank_name in ["Ferris", "Gopher"] {
            let mut app = App::new();
            app.insert_resource(Charter { bank_name });
            open_audit(&mut app);
            let title = &app.world().resource::<AuditBook>().title;
            let expected = format!("Audit book of {bank_name}");
            assert_eq!(title, &expected, "the title should name the `Charter`'s bank");
        }
    }

    #[test]
    fn an_existing_book_is_kept() {
        let mut app = App::new();
        app.insert_resource(Charter { bank_name: "Ferris" })
            .insert_resource(AuditBook {
                title: "Old book".to_string(),
                entries: vec![(9, 9)],
            });
        open_audit(&mut app);
        assert_eq!(entries(&app), [(9, 9)], "the old records were thrown away");
    }
}
