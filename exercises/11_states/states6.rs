//! states6 -- "Pause, Player One"
//!
//! The cabinet got a PAUSE button, built as a second, independent state. Now a
//! player who walks away while paused leaves the *next* game frozen, and the
//! ghosts march around on the title screen.
//!
//! Pausing only makes sense while playing. A **sub-state** says exactly that:
//!
//! ```ignore
//! #[derive(SubStates, Debug, Clone, PartialEq, Eq, Hash, Default)]
//! #[source(Menu = Menu::Options)]     // exists only while Menu is Options
//! enum Tab { #[default] Video, Sound }
//!
//! app.init_state::<Menu>().add_sub_state::<Tab>();
//! ```
//!
//! When the source state is entered, the sub-state appears with its default.
//! When the source is left, its `State<..>` resource is removed, so
//! `in_state(..)` on it is false. While it exists, `NextState` works as usual.
//!
//! Your mission: turn `Pause` into a sub-state of `Screen::Playing`.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/sub_states.rs

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Title,
    Playing,
}

// TODO: `Pause` should only exist while `Screen` is `Playing`.
#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Pause {
    #[default]
    Running,
    Paused,
}

/// How far the ghosts have marched.
#[derive(Resource, Default)]
struct GhostSteps(u32);

fn march_ghosts(mut steps: ResMut<GhostSteps>) {
    steps.0 += 1;
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        // TODO: a sub-state is added to the app differently.
        .init_state::<Pause>()
        .init_resource::<GhostSteps>()
        .add_systems(Update, march_ghosts.run_if(in_state(Pause::Running)));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.update();
    println!("Ghost steps on the title screen: {}", app.world().resource::<GhostSteps>().0);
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

    fn pause(app: &mut App) {
        app.world_mut().resource_mut::<NextState<Pause>>().set(Pause::Paused);
        app.update();
    }

    fn steps(app: &App) -> u32 {
        app.world().resource::<GhostSteps>().0
    }

    #[test]
    fn there_is_nothing_to_pause_on_the_title_screen() {
        let mut app = cabinet();
        app.update();
        assert!(
            !app.world().contains_resource::<State<Pause>>(),
            "`Pause` should not exist outside a game"
        );
        assert_eq!(steps(&app), 0, "ghosts must not march on the title screen");
    }

    #[test]
    fn pause_freezes_the_ghosts() {
        let mut app = cabinet();
        go(&mut app, Screen::Playing);
        assert_eq!(steps(&app), 1, "a new game should start unpaused");
        pause(&mut app);
        app.update();
        assert_eq!(steps(&app), 1, "ghosts must not move while paused");
    }

    #[test]
    fn a_new_game_never_starts_paused() {
        let mut app = cabinet();
        go(&mut app, Screen::Playing);
        pause(&mut app);
        go(&mut app, Screen::Title); // the player walks away
        go(&mut app, Screen::Playing);
        assert_eq!(
            app.world().get_resource::<State<Pause>>().map(|s| *s.get()),
            Some(Pause::Running),
            "the next player inherited a paused game"
        );
    }
}
