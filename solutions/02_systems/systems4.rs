//! systems4 -- "Springs and Arms"
//!
//! Tock waves, but always at the same lazy speed, even when the springs are
//! wound tight (or not there at all!). The arm system never looks at them.
//!
//! A system can ask for as many things as it likes: just add parameters. Bevy
//! reads the parameter list and hands each one over when it runs the system.
//!
//! ```ignore
//! fn paint(brushes: Query<&Brush>, mut walls: Query<&mut Wall>) {
//!     //   read the brushes          change the walls
//! }
//! ```
//!
//! `&T` borrows a component to read it, `&mut T` to change it. The order of the
//! parameters does not matter, and nothing needs changing in `add_systems`.
//!
//! Your mission: every frame, each arm must rise by the total tension of all
//! the springs. No springs, no movement.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

/// A wound spring. The number is how hard it pushes.
#[derive(Component)]
struct Spring(u32);

/// How high an arm has been raised.
#[derive(Component)]
struct Arm(u32);

fn build_tock(mut commands: Commands) {
    commands.spawn(Arm(0)); // left arm
    commands.spawn(Arm(0)); // right arm
    commands.spawn(Spring(2));
    commands.spawn(Spring(3));
}

fn drive_arms(springs: Query<&Spring>, mut arms: Query<&mut Arm>) {
    for mut arm in &mut arms {
        for spring in &springs {
            arm.0 += spring.0;
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Startup, build_tock)
        .add_systems(Update, drive_arms);
    app.update();

    let world = app.world_mut();
    for arm in world.query::<&Arm>().iter(world) {
        println!("An arm is raised to {}", arm.0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn arm_heights(springs: &[u32], frames: u32) -> Vec<u32> {
        let mut app = App::new();
        app.add_systems(Update, drive_arms);
        app.world_mut().spawn(Arm(0));
        app.world_mut().spawn(Arm(100));
        for &tension in springs {
            app.world_mut().spawn(Spring(tension));
        }
        for _ in 0..frames {
            app.update();
        }

        let world = app.world_mut();
        let mut heights: Vec<u32> = world.query::<&Arm>().iter(world).map(|a| a.0).collect();
        heights.sort();
        heights
    }

    #[test]
    fn the_springs_drive_both_arms() {
        assert_eq!(arm_heights(&[2, 3], 1), [5, 105], "each arm should rise by 2 + 3");
        assert_eq!(arm_heights(&[4, 1, 6], 3), [33, 133], "each arm should rise by 11 per frame");
    }

    #[test]
    fn no_springs_no_movement() {
        assert_eq!(arm_heights(&[], 3), [0, 100], "without springs the arms must stay put");
    }
}
