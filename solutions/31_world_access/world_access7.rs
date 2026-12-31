//! world_access7 -- "Opening Night"
//!
//! The house is full and the script is in your hands. You call cue after cue, and each
//! one must be finished before the next begins: an actor who enters on cue 3 has to be
//! there to bow on cue 4, in the same frame. A job for an exclusive system.
//!
//! You have all the tools but one. Some cues are already written, as ordinary systems
//! with queries and commands. There is no need to rewrite them:
//!
//!     use bevy::ecs::system::RunSystemOnce;
//!     let coins: usize = world.run_system_once(count_coins)?;
//!
//! `run_system_once` runs a system right now, applies its commands, and gives you what
//! it returned, or a `RunSystemError`. It builds the system from scratch each time, so a
//! `Local` or a `MessageReader` in it starts empty. For a system that must remember,
//! use a registered system or a `SystemState`.
//!
//! Your mission: write `run_show`. Every frame it performs the cues of the `Script`
//! from `next` onwards, until it has performed an `Interval` or reached the end:
//!
//! | cue                  | what happens                                               |
//! |----------------------|------------------------------------------------------------|
//! | `Enter(role)`        | spawn an actor: a `Role` with a `Costume` named "plain"    |
//! | `Exit(role)`         | despawn that actor; if there is none, add the line         |
//! |                      | "<role> missed the exit" to the `Review`                   |
//! | `SwapCostumes(a, b)` | the two actors trade costumes (both are on stage)          |
//! | `ChangeScenery`      | run the system `change_scenery`                            |
//! | `Bow`                | run the system `take_a_bow`, and add the line              |
//! |                      | "<n> took a bow" to the `Review`, where n is its result    |
//! | `Interval`           | stop for this frame; the next frame goes on after it       |
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.RunSystemOnce.html

use bevy::ecs::system::{RunSystemError, RunSystemOnce};
use bevy::prelude::*;
use crew::{change_scenery, take_a_bow, Bows, Scenery};

