//! observers2 -- "The Axe That Fell Too Late"
//!
//! A tripwire, and above it an axe. The hero snaps the wire and sprints on, all
//! within one frame. The axe hears about it by *message*, politely waits for its
//! turn in the schedule, and splits an empty floor.
//!
//! Messages and events both say "this happened", but they are delivered differently:
//!
//! * A **message** is put in a mailbox. A reader system finds it when the
//!   schedule next runs that reader: later this frame, or in the next one.
//! * An **event** is not stored anywhere. Triggering it runs its observers right
//!   there, before anything else continues.
//!
//! One detail: `commands.trigger(..)` is a command, so it waits in the queue like
//! every other command. When the queue is applied, the observers run. In a
//! `.chain()`, that is before the next system starts. (With `&mut World` you can
//! call `world.trigger(..)`, which does not wait at all.)
//!
//! Your mission: turn `WireSnapped` from a message into an event, and `swing_axe`
//! from a scheduled system into an observer, so the axe falls before the sprint.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/event/trait.Event.html

use bevy::prelude::*;

// TODO: this should be an event.
#[derive(Message)]
struct WireSnapped {
    tile: u32,
}

#[derive(Resource, Debug, PartialEq)]
enum Axe {
    Raised,
    FellOn(u32),
}

#[derive(Resource, Debug, PartialEq)]
enum Hero {
    InCorridor,
    Escaped,
}

// TODO: trigger the event instead of writing a message.
fn snap_wire(mut wires: MessageWriter<WireSnapped>) {
    wires.write(WireSnapped { tile: 3 });
}

// TODO: make this an observer of `WireSnapped`.
fn swing_axe(mut wires: MessageReader<WireSnapped>, mut axe: ResMut<Axe>) {
    for wire in wires.read() {
        *axe = Axe::FellOn(wire.tile);
    }
}

/// The hero gets away, unless the axe already blocks the corridor.
fn sprint(axe: Res<Axe>, mut hero: ResMut<Hero>) {
    if *axe == Axe::Raised {
        *hero = Hero::Escaped;
    }
}

fn corridor(app: &mut App) {
    app.insert_resource(Axe::Raised)
        .insert_resource(Hero::InCorridor)
        // The hero's moves. Leave this line alone: heroes do not wait for traps.
        .add_systems(Update, (snap_wire, sprint).chain())
        // TODO: register the axe as an observer. Events need no `add_message`.
        .add_message::<WireSnapped>()
        .add_systems(PostUpdate, swing_axe);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(corridor);
    app.update();
    println!("Hero: {:?}", app.world().resource::<Hero>());
    println!("Axe:  {:?}", app.world().resource::<Axe>());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// The tiles named by the `WireSnapped` events that were heard.
    #[derive(Resource, Default)]
    struct Heard(Vec<u32>);

    #[test]
    fn the_axe_falls_before_the_hero_sprints() {
        let mut app = App::new();
        app.add_plugins(corridor);
        app.update();
        let world = app.world();
        assert_eq!(*world.resource::<Axe>(), Axe::FellOn(3), "the axe should hit tile 3");
        assert_eq!(
            *world.resource::<Hero>(),
            Hero::InCorridor,
            "the axe fell too late: the hero sprinted past it in the same frame"
        );
    }

    #[test]
    fn the_axe_does_not_wait_for_a_schedule() {
        let mut app = App::new();
        app.add_plugins(corridor);
        app.init_resource::<Heard>()
            .add_observer(|wire: On<WireSnapped>, mut heard: ResMut<Heard>| heard.0.push(wire.tile));
        // Run `snap_wire` alone: no `Update`, no `PostUpdate`, no frame at all.
        app.world_mut().run_system_once(snap_wire).unwrap();
        assert_eq!(
            *app.world().resource::<Axe>(),
            Axe::FellOn(3),
            "no schedule ran here. An observer should react anyway, a scheduled reader cannot"
        );

        assert_eq!(
            app.world().resource::<Heard>().0,
            [3],
            "`snap_wire` should trigger `WireSnapped`, not move the axe itself"
        );

        app.world_mut().trigger(WireSnapped { tile: 7 });
        assert_eq!(
            *app.world().resource::<Axe>(),
            Axe::FellOn(7),
            "any `WireSnapped` event should swing the axe: make `swing_axe` an observer of it"
        );
    }
}
