//! scheduling3 -- "The Ticket Rail"
//!
//! The waiter system hangs a `Ticket` entity on the rail for every order, and
//! the chef system calls them out. But `Commands` are only a to-do list: the
//! tickets don't exist until the commands are applied, at a "sync point".
//!
//! Good news: when you order one system after another that uses `Commands`,
//! Bevy puts a sync point between them for you, so `.chain()`, `.before()` and
//! `.after()` let the second system see the new entities in the same frame.
//!
//! Each also has an `_ignore_deferred` variant that orders the systems but
//! skips the sync point. Someone here thought that was a clever shortcut.
//!
//! Your mission: the chef must call every `Ticket` on the rail in the
//! frame its order was taken, with both systems staying in `Update`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/schedule/struct.ApplyDeferred.html

use bevy::prelude::*;

/// What the guests have asked for this frame.
#[derive(Resource, Default)]
struct Orders(Vec<&'static str>);

/// What the chef has called out this frame.
#[derive(Resource, Default)]
struct Called(Vec<&'static str>);

#[derive(Component)]
struct Ticket(&'static str);

fn take_orders(mut commands: Commands, orders: Res<Orders>) {
    for &dish in &orders.0 {
        commands.spawn(Ticket(dish));
    }
}

fn call_orders(mut commands: Commands, mut called: ResMut<Called>, tickets: Query<(Entity, &Ticket)>) {
    called.0.clear();
    for (entity, ticket) in &tickets {
        called.0.push(ticket.0);
        commands.entity(entity).despawn();
    }
    called.0.sort();
}

fn kitchen(app: &mut App) {
    app.init_resource::<Orders>().init_resource::<Called>();
    // TODO: the order of these two is right, but the chef still sees an empty
    // rail. Find out why, and fix it.
    app.add_systems(Update, (take_orders, call_orders).chain_ignore_deferred());
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.insert_resource(Orders(vec!["soup", "pie"]));
    app.update();
    println!("Chef shouts: {:?}", app.world().resource::<Called>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_are_called_in_the_frame_they_arrive() {
        let mut app = App::new();
        kitchen(&mut app);

        app.insert_resource(Orders(vec!["soup", "pie"]));
        app.world_mut().run_schedule(Update);
        assert_eq!(
            app.world().resource::<Called>().0,
            ["pie", "soup"],
            "the chef looked at the rail before this frame's tickets were on it (in `Update`)"
        );

        app.insert_resource(Orders(vec!["stew"]));
        app.world_mut().spawn(Ticket("bread")); // hung up by hand
        app.world_mut().run_schedule(Update);
        assert_eq!(
            app.world().resource::<Called>().0,
            ["bread", "stew"],
            "the chef should call exactly the tickets on the rail"
        );
    }
}
