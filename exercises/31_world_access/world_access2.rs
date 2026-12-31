//! world_access2 -- "Thirty-Second Quick Change"
//!
//! In the wings an actor climbs out of one costume and into the next. The old one,
//! hand-sewn and irreplaceable, belongs in the laundry basket. At the moment it is
//! thrown on the floor and swept away, and the actor walks on in underwear.
//!
//! You know `EntityCommands`, from `commands.entity(e)`. With direct access to the
//! world there is a stronger sibling, `EntityWorldMut`:
//!
//! |                   | `EntityCommands`     | `EntityWorldMut`                |
//! |-------------------|----------------------|---------------------------------|
//! | you get it from   | `commands.entity(e)` | `world.entity_mut(e)`           |
//! |                   | `commands.spawn(..)` | `world.spawn(..)`               |
//! | insert, remove    | later                | now                             |
//! | read the entity   | no                   | `get::<T>()`, `contains::<T>()` |
//! | give back a value | no                   | `take::<T>() -> Option<T>`      |
//!
//! `remove` destroys the component; `take` removes it and hands it to you. An
//! `EntityWorldMut` also reaches resources, with `resource_mut::<R>()`.
//!
//! The two work together. An ordinary system can queue a function that takes an
//! `EntityWorldMut`: `commands.entity(e).queue(function)`. It runs, with full power,
//! when the commands are applied. `call_changes` below does that.
//!
//! Your mission: write `quick_change` so that no costume is lost. (A `Costume` cannot
//! be cloned, so there is no way around moving it.)
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.EntityWorldMut.html

use bevy::prelude::*;

/// What an actor is wearing. One of a kind: deliberately not `Clone`.
#[derive(Component, Debug, PartialEq)]
struct Costume {
    name: String,
    sequins: u32,
}

/// The costume that hangs ready for this actor's next scene.
#[derive(Component)]
struct UpNext(Costume);

#[derive(Resource, Default)]
struct Laundry(Vec<Costume>);

fn quick_change(mut actor: EntityWorldMut) {
    // TODO: if the actor has a costume `UpNext`, they should end up wearing it, no
    // longer have an `UpNext`, and the costume they wore before (if any) should be
    // in the `Laundry`. An actor with nothing up next keeps their costume on.
    if actor.contains::<UpNext>() {
        actor.remove::<UpNext>();
        actor.remove::<Costume>();
    }
}

/// Runs a quick change for everybody who has a costume waiting.
fn call_changes(mut commands: Commands, actors: Query<Entity, With<UpNext>>) {
    for actor in &actors {
        commands.entity(actor).queue(quick_change);
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Laundry>()
        .add_systems(Update, call_changes);
    let rags = Costume { name: "rags".into(), sequins: 0 };
    let gown = Costume { name: "ball gown".into(), sequins: 900 };
    let actor = app.world_mut().spawn((rags, UpNext(gown))).id();
    app.update();
    println!("Cinderella wears: {:?}", app.world().get::<Costume>(actor));
    println!("In the laundry: {:?}", app.world().resource::<Laundry>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn costume(name: &str, sequins: u32) -> Costume {
        Costume { name: name.into(), sequins }
    }

    fn wings() -> World {
        let mut world = World::new();
        world.init_resource::<Laundry>();
        world
    }

    #[test]
    fn the_new_costume_is_on_and_the_old_one_is_in_the_laundry() {
        let mut world = wings();
        let (rags, gown) = (costume("rags", 3), costume("ball gown", 900));
        let labels = [rags.name.as_ptr(), gown.name.as_ptr()];
        let actor = world.spawn((rags, UpNext(gown))).id();
        quick_change(world.entity_mut(actor));

        assert_eq!(
            world.get::<Costume>(actor),
            Some(&costume("ball gown", 900)),
            "the actor should be wearing the costume that was up next"
        );
        assert!(
            !world.entity(actor).contains::<UpNext>(),
            "nothing should be left on the UpNext hanger"
        );
        assert_eq!(
            world.resource::<Laundry>().0,
            [costume("rags", 3)],
            "the old costume should be in the laundry"
        );
        let worn = world.get::<Costume>(actor).unwrap();
        assert_eq!(
            [world.resource::<Laundry>().0[0].name.as_ptr(), worn.name.as_ptr()],
            labels,
            "these are cheap copies! Move the real costumes: `take` them"
        );
    }

    #[test]
    fn an_actor_with_nothing_up_next_stays_dressed() {
        let mut world = wings();
        let actor = world.spawn(costume("armour", 0)).id();
        quick_change(world.entity_mut(actor));
        assert_eq!(
            world.get::<Costume>(actor),
            Some(&costume("armour", 0)),
            "without a next costume the actor should keep the current one on"
        );
        assert!(
            world.resource::<Laundry>().0.is_empty(),
            "nobody changed, so nothing goes to the laundry"
        );
    }

    #[test]
    fn an_undressed_actor_can_get_dressed() {
        let mut world = wings();
        let actor = world.spawn(UpNext(costume("toga", 1))).id();
        quick_change(world.entity_mut(actor));
        assert_eq!(
            world.get::<Costume>(actor),
            Some(&costume("toga", 1)),
            "an actor without a costume should still get the next one"
        );
        assert!(
            world.resource::<Laundry>().0.is_empty(),
            "there was no old costume to wash"
        );
    }

    #[test]
    fn a_system_can_queue_quick_changes() {
        let mut app = App::new();
        app.init_resource::<Laundry>()
            .add_systems(Update, call_changes);
        for sequins in 1..=3 {
            app.world_mut()
                .spawn((costume("old", sequins), UpNext(costume("new", 0))));
        }
        app.update();

        let basket = &app.world().resource::<Laundry>().0;
        assert_eq!(basket.len(), 3, "three actors changed");
        let sequins: u32 = basket.iter().map(|c| c.sequins).sum();
        assert_eq!(sequins, 1 + 2 + 3, "the *old* costumes belong in the laundry");
    }
}
