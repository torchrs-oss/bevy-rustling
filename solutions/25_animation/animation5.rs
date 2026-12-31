//! animation5 -- "The Grand Finale"
//!
//! The tumblers! Each one somersaults across the stage, hits the boards twice in
//! a cloud of dust, and then hangs swaying on its strings while the crowd roars.
//! The dust has to fly at the exact moment of the landing, and the swaying has to
//! begin when the somersault is over. Timers would drift; the script itself knows.
//!
//! A clip can carry events as well as curves. The event is triggered when playback
//! passes its time, and you react with an ordinary observer:
//!
//! ```ignore
//! #[derive(AnimationEvent, Clone)]     // note: `Clone` is needed too
//! struct Meow { volume: u32 }
//!
//! clip.add_event(0.5, Meow { volume: 7 });
//!
//! fn on_meow(meow: On<Meow>, cats: Query<&Name>) {
//!     let cat = meow.trigger().target; // the entity with the AnimationPlayer
//!     println!("{:?}: {}", cats.get(cat), meow.volume);
//! }
//! ```
//!
//! An event at the very end of a clip still fires, which makes it a fine signal
//! that the clip is over.
//!
//! The rules of the finale:
//!   1. The somersault clip triggers `Thud { dust: 3 }` at 1 s, `Thud { dust: 5 }`
//!      at 1.5 s and `ActOver` at 2 s.
//!   2. A new tumbler (think of `Added`) starts its somersault at once, and performs
//!      it once.
//!   3. A `Thud` adds its `dust` to the `Dust` of the tumbler that landed, only.
//!   4. On `ActOver`, that tumbler crossfades to `sway` in half a second, and
//!      sways for ever.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/animation/animation_events.rs

use bevy::animation::{
    animated_field, AnimatedBy, AnimationEvent, AnimationPlugin, AnimationTargetId,
};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// How much dust a tumbler has kicked up so far.
#[derive(Component, Default, Debug, PartialEq)]
struct Dust(u32);

/// The graph nodes of the two acts.
#[derive(Component)]
struct Acts {
    somersault: AnimationNodeIndex,
    sway: AnimationNodeIndex,
}

/// The tumbler hits the boards.
#[derive(AnimationEvent, Clone)]
struct Thud {
    dust: u32,
}

/// The somersault is over.
#[derive(AnimationEvent, Clone)]
struct ActOver;

fn somersault_clip(target: AnimationTargetId) -> AnimationClip {
    // Up, down, a little bounce, and down again.
    let mut clip = move_clip(
        target,
        &[
            (0.0, 0.0, 0.0),
            (0.5, 1.0, 2.0),
            (1.0, 2.0, 0.0),
            (1.25, 2.5, 1.0),
            (1.5, 3.0, 0.0),
            (2.0, 4.0, 0.0),
        ],
    );
    clip.add_event(1.0, Thud { dust: 3 });
    clip.add_event(1.5, Thud { dust: 5 });
    clip.add_event(2.0, ActOver);
    clip
}

fn sway_clip(target: AnimationTargetId) -> AnimationClip {
    move_clip(target, &[(0.0, 4.0, -1.0), (1.0, 5.0, -1.0), (2.0, 4.0, -1.0)])
}

fn begin(
    mut tumblers: Query<
        (&Acts, &mut AnimationPlayer, &mut AnimationTransitions),
        Added<AnimationPlayer>,
    >,
) {
    for (acts, mut player, mut transitions) in &mut tumblers {
        transitions.play(&mut player, acts.somersault, Duration::ZERO);
    }
}

fn kick_up_dust(thud: On<Thud>, mut tumblers: Query<&mut Dust>) {
    if let Ok(mut dust) = tumblers.get_mut(thud.trigger().target) {
        dust.0 += thud.dust;
    }
}

