//! animation2 -- "Who Pulls the Strings?"
//!
//! Columbine is made of two parts: a body, and a hand that is a child of the
//! body. Her clip is written: the body sways while the hand waves. Yet the curtain
//! is up and she hangs there like laundry. Somebody forgot to tie the strings.
//!
//! Four pieces connect a clip to an entity. Two belong to the *puppeteer*:
//!
//!   - `AnimationGraphHandle`: points at an `AnimationGraph` asset, which holds
//!     the available clips. Each clip in it is a node with an index.
//!   - `AnimationPlayer`: which of those nodes are playing, and how far along they
//!     are. A new player plays nothing until you call `player.play(node)`.
//!
//! And two belong to *every part that moves*:
//!
//!   - `AnimationTargetId`: which curves of the clip are meant for me?
//!   - `AnimatedBy(entity)`: which entity has the player that moves me?
//!
//! A target id is a hash of names. By convention it is the whole path of names
//! from the top of the puppet to the part, so that a left and a right "finger"
//! differ: `AnimationTargetId::from_names([&arm, &finger].into_iter())`.
//!
//! If a piece is missing or an id does not match, there is no error: the part
//! just hangs still. Remember that when your own animation does nothing!
//!
//! Your mission: tie the missing strings. The clip itself is fine. Here the body
//! is also the puppeteer, which is common but not required.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimatedBy.html

use bevy::animation::{animated_field, AnimatedBy, AnimationPlugin, AnimationTargetId};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// In one second, the body sways to x = 1 and the hand rises to y = 3.
fn greeting_clip() -> AnimationClip {
    let (body, hand) = (Name::new("Columbine"), Name::new("Hand"));
    let mut clip = AnimationClip::default();
    for (path, goal) in [(vec![&body], Vec3::X), (vec![&body, &hand], Vec3::Y * 3.0)] {
        let curve = AnimatableKeyframeCurve::new([(0.0, Vec3::ZERO), (1.0, goal)]).unwrap();
        clip.add_curve_to_target(
            AnimationTargetId::from_names(path.into_iter()),
            AnimatableCurve::new(animated_field!(Transform::translation), curve),
        );
    }
    clip
}

fn hang_up_columbine(
    mut commands: Commands,
    mut clips: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let (graph, greeting) = AnimationGraph::from_clip(clips.add(greeting_clip()));
    let body_name = Name::new("Columbine");
    let hand_name = Name::new("Hand");
    let body_target = AnimationTargetId::from_name(&body_name);
    // TODO: this is not the id that the clip uses for the hand.
    let hand_target = AnimationTargetId::from_name(&hand_name);

    // TODO: the player should be playing `greeting`.
    let player = AnimationPlayer::default();

    let body = commands
        .spawn((
            body_name,
            Transform::default(),
            player,
            AnimationGraphHandle(graphs.add(graph)),
            body_target,
        ))
        .id();
    // TODO: tie both parts to the entity that has the player.
    commands.spawn((hand_name, Transform::default(), hand_target, ChildOf(body)));
}

fn main() {
    let mut app = theatre();
    app.add_systems(Startup, hang_up_columbine);
    app.update();
    run_for(&mut app, 1.0);
    let mut parts = app.world_mut().query::<(&Name, &Transform)>();
    for (name, transform) in parts.iter(app.world()) {
        println!("{name} is at {}", transform.translation);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The show after `seconds`, with the body and the hand.
    fn show(seconds: f32) -> (App, Entity, Entity) {
        let mut app = theatre();
        app.add_systems(Startup, hang_up_columbine);
        app.update();
        run_for(&mut app, seconds);
        let mut names = app.world_mut().query::<(Entity, &Name)>();
        let mut find = |wanted: &str| {
            let found = names.iter(app.world()).find(|(_, name)| name.as_str() == wanted);
            found.unwrap_or_else(|| panic!("there should be a part named {wanted}")).0
        };
        let (body, hand) = (find("Columbine"), find("Hand"));
        (app, body, hand)
    }

    #[test]
    fn step_1_the_puppeteer_is_playing() {
        let (app, body, _) = show(0.0);
        let player = app.world().get::<AnimationPlayer>(body).unwrap();
        assert_eq!(
            player.playing_animations().count(),
            1,
            "the player has a graph full of clips, but was not told to play one"
        );
    }

    #[test]
    fn step_2_the_body_sways() {
        for x in [0.5, 1.0] {
            let (app, body, _) = show(x);
            let place = app.world().get::<Transform>(body).unwrap().translation;
            assert!(
                place.distance(Vec3::X * x) < 0.01,
                "after {x} s the body should be at x = {x}, but it is at {place}. \
                Does it know which entity it is animated by?"
            );
        }
    }

    #[test]
    fn step_3_the_hand_waves() {
        for (seconds, y) in [(0.5, 1.5), (1.0, 3.0)] {
            let (app, _, hand) = show(seconds);
            let place = app.world().get::<Transform>(hand).unwrap().translation;
            assert!(
                place.distance(Vec3::Y * y) < 0.01,
                "after {seconds} s the hand should be at y = {y}, but it is at {place}. \
                Is it tied to the player, and does its id match the clip's?"
            );
        }
    }

    #[test]
    fn the_hand_is_still_part_of_columbine() {
        let (app, body, hand) = show(0.0);
        let parent = app.world().get::<ChildOf>(hand).map(ChildOf::parent);
        assert_eq!(parent, Some(body), "the hand should stay a child of the body");
        let path = [Name::new("Columbine"), Name::new("Hand")];
        assert_eq!(
            app.world().get::<AnimationTargetId>(hand),
            Some(&AnimationTargetId::from_names(path.iter())),
            "the hand's id should be made of the whole path of names, as in the (correct) clip"
        );
    }
}
