//! systems5 -- "The Gear Factory"
//!
//! Tock needs a small gear (1 tooth per frame) AND a big one (10 teeth per
//! frame) driving the same dial. Writing a new function for every size of gear
//! would fill the whole workshop.
//!
//! Closures can be systems too. So a normal function can *build* a system,
//! and the closure it returns remembers the settings it captured:
//!
//! ```ignore
//! fn greeter(name: &'static str) -> impl FnMut() {
//!     move || println!("Hello, {name}")
//! }
//! app.add_systems(Update, (greeter("Ada"), greeter("Grace")));
//! ```
//!
//! A closure system takes parameters like any other system, but you have to
//! write their types: `move |mut dials: Query<&mut Dial>| { ... }`.
//! Note that `greeter("Ada")` is *called* here: what gets added is its result.
//!
//! Your mission: make the factory respect `teeth`, then fit both gears.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_closure.rs

use bevy::prelude::*;

/// The position of Tock's dial.
#[derive(Component)]
struct Dial(u32);

fn build_dial(mut commands: Commands) {
    commands.spawn(Dial(0));
}

/// Builds a system that advances every dial by `teeth` each time it runs.
fn gear(teeth: u32) -> impl FnMut(Query<&mut Dial>) {
    // TODO: this closure ignores `teeth`.
    |mut dials: Query<&mut Dial>| {
        for mut dial in &mut dials {
            dial.0 += 1;
        }
    }
}

fn assemble(app: &mut App) {
    app.add_systems(Startup, build_dial);
    app.add_systems(Update, gear(1));
    // TODO: the big 10-tooth gear is missing.
}

fn main() {
    let mut app = App::new();
    assemble(&mut app);
    app.update();

    let world = app.world_mut();
    for dial in world.query::<&Dial>().iter(world) {
        println!("After one frame the dial reads {}", dial.0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn dial(app: &mut App) -> u32 {
        let world = app.world_mut();
        world.query::<&Dial>().single(world).map(|d| d.0).expect("there should be one dial")
    }

    #[test]
    fn the_factory_builds_gears_of_any_size() {
        for teeth in [7, 25] {
            let mut app = App::new();
            app.add_systems(Update, gear(teeth));
            app.world_mut().spawn(Dial(0));
            app.update();
            app.update();
            assert_eq!(dial(&mut app), 2 * teeth, "gear({teeth}) should add {teeth} per frame");
        }
    }

    #[test]
    fn tock_has_a_small_and_a_big_gear() {
        let mut app = App::new();
        assemble(&mut app);
        let gears = app.get_schedule(Update).map_or(0, |s| s.systems_len());
        assert!(gears >= 2, "fit both gears: two systems in `Update`, not one combined gear");
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(dial(&mut app), 33, "gears of 1 and 10 teeth should add 11 per frame");
    }
}
