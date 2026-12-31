//! states2 -- "The Laggy Start Button"
//!
//! Players complain that the START button feels sluggish: the game begins one
//! frame after they press it. Frame-perfect speedrunners are furious.
//!
//! `next.set(..)` does **not** change the state right away. It only files a
//! request. The switch happens when the `StateTransition` schedule runs, which
//! is once per frame, at this point in the frame:
//!
//! ```text
//! First -> PreUpdate -> StateTransition -> (fixed loop) -> Update -> PostUpdate -> Last
//! ```
//!
//! So a request filed *before* `StateTransition` takes effect in the same
//! frame, while a request filed *after* it must wait for the next frame. Until
//! then, every system still sees the old `State<S>`.
//!
//! Your mission: make a press of START count in the very same frame, so that
//! the gameplay system in `Update` already sees `Screen::Playing`.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/state/state/struct.StateTransition.html

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
enum Screen {
    #[default]
    Title,
    Playing,
}

#[derive(Resource, Default)]
struct StartButton {
    pressed: bool,
}

/// Frames of actual gameplay so far.
#[derive(Resource, Default)]
struct FramesPlayed(u32);

fn read_start_button(button: Res<StartButton>, mut next: ResMut<NextState<Screen>>) {
    if button.pressed {
        next.set(Screen::Playing);
    }
}

fn play(mut frames: ResMut<FramesPlayed>) {
    frames.0 += 1;
}

fn arcade(app: &mut App) {
    app.init_state::<Screen>()
        .init_resource::<StartButton>()
        .init_resource::<FramesPlayed>()
        // Input is read before the state machine takes its turn.
        .add_systems(PreUpdate, read_start_button)
        .add_systems(Update, play.run_if(in_state(Screen::Playing)));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((StatesPlugin, arcade));
    app.update();
    app.world_mut().resource_mut::<StartButton>().pressed = true;
    app.update();
    println!("Frames played: {}", app.world().resource::<FramesPlayed>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::state::PreviousState;

    fn cabinet() -> App {
        let mut app = App::new();
        app.add_plugins((StatesPlugin, arcade));
        app.update();
        app
    }

    #[test]
    fn the_title_screen_waits_for_the_button() {
        let mut app = cabinet();
        app.update();
        assert_eq!(*app.world().resource::<State<Screen>>().get(), Screen::Title);
        assert_eq!(app.world().resource::<FramesPlayed>().0, 0);
    }

    #[test]
    fn start_takes_effect_in_the_same_frame() {
        let mut app = cabinet();
        app.world_mut().resource_mut::<StartButton>().pressed = true;
        app.update(); // exactly one frame

        assert_eq!(
            *app.world().resource::<State<Screen>>().get(),
            Screen::Playing,
            "one frame after pressing START we should already be playing"
        );
        assert_eq!(
            app.world().resource::<FramesPlayed>().0,
            1,
            "gameplay in `Update` should run in the same frame as the button press"
        );
        assert!(
            app.world().contains_resource::<PreviousState<Screen>>(),
            "switch screens with `NextState`, so Bevy performs a real transition"
        );
    }
}
