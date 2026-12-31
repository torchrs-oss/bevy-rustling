//! animation3 -- "Three Bows, No More"
//!
//! Three performers share one script, a rise from height 0 to 1 that takes one
//! second. But each has to perform it in their own way:
//!
//!   - the drumstick goes up again and again, for as long as the show lasts;
//!   - Harlequin does it exactly three times, then stays up;
//!   - the curtain rises only once and stays up, but at half the speed.
//!
//! `AnimationPlayer::play(node)` returns `&mut ActiveAnimation`, the settings of
//! that one playback, made for chaining:
//!
//! ```ignore
//! player.play(node).set_speed(3.0).set_repeat(RepeatAnimation::Count(10));
//! ```
//!
//! `RepeatAnimation` (from `bevy::animation`) is `Never` (the default), `Count(n)`
//! for n runs in total, or `Forever`, for which `.repeat()` is a shortcut. A
//! finished animation holds its last pose.
//!
//! There is a second problem. The stage manager calls out the acts on *every*
//! frame, and everybody twitches at the first beat and gets no further. Two
//! methods look alike here:
//!
//!   - `start(node)` plays from the beginning, even if the node is playing already;
//!   - `play(node)` starts the node only if it is not active, and otherwise leaves
//!     its progress alone.
//!
//! Your mission: stop the twitching and give each role its own playback settings.
//! An act that was stopped by somebody else should begin again at the next call.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/animation/struct.ActiveAnimation.html

use bevy::animation::{
    animated_field, AnimatedBy, AnimationPlugin, AnimationTargetId, RepeatAnimation,
};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Component, Clone, Copy, Debug)]
enum Role {
    Drumstick,
    Harlequin,
    Curtain,
}

/// The node of the performer's clip in the animation graph.
#[derive(Component)]
struct Act(AnimationNodeIndex);

/// Runs every frame, and should keep doing so.
fn call_the_acts(mut performers: Query<(&Role, &Act, &mut AnimationPlayer)>) {
    for (role, act, mut player) in &mut performers {
        // TODO: do not begin from the beginning on every frame.
        let playback = player.start(act.0);
        match role {
            // TODO: again and again, without end.
            Role::Drumstick => {}
            // TODO: three times in total.
            Role::Harlequin => {}
            // TODO: once, at half the normal speed.
            Role::Curtain => {}
        }
    }
}

fn main() {
    let mut app = theatre();
    app.add_systems(Update, call_the_acts);
    let cast = [Role::Drumstick, Role::Harlequin, Role::Curtain];
    let performers = cast.map(|role| hire(&mut app, role));
    app.update();
    for half_seconds in 1..=8 {
        run_for(&mut app, 0.5);
        let heights = performers.map(|p| height(&app, p));
        println!("{:.1} s: {heights:?}", half_seconds as f32 / 2.0);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----

/// An empty theatre: no window, and a clock that moves 0.25 s per update.
fn theatre() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), AnimationPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app
}

/// Lets the show run for some (theatre) seconds, a multiple of 0.25.
fn run_for(app: &mut App, seconds: f32) {
    for _ in 0..(seconds / 0.25).round() as u32 {
        app.update();
    }
}

/// Spawns a performer with the shared script, but does not play it.
fn hire(app: &mut App, role: Role) -> Entity {
    let target = AnimationTargetId::from_name(&Name::new("performer"));
    let rise = AnimatableKeyframeCurve::new([(0.0, Vec3::ZERO), (1.0, Vec3::Y)]).unwrap();
    let mut clip = AnimationClip::default();
    clip.add_curve_to_target(
        target,
        AnimatableCurve::new(animated_field!(Transform::translation), rise),
    );
    let clip = app.world_mut().resource_mut::<Assets<AnimationClip>>().add(clip);
    let (graph, node) = AnimationGraph::from_clip(clip);
    let graph = app.world_mut().resource_mut::<Assets<AnimationGraph>>().add(graph);
    let mut performer = app.world_mut().spawn((role, Act(node), target, Transform::default()));
    let id = performer.id();
    performer.insert((AnimationPlayer::default(), AnimationGraphHandle(graph), AnimatedBy(id)));
    id
}

fn height(app: &App, performer: Entity) -> f32 {
    app.world().get::<Transform>(performer).unwrap().translation.y
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks the height of one performer at several moments of the show.
    fn watch(role: Role, script: &[(f32, f32)]) {
        let mut app = theatre();
        app.add_systems(Update, call_the_acts);
        let performer = hire(&mut app, role);
        app.update();
        let mut now = 0.0;
        for &(time, expected) in script {
            run_for(&mut app, time - now);
            now = time;
            let height = height(&app, performer);
            assert!(
                (height - expected).abs() < 0.01,
                "{role:?}: at {time} s the height should be {expected}, but it is {height}"
            );
        }
    }

    #[test]
    fn the_drumstick_never_stops() {
        watch(Role::Drumstick, &[(0.5, 0.5), (0.75, 0.75), (1.5, 0.5), (3.75, 0.75), (60.5, 0.5)]);
    }

    #[test]
    fn the_calls_go_on() {
        let mut app = theatre();
        app.add_systems(Update, call_the_acts);
        let drumstick = hire(&mut app, Role::Drumstick);
        run_for(&mut app, 0.75);
        let mut player = app.world_mut().get_mut::<AnimationPlayer>(drumstick).unwrap();
        let (_, playback) = player.playing_animations().next().expect("nobody was called");
        assert_eq!(playback.repeat_mode(), RepeatAnimation::Forever, "no fixed number of times");
        player.stop_all();
        run_for(&mut app, 0.5);
        let playing = app.world().get::<AnimationPlayer>(drumstick).unwrap().playing_animations().count();
        assert_eq!(playing, 1, "an act that was stopped should begin again at the next call");
    }

    #[test]
    fn harlequin_bows_three_times() {
        watch(Role::Harlequin, &[(0.5, 0.5), (1.5, 0.5), (2.5, 0.5), (3.0, 1.0), (9.25, 1.0)]);
    }

    #[test]
    fn the_curtain_rises_once_and_slowly() {
        watch(Role::Curtain, &[(0.5, 0.25), (1.0, 0.5), (2.0, 1.0), (2.5, 1.0), (9.25, 1.0)]);
    }
}