enum Cue {
    Enter(&'static str),
    Exit(&'static str),
    SwapCostumes(&'static str, &'static str),
    ChangeScenery,
    Bow,
    Interval,
}

#[derive(Resource)]
struct Script {
    cues: Vec<Cue>,
    /// Index of the first cue that has not been performed yet.
    next: usize,
}

#[derive(Component)]
#[require(Bows)]
struct Role(&'static str);

/// Not `Clone`: costumes are moved, never copied.
#[derive(Component, Debug, PartialEq)]
struct Costume(String);

/// What the critic writes down.
#[derive(Resource, Default)]
struct Review(Vec<String>);

/// The stage crew. Only they can change the scenery or count bows. Nothing to fix here.
mod crew {
    use super::*;

    /// How often this actor has bowed.
    #[derive(Component, Default, Deref)]
    pub struct Bows(u32);

    /// The scenery of scene number n.
    #[derive(Component, Deref)]
    pub struct Scenery(u32);

    /// Replaces the scenery with that of the next scene.
    pub fn change_scenery(mut commands: Commands, old: Query<(Entity, &Scenery)>) {
        let mut scene = 0;
        for (piece, scenery) in &old {
            scene = scene.max(scenery.0);
            commands.entity(piece).despawn();
        }
        commands.spawn(Scenery(scene + 1));
    }

    /// Everybody on stage bows. Returns how many did.
    pub fn take_a_bow(mut actors: Query<&mut Bows>) -> usize {
        for mut bows in &mut actors {
            bows.0 += 1;
        }
        actors.iter().len()
    }
}

/// Finds the actor who plays `role`.
fn find(world: &mut World, role: &str) -> Option<Entity> {
    let mut actors = world.query::<(Entity, &Role)>();
    let mut found = actors.iter(world).filter(|(_, r)| r.0 == role);
    found.next().map(|(actor, _)| actor)
}

fn run_show(world: &mut World) -> Result<(), RunSystemError> {
    world.resource_scope(|world, mut script: Mut<Script>| {
        while script.next < script.cues.len() {
            let index = script.next;
            script.next += 1;
            match &script.cues[index] {
                Cue::Enter(role) => {
                    world.spawn((Role(role), Costume("plain".into())));
                }
                Cue::Exit(role) => match find(world, role) {
                    Some(actor) => {
                        world.despawn(actor);
                    }
                    None => {
                        let line = format!("{role} missed the exit");
                        world.resource_mut::<Review>().0.push(line);
                    }
                },
                Cue::SwapCostumes(a, b) => {
                    let (Some(a), Some(b)) = (find(world, a), find(world, b)) else {
                        continue;
                    };
                    let from_a = world.entity_mut(a).take::<Costume>();
                    let from_b = world.entity_mut(b).take::<Costume>();
                    if let Some(costume) = from_a {
                        world.entity_mut(b).insert(costume);
                    }
                    if let Some(costume) = from_b {
                        world.entity_mut(a).insert(costume);
                    }
                }
                Cue::ChangeScenery => world.run_system_once(change_scenery)?,
                Cue::Bow => {
                    let count = world.run_system_once(take_a_bow)?;
                    let line = format!("{count} took a bow");
                    world.resource_mut::<Review>().0.push(line);
                }
                Cue::Interval => break,
            }
        }
        Ok(())
    })
}

fn main() {
    let cues = vec![
        Cue::ChangeScenery,
        Cue::Enter("Romeo"),
        Cue::Enter("Juliet"),
        Cue::Interval,
        Cue::Exit("Mercutio"),
        Cue::Bow,
    ];
    let mut app = App::new();
    app.init_resource::<Review>()
        .insert_resource(Script { cues, next: 0 })
        .add_systems(Update, run_show);
    app.update();
    app.update();
    println!("The critic writes: {:?}", app.world().resource::<Review>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn theatre(cues: Vec<Cue>) -> App {
        let mut app = App::new();
        app.init_resource::<Review>()
            .insert_resource(Script { cues, next: 0 })
            .add_systems(Update, run_show);
        app
    }

    fn on_stage(app: &mut App) -> Vec<&'static str> {
        let world = app.world_mut();
        let mut actors = world.query::<&Role>();
        let mut roles: Vec<_> = actors.iter(world).map(|role| role.0).collect();
        roles.sort();
        roles
    }

    fn actor(app: &mut App, role: &str) -> Entity {
        find(app.world_mut(), role).unwrap_or_else(|| panic!("{role} should be on stage"))
    }

    fn scenes(app: &mut App) -> Vec<u32> {
        let world = app.world_mut();
        let mut scenery = world.query::<&Scenery>();
        scenery.iter(world).map(|s| **s).collect()
    }

    fn review(app: &App) -> &[String] {
        &app.world().resource::<Review>().0
    }

    #[test]
    fn actors_come_and_go() {
        let mut app = theatre(vec![
            Cue::Enter("Romeo"),
            Cue::Enter("Juliet"),
            Cue::Exit("Romeo"),
            Cue::Exit("Mercutio"),
        ]);
        app.update();
        assert_eq!(on_stage(&mut app), ["Juliet"], "Romeo entered and left again");
        let juliet = actor(&mut app, "Juliet");
        assert_eq!(
            app.world().get::<Costume>(juliet),
            Some(&Costume("plain".into())),
            "actors enter in a plain costume"
        );
        assert_eq!(
            review(&app),
            ["Mercutio missed the exit"],
            "Romeo left properly, but Mercutio was never on stage"
        );
    }

    #[test]
    fn everyone_on_stage_bows_at_that_moment() {
        let mut app = theatre(vec![
            Cue::Enter("Romeo"),
            Cue::Bow,
            Cue::Enter("Juliet"),
            Cue::Bow,
        ]);
        app.update();
        assert_eq!(
            review(&app),
            ["1 took a bow", "2 took a bow"],
            "each cue should see the result of the cues before it"
        );
        for (role, bows) in [("Romeo", 2), ("Juliet", 1)] {
            let entity = actor(&mut app, role);
            let bowed = **app.world().get::<Bows>(entity).unwrap();
            assert_eq!(bowed, bows, "{role} should have bowed {bows} time(s)");
        }
    }

    #[test]
    fn the_scenery_changes_twice_in_one_frame() {
        let mut app = theatre(vec![Cue::ChangeScenery, Cue::ChangeScenery]);
        app.update();
        assert_eq!(
            scenes(&mut app),
            [2],
            "two changes lead to scene 2, with the scenery of scene 1 cleared away"
        );
    }

    #[test]
    fn the_show_pauses_at_an_interval_and_ends_at_the_end() {
        let mut app = theatre(vec![
            Cue::Enter("Romeo"),
            Cue::Interval,
            Cue::Enter("Juliet"),
            Cue::Interval,
            Cue::Interval,
            Cue::Bow,
        ]);
        app.update();
        assert_eq!(on_stage(&mut app), ["Romeo"], "Juliet enters after the interval");
        app.update();
        assert_eq!(on_stage(&mut app), ["Juliet", "Romeo"], "the second act has begun");
        app.update();
        assert!(review(&app).is_empty(), "every Interval lasts until the next frame");
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(review(&app), ["2 took a bow"], "after the last cue the show is over");
        assert_eq!(on_stage(&mut app), ["Juliet", "Romeo"], "nobody enters twice");
    }

    #[test]
    fn two_actors_trade_costumes() {
        let mut app = theatre(vec![
            Cue::Enter("Viola"),
            Cue::Enter("Orsino"),
            Cue::Interval,
            Cue::SwapCostumes("Viola", "Orsino"),
        ]);
        app.update();
        let viola = actor(&mut app, "Viola");
        let orsino = actor(&mut app, "Orsino");
        let world = app.world_mut();
        let (dress, cape) = (String::from("dress"), String::from("cape"));
        let labels = [cape.as_ptr(), dress.as_ptr()];
        world.entity_mut(viola).insert(Costume(dress));
        world.entity_mut(orsino).insert(Costume(cape));
        app.update();
        let wears = |entity| app.world().get::<Costume>(entity).map(|c| c.0.as_str());
        assert_eq!(wears(viola), Some("cape"), "Viola should wear Orsino's cape");
        assert_eq!(wears(orsino), Some("dress"), "Orsino should wear Viola's dress");
        let worn = [viola, orsino].map(|entity| wears(entity).unwrap().as_ptr());
        assert_eq!(worn, labels, "move the costumes, do not make copies of them");
    }
}
