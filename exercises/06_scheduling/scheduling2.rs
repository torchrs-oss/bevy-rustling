//! scheduling2 -- "The Burger Line"
//!
//! A burger is built from the bottom up: bun, patty, cheese, lettuce, bun.
//! The previous cook pinned up a few `.before`/`.after` notes, but not enough
//! of them, so some burgers leave the kitchen inside out.
//!
//! When systems form one straight line, don't write the rules pair by pair.
//! Call `.chain()` on the tuple: each system runs after the one to its left.
//!
//! ```ignore
//! app.add_systems(Update, (wash, chop, fry).chain()); // wash, then chop, then fry
//! ```
//!
//! Your mission: make every burger come out in the right order. All five steps
//! stay in `Update`, and each burger starts from an empty `Burger`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

/// The burger being built, listed from bottom to top.
#[derive(Resource, Default)]
struct Burger(Vec<&'static str>);

fn bottom_bun(mut burger: ResMut<Burger>) {
    burger.0.push("bottom bun");
}

fn add_patty(mut burger: ResMut<Burger>) {
    burger.0.push("patty");
}

fn melt_cheese(mut burger: ResMut<Burger>) {
    burger.0.push("cheese");
}

fn add_lettuce(mut burger: ResMut<Burger>) {
    burger.0.push("lettuce");
}

fn top_bun(mut burger: ResMut<Burger>) {
    burger.0.push("top bun");
}

fn kitchen(app: &mut App) {
    app.init_resource::<Burger>();
    // TODO: these sticky notes leave gaps. Replace them so that the five steps
    // always happen in burger order.
    app.add_systems(
        Update,
        (
            top_bun.after(bottom_bun),
            add_lettuce,
            melt_cheese.after(add_patty),
            add_patty.after(bottom_bun),
            bottom_bun,
        ),
    );
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.update();
    println!("Order up: {:?}", app.world().resource::<Burger>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{ScheduleBuildSettings, SingleThreadedExecutor};

    /// Builds the kitchen, then shuffles every order in `Update` that you did
    /// not declare. The same seed always gives the same shuffle.
    fn shuffled_kitchen(seed: u64) -> App {
        let mut app = App::new();
        kitchen(&mut app);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule.set_build_settings(ScheduleBuildSettings {
                shuffle_seed: Some(seed),
                ..default()
            });
        });
        app
    }

    #[test]
    fn every_burger_is_built_bottom_up() {
        const BURGER: [&str; 5] = ["bottom bun", "patty", "cheese", "lettuce", "top bun"];
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.insert_resource(Burger::default());
            app.world_mut().run_schedule(Update);
            assert_eq!(
                app.world().resource::<Burger>().0,
                BURGER,
                "shuffle {seed}: this burger was stacked wrong (all five steps belong in `Update`, in order)"
            );
        }
    }
}
