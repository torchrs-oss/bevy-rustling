//! tasks1 -- "The Cold Oven"
//!
//! The bakery opens at dawn. Every order ticket should send a loaf into the
//! oven, but baking is slow and the counter must not stop while it happens.
//! Today the tickets go in and no bread ever comes out.
//!
//! Slow work belongs on a task pool. Bevy's `AsyncComputeTaskPool` runs a
//! future on background threads and hands you back a `Task`:
//!
//! ```ignore
//! let task: Task<u32> = AsyncComputeTaskPool::get().spawn(async { 6 * 7 });
//! ```
//!
//! The `Task` is your only claim on that work: **dropping it cancels it**. The
//! usual home for it is a component on the entity that is waiting for the
//! answer. (How a game takes the answer out again is the next puzzle.)
//!
//! Your mission: keep the ovens burning.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/async_tasks/async_compute.rs

use bevy::prelude::*;
use bevy::tasks::{block_on, futures_lite::future::yield_now, AsyncComputeTaskPool, Task};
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
        // TODO: this bake is thrown away (and cancelled) as soon as it is
        // spawned. Each ticket should hold on to its own, in a `Baking`.
        oven.spawn(bake(ticket.bread, ticket.bell.clone()));
    }
}

fn bakery(app: &mut App) {
    app.add_systems(Update, start_baking);
}

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bakery));
    let (bread, bell) = ("rye", Bell::default());
    bell.ring();
    let ticket = app.world_mut().spawn(Ticket { bread, bell }).id();
    app.update();
    let baking = app.world_mut().entity_mut(ticket).take::<Baking>();
    // The game is over, so there is no harm in standing still until the bread is done.
    println!("Out of the oven: {:?}", baking.map(|baking| block_on(baking.0)));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn order(app: &mut App, bread: &'static str) -> (Entity, Bell) {
        let bell = Bell::default();
        let ticket = Ticket {
            bread,
            bell: bell.clone(),
        };
        (app.world_mut().spawn(ticket).id(), bell)
    }

    /// Takes the task off the ticket and waits for its result. (A test may wait.)
    fn finish(app: &mut App, ticket: Entity) -> String {
        let baking = app.world_mut().entity_mut(ticket).take::<Baking>();
        block_on(baking.expect("the ticket has no `Baking`").0)
    }

    #[test]
    fn a_ticket_holds_on_to_its_bake() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bakery));
        let (rye, bell) = order(&mut app, "rye");
        app.update();
        app.update();
        assert!(
            app.world().get::<Baking>(rye).is_some(),
            "the ticket should keep its `Task` in a `Baking` component: a dropped task is cancelled"
        );
        bell.ring();
        assert_eq!(
            finish(&mut app, rye),
            "fresh rye",
            "the bread burns if a frame waits for it: the bell rings only after two frames"
        );
    }

    #[test]
    fn every_ticket_gets_its_own_bake() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bakery));
        let (rye, rye_bell) = order(&mut app, "rye");
        let (bun, bun_bell) = order(&mut app, "bun");
        app.update();
        assert!(
            !app.world().get::<Baking>(rye).is_some_and(|baking| baking.0.is_finished()),
            "the bell has not rung, so the rye cannot be done yet"
        );
        bun_bell.ring();
        assert_eq!(finish(&mut app, bun), "fresh bun");
        rye_bell.ring();
        assert_eq!(finish(&mut app, rye), "fresh rye");
    }
}
