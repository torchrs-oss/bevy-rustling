//! animation1 -- "Up on a String"
//!
//! Welcome to the puppet theatre! The first number is simple: Pierrot rises from
//! the floor, hangs in the air, and sinks back down. The strings are tied and the
//! puppeteer is ready, but the script she was handed is a blank page.
//!
//! That script is an `AnimationClip`: an asset that says how properties change
//! over time. A clip is a collection of curves, and each curve needs three things:
//!
//!   1. a *target*: an `AnimationTargetId`, saying which puppet (or part) moves;
//!   2. a *property*: `animated_field!(Component::field)`, saying what changes;
//!   3. a *curve*: the value at every moment, in seconds.
//!
//! Animators think in keyframes: "be here at this time". An
//! `AnimatableKeyframeCurve` takes `(time, value)` pairs and fills in the rest:
//!
//! ```ignore
//! let grow = AnimatableKeyframeCurve::new([
//!     (0.0, Vec3::ONE),
//!     (0.5, Vec3::splat(3.0)),
//! ])
//! .unwrap(); // an Err if there are fewer than two keyframes
//! clip.add_curve_to_target(
//!     target,
//!     AnimatableCurve::new(animated_field!(Transform::scale), grow),
//! );
//! ```
//!
//! The clip grows as long as its longest curve. No system of yours has to touch
//! the `Transform`: Bevy samples the clip and writes the pose in `PostUpdate`.
//!
//! Your mission: write Pierrot's clip.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/animated_transform.rs

use bevy::animation::{animated_field, AnimatedBy, AnimationPlugin, AnimationTargetId};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// The script for Pierrot's flight.
fn flight_clip(pierrot: AnimationTargetId) -> AnimationClip {
    let mut clip = AnimationClip::default();
    let flight = AnimatableKeyframeCurve::new([
        (0.0, Vec3::ZERO),
        (1.0, Vec3::new(0.0, 2.0, 0.0)),
        (3.0, Vec3::ZERO),
    ])
    .unwrap();
    clip.add_curve_to_target(
        pierrot,
        AnimatableCurve::new(animated_field!(Transform::translation), flight),
    );
    clip
}

fn main() {
    let mut app = theatre();
    let pierrot = hang_up_pierrot(&mut app);
    app.update();
    for half_seconds in 0..=6 {
        let height = app.world().get::<Transform>(pierrot).unwrap().translation.y;
        println!("{:.1} s: {}o", half_seconds as f32 / 2.0, " ".repeat((height * 10.0) as usize));
        run_for(&mut app, 0.5);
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

/// Spawns Pierrot and starts his clip. The next puzzle is about how this works.
fn hang_up_pierrot(app: &mut App) -> Entity {
    let name = Name::new("Pierrot");
    let target = AnimationTargetId::from_name(&name);
    let clip = app.world_mut().resource_mut::<Assets<AnimationClip>>().add(flight_clip(target));
    let (graph, node) = AnimationGraph::from_clip(clip);
    let graph = app.world_mut().resource_mut::<Assets<AnimationGraph>>().add(graph);
    let mut player = AnimationPlayer::default();
    player.play(node);
    let mut pierrot = app.world_mut().spawn((name, target, Transform::default()));
    let id = pierrot.id();
    pierrot.insert((player, AnimationGraphHandle(graph), AnimatedBy(id)));
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pierrot_rises_and_sinks() {
        let mut app = theatre();
        let pierrot = hang_up_pierrot(&mut app);
        app.update(); // the first update takes no time

        let script = [(0.0, 0.0), (0.5, 1.0), (1.0, 2.0), (2.0, 1.0), (3.0, 0.0)];
        let mut now = 0.0;
        for (time, height) in script {
            run_for(&mut app, time - now);
            now = time;
            let place = app.world().get::<Transform>(pierrot).unwrap().translation;
            assert!(
                place.distance(Vec3::new(0.0, height, 0.0)) < 0.01,
                "at {time} s Pierrot should be at height {height}, but he is at {place}"
            );
        }
    }

    #[test]
    fn the_flight_takes_three_seconds() {
        let clip = flight_clip(AnimationTargetId::from_name(&Name::new("Pierrot")));
        assert_eq!(clip.duration(), 3.0, "the last keyframe decides how long the clip is");
    }

    #[test]
    fn the_script_is_only_for_the_given_puppet() {
        let columbine = AnimationTargetId::from_name(&Name::new("Columbine"));
        let clip = flight_clip(columbine);
        assert!(
            clip.curves_for_target(columbine).is_some() && clip.curves().len() == 1,
            "the curve should be added for the target that `flight_clip` was given"
        );
    }
}
