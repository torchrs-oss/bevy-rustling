//! states7 -- "The Bonus Stage"
//!
//! The cabinet's grand finale: levels, a bonus stage, and a HUD (score panel)
//! that must stay on the glass for the *whole* game. Right now it is tied to
//! level 1, so it vanishes on level 2.
//!
//! "Is a game in progress?" is not a screen of its own. It can be worked out
//! from `Screen`, and Bevy calls that a **computed state**:
//!
//! ```ignore
//! #[derive(Debug, Clone, PartialEq, Eq, Hash)]
//! struct MenuOpen;                       // no `derive(States)` needed
//!
//! impl ComputedStates for MenuOpen {
//!     type SourceStates = Screen;
//!     fn compute(screen: Screen) -> Option<Self> {
//!         matches!(screen, Screen::Menu | Screen::Options).then_some(MenuOpen)
//!     }
//! }
//! app.add_computed_state::<MenuOpen>();  // after the source state
//! ```
//!
//! `Some` means the state exists, `None` means it does not. You cannot set it
//! yourself, but `OnEnter`, `OnExit`, `in_state` and `DespawnOnExit` all work.
//!
//! One catch: by default, every change of `Screen` re-enters a computed state
//! (like `set`), even if the result is the same as before. To stay put instead,
//! add this to the `impl` block:
//! `const ALLOW_SAME_STATE_TRANSITIONS: bool = false;`
//!
//! Your mission: make `InGame` exist during every level *and* the bonus stage.
//! Then use it so that each game gets exactly one `Hud`, which lasts until the
//! game is over, and so that the game clock ticks only during a game.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/state/computed_states.rs

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Attract,
    Playing {
        level: u8,
    },
    BonusStage,
    GameOver,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct InGame;

impl ComputedStates for InGame {
    type SourceStates = Screen;
    // TODO: changing level must not count as leaving and re-entering the game.

    fn compute(screen: Screen) -> Option<Self> {
        // TODO: for which screens is a game in progress?
        None
    }
}

#[derive(Component)]
struct Hud;

#[derive(Resource, Default)]
struct GameClock(u32);

fn spawn_hud(mut commands: Commands) {
    // TODO: the HUD should last as long as the game, not just level 1.
    commands.spawn((Hud, DespawnOnExit(Screen::Playing { level: 1 })));
}

fn tick_clock(mut clock: ResMut<GameClock>) {
    clock.0 += 1;
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        // TODO: the app does not know about `InGame` yet.
        .init_resource::<GameClock>()
        // TODO: when should the HUD appear, and when should the clock tick?
        .add_systems(OnEnter(Screen::Playing { level: 1 }), spawn_hud)
        .add_systems(Update, tick_clock);
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    let screen = Screen::Playing { level: 1 };
    app.world_mut().resource_mut::<NextState<Screen>>().set(screen);
    app.update();
    println!("Game clock: {}", app.world().resource::<GameClock>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    const GAME: [Screen; 4] = [
        Screen::Playing { level: 1 },
        Screen::Playing { level: 2 },
        Screen::BonusStage,
        Screen::Playing { level: 3 },
    ];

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

    fn huds(app: &mut App) -> Vec<Entity> {
        let mut query = app.world_mut().query_filtered::<Entity, With<Hud>>();
        query.iter(app.world()).collect()
    }

    fn clock(app: &App) -> u32 {
        app.world().resource::<GameClock>().0
    }

    #[test]
    fn in_game_covers_every_level_and_the_bonus_stage() {
        let mut app = cabinet();
        assert!(!app.world().contains_resource::<State<InGame>>());
        for screen in GAME {
            go(&mut app, screen);
            assert!(
                app.world().contains_resource::<State<InGame>>(),
                "`InGame` should exist on {screen:?}"
            );
        }
        go(&mut app, Screen::GameOver);
        assert!(!app.world().contains_resource::<State<InGame>>());
    }

    #[derive(Resource, Default)]
    struct GameStarts(u32);

    #[test]
    fn one_hud_lasts_the_whole_game() {
        let mut app = cabinet();
        app.init_resource::<GameStarts>()
            .add_systems(OnEnter(InGame), |mut starts: ResMut<GameStarts>| starts.0 += 1);
        assert!(huds(&mut app).is_empty(), "no HUD on the attract screen");

        go(&mut app, GAME[0]);
        let first = huds(&mut app);
        assert_eq!(first.len(), 1, "a game needs exactly one HUD");
        for screen in GAME {
            go(&mut app, screen);
            assert_eq!(huds(&mut app), first, "the same HUD should still be there on {screen:?}");
        }
        assert_eq!(
            app.world().resource::<GameStarts>().0,
            1,
            "changing level must not leave and re-enter `InGame`"
        );
        go(&mut app, Screen::GameOver);
        assert!(huds(&mut app).is_empty(), "the HUD must go when the game is over");

        go(&mut app, GAME[0]);
        assert_eq!(huds(&mut app).len(), 1, "the next game gets a HUD too");
    }

    #[test]
    fn the_clock_only_runs_during_a_game() {
        let mut app = cabinet();
        app.update();
        assert_eq!(clock(&app), 0, "the clock must not run on the attract screen");
        for screen in GAME {
            go(&mut app, screen);
        }
        assert_eq!(clock(&app), 4, "the clock should tick on every level and the bonus stage");
        go(&mut app, Screen::GameOver);
        app.update();
        assert_eq!(clock(&app), 4, "the clock must stop at game over");
    }
}
