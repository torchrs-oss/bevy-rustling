//! animation4 -- "The Moth Must Not Teleport"
//!
//! The paper moth has two acts: resting on the floor (height 0) and soaring under
//! the roof (height 4). On cue it should glide from one to the other. Instead it
//! vanishes from the floor and pops up at the ceiling. A child starts to cry.
//!
//! An `AnimationPlayer` can play several nodes of its graph at once. When they
//! animate the same property, the results are *blended* by their weights: with
//! weights 0.75 and 0.25 the pose is three quarters the first animation. So a
//! smooth change is a crossfade: the old weight sinks to 0 as the new one rises.
//!
//! Bevy does this bookkeeping for you with the `AnimationTransitions` component,
//! which sits next to the `AnimationPlayer`:
//!
//! ```ignore
//! transitions.play(&mut player, run_node, Duration::from_millis(200)).repeat();
//! ```
//!
//! It fades out whatever *it* played last, and stops it when the fade is over.
//! Two consequences: play everything through it, including the first animation,
//! and do not stop the old animation yourself, or there is nothing left to fade.
//!
//! Your mission: let the moth glide between its acts in one second.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/animation/transition/struct.AnimationTransitions.html

use bevy::animation::{animated_field, AnimatedBy, AnimationPlugin, AnimationTargetId};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Mood {
    Resting,
    Soaring,
}

/// The graph nodes of the two acts.
#[derive(Component)]
struct Acts {
    rest: AnimationNodeIndex,
    soar: AnimationNodeIndex,
}

/// Everything the moth needs for its animation, apart from the clips.
fn moth_controls() -> impl Bundle {
    // TODO: add the component that manages crossfades.
    AnimationPlayer::default()
}

/// Runs for a new moth, and whenever its mood changes.
// TODO: crossfade to the new act in one second. It should still repeat.
fn follow_mood(mut moths: Query<(&Mood, &Acts, &mut AnimationPlayer), Changed<Mood>>) {
    for (mood, acts, mut player) in &mut moths {
        let act = match mood {
            Mood::Resting => acts.rest,
            Mood::Soaring => acts.soar,
        };
        player.stop_all();
        player.play(act).repeat();
    }
}

fn main() {
    let mut app = theatre();
    app.add_systems(Update, follow_mood);
    let moth = fold_moth(&mut app);
    app.update();
    app.world_mut().entity_mut(moth).insert(Mood::Soaring);
    for _ in 0..6 {
        run_for(&mut app, 0.25);
        println!("{}}}{{", " ".repeat((height(&app, moth) * 10.0) as usize));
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

/// Spawns a resting moth. Each of its clips simply holds one pose.
fn fold_moth(app: &mut App) -> Entity {
    let target = AnimationTargetId::from_name(&Name::new("Moth"));
    let clips = [0.0, 4.0].map(|height| {
        let place = Vec3::Y * height;
        let hold = AnimatableKeyframeCurve::new([(0.0, place), (1.0, place)]).unwrap();
        let mut clip = AnimationClip::default();
        clip.add_curve_to_target(
            target,
            AnimatableCurve::new(animated_field!(Transform::translation), hold),
        );
        app.world_mut().resource_mut::<Assets<AnimationClip>>().add(clip)
    });
    let (graph, nodes) = AnimationGraph::from_clips(clips);
    let graph = app.world_mut().resource_mut::<Assets<AnimationGraph>>().add(graph);
    let acts = Acts { rest: nodes[0], soar: nodes[1] };
    let mut moth = app.world_mut().spawn((Mood::Resting, acts, target, Transform::default()));
    let id = moth.id();
    moth.insert((moth_controls(), AnimationGraphHandle(graph), AnimatedBy(id)));
    id
}

fn height(app: &App, moth: Entity) -> f32 {
    app.world().get::<Transform>(moth).unwrap().translation.y
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::animation::RepeatAnimation;

    fn show() -> (App, Entity) {
        let mut app = theatre();
        app.add_systems(Update, follow_mood);
        let moth = fold_moth(&mut app);
        app.update();
        run_for(&mut app, 1.5);
        assert_eq!(height(&app, moth), 0.0, "the moth should rest until its cue");
        (app, moth)
    }

    /// Checks the height after every quarter of a second.
    fn watch(app: &mut App, moth: Entity, heights: [f32; 5]) {
        for (i, expected) in heights.into_iter().enumerate() {
            run_for(app, 0.25);
            let (time, height) = ((i + 1) as f32 * 0.25, height(app, moth));
            assert!(
                (height - expected).abs() < 0.01,
                "{time} s after the cue the moth should be at height {expected}, \
                but it is at {height}"
            );
        }
    }

    #[test]
    fn the_moth_glides_up_and_down_again() {
        let (mut app, moth) = show();
        app.world_mut().entity_mut(moth).insert(Mood::Soaring);
        watch(&mut app, moth, [1.0, 2.0, 3.0, 4.0, 4.0]);
        app.world_mut().entity_mut(moth).insert(Mood::Resting);
        watch(&mut app, moth, [3.0, 2.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn after_the_fade_only_the_new_act_is_playing() {
        let (mut app, moth) = show();
        app.world_mut().entity_mut(moth).insert(Mood::Soaring);
        run_for(&mut app, 2.0);
        let soar = app.world().get::<Acts>(moth).unwrap().soar;
        let fades = app.world().get::<AnimationTransitions>(moth);
        assert_eq!(
            fades.and_then(|fades| fades.get_main_animation()),
            Some(soar),
            "the moth should have `AnimationTransitions`, and `soar` should be played through it"
        );
        let player = app.world().get::<AnimationPlayer>(moth).unwrap();
        assert_eq!(player.playing_animations().count(), 1, "the old act should have stopped");
        let soaring = player.animation(soar).expect("the moth should be playing `soar`");
        assert_eq!(soaring.repeat_mode(), RepeatAnimation::Forever, "the act should repeat");
    }
}