fn hang_and_sway(
    act_over: On<ActOver>,
    mut tumblers: Query<(&Acts, &mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let tumbler = act_over.trigger().target;
    if let Ok((acts, mut player, mut transitions)) = tumblers.get_mut(tumbler) {
        transitions.play(&mut player, acts.sway, Duration::from_millis(500)).repeat();
    }
}

/// The whole finale, as a plugin. The tests use only this and `somersault_clip`.
fn finale(app: &mut App) {
    app.add_systems(Update, begin)
        .add_observer(kick_up_dust)
        .add_observer(hang_and_sway);
}

fn main() {
    let mut app = theatre();
    app.add_plugins(finale);
    let tumbler = enter_tumbler(&mut app);
    app.update();
    for quarter in 1..=16 {
        run_for(&mut app, 0.25);
        let dust = app.world().get::<Dust>(tumbler).unwrap().0;
        println!("{:.2} s: {:.1} dust {dust}", quarter as f32 * 0.25, place(&app, tumbler));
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

/// A clip that moves its target through `(time, x, y)` keyframes.
fn move_clip(target: AnimationTargetId, keys: &[(f32, f32, f32)]) -> AnimationClip {
    let keys = keys.iter().map(|&(time, x, y)| (time, Vec3::new(x, y, 0.0)));
    let mut clip = AnimationClip::default();
    clip.add_curve_to_target(
        target,
        AnimatableCurve::new(
            animated_field!(Transform::translation),
            AnimatableKeyframeCurve::new(keys).unwrap(),
        ),
    );
    clip
}

/// Spawns a tumbler that is ready to go, but not playing anything yet.
fn enter_tumbler(app: &mut App) -> Entity {
    let target = AnimationTargetId::from_name(&Name::new("Tumbler"));
    let clips = [somersault_clip(target), sway_clip(target)]
        .map(|clip| app.world_mut().resource_mut::<Assets<AnimationClip>>().add(clip));
    let (graph, nodes) = AnimationGraph::from_clips(clips);
    let graph = app.world_mut().resource_mut::<Assets<AnimationGraph>>().add(graph);
    let acts = Acts { somersault: nodes[0], sway: nodes[1] };
    let mut tumbler = app.world_mut().spawn((acts, Dust(0), target, Transform::default()));
    let id = tumbler.id();
    tumbler.insert((
        AnimationPlayer::default(),
        AnimationTransitions::new(),
        AnimationGraphHandle(graph),
        AnimatedBy(id),
    ));
    id
}

fn place(app: &App, tumbler: Entity) -> Vec2 {
    app.world().get::<Transform>(tumbler).unwrap().translation.truncate()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::animation::AnimationEventTrigger;

    fn dust(app: &App, tumbler: Entity) -> u32 {
        app.world().get::<Dust>(tumbler).unwrap().0
    }

    fn show() -> (App, Entity) {
        let mut app = theatre();
        app.add_plugins(finale);
        let tumbler = enter_tumbler(&mut app);
        app.update();
        (app, tumbler)
    }

    fn assert_place(app: &App, tumbler: Entity, x: f32, y: f32, rule: &str) {
        let place = place(app, tumbler);
        assert!(
            place.distance(Vec2::new(x, y)) < 0.01,
            "{rule}: the tumbler should be at [{x}, {y}], but it is at {place}"
        );
    }

    #[test]
    fn rule_1_the_events_are_part_of_the_clip() {
        // A bare stage, without the finale: only the clip and two listeners.
        #[derive(Resource, Default)]
        struct Heard(Vec<u32>);
        let mut app = theatre();
        app.init_resource::<Heard>()
            .add_observer(|thud: On<Thud>, mut heard: ResMut<Heard>| heard.0.push(thud.dust))
            .add_observer(|_: On<ActOver>, mut heard: ResMut<Heard>| heard.0.push(0));
        let tumbler = enter_tumbler(&mut app);
        let node = app.world().get::<Acts>(tumbler).unwrap().somersault;
        app.world_mut().get_mut::<AnimationPlayer>(tumbler).unwrap().play(node);
        app.update();
        // An event fires in the frame that moves *past* its time.
        for (seconds, expected) in
            [(1.0, &[][..]), (0.25, &[3]), (0.25, &[3]), (0.25, &[3, 5]), (0.25, &[3, 5, 0])]
        {
            run_for(&mut app, seconds);
            assert_eq!(
                app.world().resource::<Heard>().0,
                expected,
                "the clip should trigger dust 3 at 1 s, dust 5 at 1.5 s, and ActOver (shown \
                here as 0) at 2 s"
            );
        }
    }

    #[test]
    fn rule_2_the_somersault_starts_at_once() {
        let (mut app, tumbler) = show();
        run_for(&mut app, 0.5);
        assert_place(&app, tumbler, 1.0, 2.0, "rule 2, after 0.5 s");
        run_for(&mut app, 0.75);
        assert_place(&app, tumbler, 2.5, 1.0, "rule 2, after 1.25 s");
    }

    #[test]
    fn rule_3_only_the_tumbler_that_landed_is_dusty() {
        let (mut app, first) = show();
        run_for(&mut app, 0.75);
        let second = enter_tumbler(&mut app);
        assert_eq!(dust(&app, first), 0, "rule 3: nobody has landed yet");
        run_for(&mut app, 0.5);
        assert_eq!(dust(&app, first), 3, "rule 3: the first tumbler has landed once");
        assert_eq!(dust(&app, second), 0, "rule 3: the second tumbler is still in the air");
        run_for(&mut app, 4.0);
        assert_eq!(dust(&app, first), 8, "rule 3: two landings, 3 + 5 dust");
        assert_eq!(dust(&app, second), 8, "rule 3: two landings, 3 + 5 dust");
    }

    #[test]
    fn rules_3_and_4_listen_to_the_events() {
        let (mut app, tumbler) = show();
        run_for(&mut app, 0.25);
        // Both events come early, and not from the clip.
        let trigger = || AnimationEventTrigger { target: tumbler };
        app.world_mut().trigger_with(Thud { dust: 20 }, trigger());
        app.world_mut().trigger_with(ActOver, trigger());
        assert_eq!(dust(&app, tumbler), 20, "rule 3: any `Thud` adds its own `dust`, at once");
        run_for(&mut app, 0.5);
        let sway = app.world().get::<Acts>(tumbler).unwrap().sway;
        let player = app.world().get::<AnimationPlayer>(tumbler).unwrap();
        assert!(player.is_playing_animation(sway), "rule 4: `ActOver` is the signal to sway");
    }

    #[test]
    fn rule_4_the_tumbler_fades_into_an_endless_sway() {
        let (mut app, tumbler) = show();
        run_for(&mut app, 2.0);
        assert_place(&app, tumbler, 4.0, 0.0, "rule 4, at the end of the somersault");
        run_for(&mut app, 0.25);
        let y = place(&app, tumbler).y;
        assert!(
            (y + 0.5).abs() < 0.01,
            "rule 4: halfway through the crossfade the height should be -0.5, but it is {y}"
        );
        run_for(&mut app, 0.75);
        assert_place(&app, tumbler, 5.0, -1.0, "rule 4, after swaying for 1 s");
        run_for(&mut app, 10.0);
        assert_place(&app, tumbler, 5.0, -1.0, "rule 4, after swaying for 11 s");
    }
}
