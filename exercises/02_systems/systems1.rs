//! systems1 -- "The Gear That Would Not Turn"
//!
//! Meet Tock, a clockwork automaton who has been gathering dust in an attic.
//! You wind the key, Tock just stares. Somewhere a gear is not turning.
//!
//! In Bevy a *system* is nothing special: a plain Rust function whose parameters
//! say what it needs from the World. `Query<&mut Gear>` means "lend me every
//! `Gear` component, I want to change them".
//!
//! Writing the function is only half the job. It never runs until the `App` is
//! told about it, and in which *schedule* it belongs:
//!
//! ```ignore
//! app.add_systems(Update, my_system); // `Update` runs once every frame
//! ```
//!
//! `app.update()` runs exactly one frame.
//!
//! Your mission: make Tock's gear turn on every frame.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

/// How many teeth the gear has advanced so far.
#[derive(Component)]
struct Gear(u32);

fn place_gear(mut commands: Commands) {
    commands.spawn(Gear(0));
}

fn turn_gear(mut gears: Query<&mut Gear>) {
    for mut gear in &mut gears {
        gear.0 += 1;
        println!("*click* the gear is at tooth {}", gear.0);
    }
}

/// Puts Tock together: everything the App should run is registered here.
fn assemble(app: &mut App) {
    app.add_systems(Startup, place_gear);
    // TODO: `turn_gear` is written but never runs. Have it run every frame.
}

fn main() {
    let mut app = App::new();
    assemble(&mut app);
    for _frame in 0..3 {
        app.update();
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gear_turns_once_per_frame() {
        let mut app = App::new();
        assemble(&mut app);

        let mut frames = 0;
        for target in [3, 8] {
            while frames < target {
                app.update();
                frames += 1;
            }
            let world = app.world_mut();
            let gear = world.query::<&Gear>().single(world).expect("Tock has exactly one gear");
            assert_eq!(gear.0, target, "the gear should advance one tooth in every frame");
        }
    }
}
