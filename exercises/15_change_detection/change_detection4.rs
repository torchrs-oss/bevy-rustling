//! change_detection4 -- "The Clicking Lamps"
//!
//! Every display case has a lamp that lights up while someone is near it. An
//! electrician logs each time a lamp is switched. According to the log, every
//! lamp is switched every single frame, even in an empty museum.
//!
//! Change detection does not compare values. It flags a component as changed as
//! soon as you reach it *mutably*, which is what happens here:
//!
//! ```ignore
//! *lamp = Lamp::Off; // flagged as changed, even if it was already `Off`
//! ```
//!
//! (Merely looping over `&mut Lamp` without writing flags nothing.) When a type
//! implements `PartialEq`, components and resources offer `set_if_neq`, which
//! writes and flags only if the new value is different.
//!
//! Your mission: make `control_lamps` flag a lamp only when it really switches.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/trait.DetectChangesMut.html

use bevy::prelude::*;

#[derive(Component, Debug, PartialEq, Clone, Copy)]
enum Lamp {
    On,
    Off,
}

/// Is anyone standing near this case?
#[derive(Component)]
struct Nearby(bool);

fn control_lamps(mut cases: Query<(&Nearby, &mut Lamp)>) {
    for (nearby, mut lamp) in &mut cases {
        let wanted = if nearby.0 { Lamp::On } else { Lamp::Off };
        // TODO: this counts as a change even when the lamp already is `wanted`.
        *lamp = wanted;
    }
}

fn electrician(switched: Query<(&Name, &Lamp), Changed<Lamp>>) {
    for (name, lamp) in &switched {
        println!("{name}: {lamp:?}");
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, (control_lamps, electrician).chain());
    app.world_mut()
        .spawn((Name::new("Ruby case"), Nearby(false), Lamp::Off));
    for _ in 0..3 {
        app.update();
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Switched(u32);

    fn meter(switched: Query<(), Changed<Lamp>>, mut total: ResMut<Switched>) {
        total.0 = switched.iter().count() as u32;
    }

    /// Runs one frame and returns how many lamps were flagged as changed.
    fn switched(app: &mut App) -> u32 {
        app.update();
        app.world().resource::<Switched>().0
    }

    #[test]
    fn lamps_are_only_flagged_when_they_really_switch() {
        let mut app = App::new();
        app.init_resource::<Switched>()
            .add_systems(Update, (control_lamps, meter).chain());
        let ruby = app.world_mut().spawn((Nearby(false), Lamp::Off)).id();
        let gold = app.world_mut().spawn((Nearby(false), Lamp::Off)).id();

        assert_eq!(switched(&mut app), 2, "newly installed lamps count as changed");
        assert_eq!(
            switched(&mut app),
            0,
            "the museum is empty, so no lamp should be flagged"
        );
        app.world_mut().get_mut::<Nearby>(gold).unwrap().0 = false;
        assert_eq!(
            switched(&mut app),
            0,
            "the sensor said `false` again: that lamp did not switch"
        );

        app.world_mut().get_mut::<Nearby>(ruby).unwrap().0 = true;
        assert_eq!(switched(&mut app), 1, "exactly one lamp had to switch on");
        assert_eq!(app.world().get::<Lamp>(ruby), Some(&Lamp::On));
        assert_eq!(app.world().get::<Lamp>(gold), Some(&Lamp::Off));
        assert_eq!(switched(&mut app), 0, "a lamp that stays on has not switched");

        app.world_mut().get_mut::<Nearby>(ruby).unwrap().0 = false;
        assert_eq!(switched(&mut app), 1, "the visitor left: one lamp switches off");
        assert_eq!(app.world().get::<Lamp>(ruby), Some(&Lamp::Off));
    }
}
