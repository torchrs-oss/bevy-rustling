//! tasks2 -- "The Baker Who Stared at the Oven"
//!
//! The new apprentice takes bread out of the ovens, but he does it by standing
//! in front of the first oven until it is done. Meanwhile the queue grows, and
//! the rye in oven two sits there getting cold.
//!
//! `block_on(task)` waits for a task to finish. Inside a system that means the
//! whole frame waits too: no input, no movement, no drawing. A game looks in,
//! and if the work is not ready it comes back next frame:
//!
//! ```ignore
//! if let Some(answer) = check_ready(&mut task) {
//!     // use it
//! }
//! ```
//!
//! One catch: a finished task has handed over its result. Polling it again
//! panics, so get rid of it as soon as it has answered.
//!
//! Your mission: serve whichever loaf is ready, without ever standing still.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/tasks/futures/fn.check_ready.html

use bevy::prelude::*;
use bevy::tasks::{
    block_on, futures::check_ready, futures_lite::future::yield_now, AsyncComputeTaskPool, Task,
};
use std::sync::{atomic::AtomicBool, atomic::Ordering, Arc};
use std::time::{Duration, Instant};

/// An order for one kind of bread. The loaf is done when `bell` rings.
#[derive(Component)]
struct Ticket {
    bread: &'static str,
    bell: Bell,
}

/// A bake in progress.
#[derive(Component)]
struct Baking(Task<String>);

#[derive(Component)]
struct Loaf(String);

/// The oven's timer. Whoever holds a copy can ring it.
#[derive(Clone, Default)]
struct Bell(Arc<AtomicBool>);

impl Bell {
    fn ring(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

/// The slow work: it is finished only after the bell rings. (No need to edit.)
async fn bake(bread: &'static str, bell: Bell) -> String {
    let lit = Instant::now();
    while !bell.0.load(Ordering::SeqCst) {
        // A bell that never rings: give up, so nothing waits for ever.
        if lit.elapsed() > Duration::from_secs(5) {
            return format!("burnt {bread}");
        }
        yield_now().await;
    }
    format!("fresh {bread}")
}

fn start_baking(mut commands: Commands, tickets: Query<(Entity, &Ticket), Added<Ticket>>) {
    let oven = AsyncComputeTaskPool::get();
    for (entity, ticket) in &tickets {
        let task = oven.spawn(bake(ticket.bread, ticket.bell.clone()));
        commands.entity(entity).insert(Baking(task));
    }
}

fn take_out_bread(mut commands: Commands, mut ovens: Query<(Entity, &mut Baking)>) {
    for (entity, mut baking) in &mut ovens {
        // TODO: never wait here. Serve the loaf only if it is ready now, and
        // make sure a finished task is never asked a second time.
        let loaf = block_on(&mut baking.0);
        commands.entity(entity).insert(Loaf(loaf));
    }
}

fn bakery(app: &mut App) {
    app.add_systems(Update, (start_baking, take_out_bread).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bakery));
    let (bread, bell) = ("rye", Bell::default());
    bell.ring();
    let ticket = app.world_mut().spawn(Ticket { bread, bell }).id();
    while app.world().get::<Loaf>(ticket).is_none() {
        app.update();
        std::thread::yield_now();
    }
    println!(
        "Out of the oven: {}",
        app.world().get::<Loaf>(ticket).unwrap().0
    );
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs frames until `done`, giving the background threads a turn in between.
    fn update_until(app: &mut App, what: &str, mut done: impl FnMut(&World) -> bool) {
        for _ in 0..100_000 {
            app.update();
            if done(app.world()) {
                return;
            }
            std::thread::yield_now();
        }
        panic!("gave up waiting: {what}");
    }

    fn order(app: &mut App, bread: &'static str) -> (Entity, Bell) {
        let bell = Bell::default();
        let ticket = Ticket {
            bread,
            bell: bell.clone(),
        };
        (app.world_mut().spawn(ticket).id(), bell)
    }

    #[test]
    fn a_ready_loaf_does_not_wait_for_a_slow_one() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bakery));
        let (slow, slow_bell) = order(&mut app, "sourdough");
        let (quick, quick_bell) = order(&mut app, "rye");
        app.update();
        assert!(
            app.world().get::<Loaf>(slow).is_none(),
            "no bell has rung, yet the sourdough is out: the frame stood waiting at the oven"
        );

        quick_bell.ring();
        update_until(&mut app, "the rye is ready and should be served", |world| {
            world.get::<Loaf>(quick).is_some()
        });
        assert_eq!(app.world().get::<Loaf>(quick).unwrap().0, "fresh rye");
        assert!(
            app.world().get::<Loaf>(slow).is_none(),
            "the sourdough's bell has not rung: no frame may wait for it"
        );

        slow_bell.ring();
        update_until(&mut app, "the sourdough should follow", |world| {
            world.get::<Loaf>(slow).is_some()
        });
        assert_eq!(app.world().get::<Loaf>(slow).unwrap().0, "fresh sourdough");
    }

    #[test]
    fn an_emptied_oven_is_left_alone() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bakery));
        // Somebody else's bake: no ticket and no bell, only the task can tell when it is done.
        let task = AsyncComputeTaskPool::get().spawn(async { "plain bun".to_string() });
        let bun = app.world_mut().spawn(Baking(task)).id();
        update_until(&mut app, "a finished `Baking` should be served, ticket or not", |world| {
            world.get::<Loaf>(bun).is_some()
        });
        assert_eq!(app.world().get::<Loaf>(bun).unwrap().0, "plain bun", "serve the task's result");
        app.update();
        assert!(
            app.world().get::<Baking>(bun).is_none(),
            "a served ticket should lose its `Baking`: that task has nothing left to give"
        );
    }
}
