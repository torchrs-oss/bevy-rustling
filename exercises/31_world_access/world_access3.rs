//! world_access3 -- "The Vanishing Cue Sheet"
//!
//! The cue sheet lists everything that must happen tonight, and each cue may do
//! anything at all to the world: it is a function taking `&mut World`. So here is a
//! riddle. The cue sheet is a resource, it lives *in* the world. How do you read the
//! sheet while giving the whole world away to a cue? The borrow checker says no.
//!
//! The stage manager's answer was to take the sheet out of the world, call the cue,
//! and put the sheet back. That works, until somebody shouts "Hold!" and the system
//! returns early. The sheet is gone, and the show never resumes.
//!
//! `World::resource_scope` does this trick properly. It lifts the resource out, hands
//! your closure both halves, and puts the resource back when the closure ends, no
//! matter how it ends:
//!
//!     world.resource_scope(|world, mut score: Mut<Score>| {
//!         // `world` is everything except `Score`: use both freely
//!         score.0 += world.query::<&Coin>().iter(world).count();
//!     });
//!
//! "No matter how" includes `return`, `?` and even a panic. Two things to know:
//!
//! * While the scope is open, the resource is *not* in the world. Asking for
//!   `world.resource::<Score>()` in there panics.
//! * Going out and in again counts as an insertion, so to change detection the
//!   resource looks added and changed after every scope.
//!
//! Your mission: rewrite `call_next_cue` with `resource_scope`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.resource_scope

use bevy::prelude::*;

type Cue = Box<dyn Fn(&mut World) + Send + Sync>;

/// Everything that happens tonight, and the number of the cue to call next.
#[derive(Resource, Default)]
struct CueSheet {
    cues: Vec<Cue>,
    next: usize,
}

/// While somebody shouts "Hold!", no cue is called.
#[derive(Resource, Default)]
struct Hold(bool);

/// Calls one cue per frame, unless the show is on hold or the sheet is finished.
fn call_next_cue(world: &mut World) {
    // TODO: use `resource_scope`, so that the sheet always finds its way back.
    let Some(mut sheet) = world.remove_resource::<CueSheet>() else {
        return;
    };
    if world.resource::<Hold>().0 || sheet.next >= sheet.cues.len() {
        return;
    }
    let cue = &sheet.cues[sheet.next];
    cue(world);
    sheet.next += 1;
    world.insert_resource(sheet);
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Hold>()
        .insert_resource(CueSheet {
            cues: vec![
                Box::new(|_| println!("Cue 1: house lights down.")),
                Box::new(|_| println!("Cue 2: thunder!")),
            ],
            next: 0,
        })
        .add_systems(Update, call_next_cue);
    app.update();
    app.world_mut().resource_mut::<Hold>().0 = true;
    println!("Hold! The cat is on stage.");
    app.update();
    app.world_mut().resource_mut::<Hold>().0 = false;
    app.update();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Called(Vec<&'static str>);

    fn cue(name: &'static str) -> Cue {
        Box::new(move |world| world.resource_mut::<Called>().0.push(name))
    }

    fn theatre(cues: Vec<Cue>) -> App {
        let mut app = App::new();
        app.init_resource::<Called>()
            .init_resource::<Hold>()
            .insert_resource(CueSheet { cues, next: 0 })
            .add_systems(Update, call_next_cue);
        app
    }

    fn called(app: &App) -> &[&'static str] {
        &app.world().resource::<Called>().0
    }

    #[test]
    fn the_show_goes_on_after_a_hold() {
        let mut app = theatre(vec![cue("lights"), cue("thunder")]);
        app.update();
        assert_eq!(called(&app), ["lights"], "one cue per frame");

        app.world_mut().resource_mut::<Hold>().0 = true;
        app.update();
        assert_eq!(called(&app), ["lights"], "no cues during a hold");

        app.world_mut().resource_mut::<Hold>().0 = false;
        app.update();
        assert_eq!(
            called(&app),
            ["lights", "thunder"],
            "after the hold the next cue should be called: what happened to the CueSheet?"
        );

        app.update();
        assert_eq!(called(&app), ["lights", "thunder"], "each cue is called only once");
    }

    #[test]
    fn the_sheet_survives_a_disaster() {
        use std::panic::{catch_unwind, AssertUnwindSafe};

        let mut app = theatre(vec![Box::new(|_| panic!("the trapdoor jams!"))]);
        let world = app.world_mut();
        let disaster = catch_unwind(AssertUnwindSafe(|| call_next_cue(world)));
        assert!(disaster.is_err(), "the cue should have been called, and panicked");
        assert!(
            app.world().contains_resource::<CueSheet>(),
            "even when a cue panics, the CueSheet should return to the world: \
             let `resource_scope` put it back"
        );
    }

    #[test]
    fn a_cue_gets_the_world_without_the_sheet() {
        let peek: Cue = Box::new(|world| {
            let answer = if world.contains_resource::<CueSheet>() {
                "sheet in the world"
            } else {
                "sheet in your hand"
            };
            world.resource_mut::<Called>().0.push(answer);
        });
        let mut app = theatre(vec![peek]);
        app.update();
        assert_eq!(
            called(&app),
            ["sheet in your hand"],
            "call the cue inside the resource_scope"
        );
    }
}
