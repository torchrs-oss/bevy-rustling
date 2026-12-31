//! states4 -- "Ghosts of Games Past"
//!
//! When a game ends, its ghosts stay on the glass. The next player starts with
//! last round's ghosts *plus* a fresh set, and soon the maze is solid ghost.
//!
//! You could write an `OnExit` system that queries and despawns them, but Bevy
//! has a component that does it for you. Put it on an entity when you spawn it:
//!
//! ```ignore
//! commands.spawn((Popup, DespawnOnExit(Screen::GameOver)));
//! ```
//!
//! When the app leaves that state, the entity is despawned (children too).
//! Entities without the component are left alone.
//!
//! Your mission: use `DespawnOnExit` so ghosts vanish when their game ends. The
//! cabinet's lamp is part of the machine itself and must stay lit.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/state_scoped.rs

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Attract,
    Playing,
}

#[derive(Component)]
struct Ghost;

#[derive(Component)]
struct CabinetLamp;

fn plug_in(mut commands: Commands) {
    commands.spawn(CabinetLamp);
}

fn spawn_ghosts(mut commands: Commands) {
    for _ in 0..4 {
        // TODO: a ghost should not outlive the game it was spawned for.
        commands.spawn(Ghost);
    }
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        .add_systems(Startup, plug_in)
        .add_systems(OnEnter(Screen::Playing), spawn_ghosts);
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Playing);
    app.update();
    let ghosts = app.world_mut().query::<&Ghost>().iter(app.world()).count();
    println!("{ghosts} ghosts are loose in the maze!");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn cabinet() -> App {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, arcade));
        app.update();
        app
    }

    fn go(app: &mut App, screen: Screen) {
        app.world_mut().resource_mut::<NextState<Screen>>().set(screen);
        app.update();
    }

    fn count<C: Component>(app: &mut App) -> usize {
        app.world_mut().query::<&C>().iter(app.world()).count()
    }

    #[test]
    fn ghosts_vanish_when_the_game_ends() {
        let mut app = cabinet();
        go(&mut app, Screen::Playing);
        assert_eq!(count::<Ghost>(&mut app), 4, "a game has four ghosts");
        let mut scoped = app.world_mut().query_filtered::<&DespawnOnExit<Screen>, With<Ghost>>();
        let scoped = scoped.iter(app.world()).filter(|s| s.0 == Screen::Playing);
        assert_eq!(
            scoped.count(),
            4,
            "each ghost should carry `DespawnOnExit(Screen::Playing)`, no clean-up system needed"
        );
        go(&mut app, Screen::Attract);
        assert_eq!(count::<Ghost>(&mut app), 0, "no ghosts may outlive their game");
    }

    #[test]
    fn a_second_game_has_four_ghosts_and_the_lamp_stays_lit() {
        let mut app = cabinet();
        for _ in 0..3 {
            go(&mut app, Screen::Playing);
            assert_eq!(count::<Ghost>(&mut app), 4, "every game has exactly four ghosts");
            go(&mut app, Screen::Attract);
        }
        assert_eq!(count::<CabinetLamp>(&mut app), 1, "the lamp belongs to the cabinet");
    }
}
