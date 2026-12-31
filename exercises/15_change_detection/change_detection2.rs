//! change_detection2 -- "The Visitor Counter"
//!
//! The museum counts its visitors at the door. Tonight the counter says that
//! 3000 people came in. There are two of them, and they keep wandering from room
//! to room.
//!
//! `Changed<T>` answers "was `T` written since I last looked?". Every write
//! counts, including the very first one. `Added<T>` is narrower: it matches only
//! when `T` has *arrived* on the entity since this system last ran.
//!
//! So everything `Added` is also `Changed`, but not the other way round. Writing
//! to a component, or inserting a new value over an old one, changes it without
//! adding it.
//!
//! Your mission: count every arrival exactly once. Somebody who goes home and
//! comes back has arrived again.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/query/struct.Added.html

use bevy::prelude::*;

/// A visitor, and the number of the room they are standing in.
#[derive(Component)]
struct Visitor {
    room: u32,
}

#[derive(Resource, Default)]
struct VisitorCount(u32);

// TODO: a visitor who merely walks into another room is not a new visitor.
fn count_arrivals(arrivals: Query<(), Changed<Visitor>>, mut count: ResMut<VisitorCount>) {
    for _ in &arrivals {
        count.0 += 1;
    }
}

fn wander(mut visitors: Query<&mut Visitor>) {
    for mut visitor in &mut visitors {
        visitor.room = (visitor.room + 1) % 10;
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<VisitorCount>()
        .add_systems(Update, (wander, count_arrivals).chain());
    app.world_mut().spawn(Visitor { room: 0 });
    for _ in 0..5 {
        app.update();
    }
    println!("visitors: {}", app.world().resource::<VisitorCount>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn count(app: &App) -> u32 {
        app.world().resource::<VisitorCount>().0
    }

    #[test]
    fn every_visitor_is_counted_exactly_once() {
        let mut app = App::new();
        app.init_resource::<VisitorCount>()
            .add_systems(Update, (wander, count_arrivals).chain());
        let first = app.world_mut().spawn(Visitor { room: 0 }).id();
        app.world_mut().spawn(Visitor { room: 3 });

        app.update();
        assert_eq!(count(&app), 2, "two visitors walked in");

        app.update();
        app.update();
        assert_eq!(count(&app), 2, "wandering between rooms is not arriving");

        app.world_mut().entity_mut(first).insert(Visitor { room: 7 });
        app.update();
        assert_eq!(
            count(&app),
            2,
            "a new value for a visitor who is already inside is not an arrival"
        );

        app.world_mut().spawn(Visitor { room: 1 });
        app.update();
        assert_eq!(count(&app), 3, "a latecomer should be counted");

        app.world_mut().entity_mut(first).remove::<Visitor>();
        app.update();
        assert_eq!(count(&app), 3, "the counter counts arrivals: going home does not undo one");

        app.world_mut().entity_mut(first).insert(Visitor { room: 0 });
        app.update();
        assert_eq!(
            count(&app),
            4,
            "coming back is a new arrival: count each time `Visitor` is added"
        );

        app.world_mut()
            .entity_mut(first)
            .remove::<Visitor>()
            .insert(Visitor { room: 2 });
        app.update();
        assert_eq!(
            count(&app),
            5,
            "out and straight back in between two rounds: `Added` still sees a new arrival"
        );
        let world = app.world_mut();
        assert!(
            world.query::<&Visitor>().iter(world).all(|v| v.room < 10),
            "visitors must stay inside the museum"
        );
    }
}
