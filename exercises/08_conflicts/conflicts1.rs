//! conflicts1 -- "En Garde!"
//!
//! The duel begins: Red and Blue should each take one step towards the other.
//! Instead the game panics with `error[B0001]` before anyone moves.
//!
//! Rust forbids two live `&mut` to the same value, and Bevy applies the same rule
//! to the parameters of one system. It only looks at the *types*: both queries
//! below write `Position`, and nothing says an entity can't be both `Red` and
//! `Blue`. The compiler can't see this, so Bevy checks when the system is first
//! set up, and panics. Query filters can prove that two queries never overlap:
//!
//! ```ignore
//! Query<&mut Mana, (With<Wizard>, Without<Goblin>)>  // no goblins in here...
//! Query<&mut Mana, With<Goblin>>                     // ...so no overlap with this
//! ```
//!
//! Your mission: run the tests, read the panic, and let both fencers advance.
//!
//! Further reading: https://bevy.org/learn/errors/b0001

use bevy::prelude::*;

#[derive(Component)]
struct Red;

#[derive(Component)]
struct Blue;

/// Metres along the fencing strip.
#[derive(Component)]
struct Position(i32);

// TODO: Bevy must be able to tell that these two queries never share an entity.
fn advance(
    mut red: Query<&mut Position, With<Red>>,
    mut blue: Query<&mut Position, With<Blue>>,
) {
    for mut position in &mut red {
        position.0 += 1;
    }
    for mut position in &mut blue {
        position.0 -= 1;
    }
}

fn take_the_strip(mut commands: Commands) {
    commands.spawn((Red, Position(-2)));
    commands.spawn((Blue, Position(2)));
}

fn main() {
    App::new()
        .add_systems(Startup, take_the_strip)
        .add_systems(Update, advance)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_fencers_step_towards_each_other() {
        let mut app = App::new();
        app.add_systems(Update, advance);
        let red = app.world_mut().spawn((Red, Position(-2))).id();
        let blue = app.world_mut().spawn((Blue, Position(2))).id();
        app.update();

        let world = app.world();
        assert_eq!(world.get::<Position>(red).unwrap().0, -1, "Red should step forward");
        assert_eq!(world.get::<Position>(blue).unwrap().0, 1, "Blue should step forward");
    }
}
