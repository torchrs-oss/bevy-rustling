//! commands3 -- "Ribbit"
//!
//! A cursed apprentice should BECOME a frog. Instead the tower is filling up
//! with strange new frogs while the apprentices stand around, still cursed.
//!
//! `commands.spawn` always makes a brand new entity. To change one that already
//! exists, ask for its `EntityCommands` with `commands.entity(id)`:
//!
//!     commands
//!         .entity(prince)
//!         .remove::<Crown>()      // take a component off
//!         .insert(Warts);         // put one on (or overwrite it)
//!
//! Everything you don't touch (the name, say) stays on the entity.
//!
//! Your mission: turn every `Cursed` apprentice into a frog. The same entity
//! gains `Frog` and loses both `Human` and `Cursed`. Everyone else is left alone.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html

use bevy::prelude::*;

#[derive(Component)]
struct Human;

#[derive(Component)]
struct Frog;

#[derive(Component)]
struct Cursed;

fn polymorph(mut commands: Commands, cursed: Query<Entity, With<Cursed>>) {
    for apprentice in &cursed {
        commands
            .entity(apprentice)
            .remove::<(Human, Cursed)>()
            .insert(Frog);
    }
}

fn main() {
    App::new().add_systems(Update, polymorph).run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_cursed_become_frogs() {
        let mut app = App::new();
        app.add_systems(Update, polymorph);
        let world = app.world_mut();
        let pip = world.spawn((Name::new("Pip"), Human, Cursed)).id();
        let wren = world.spawn((Name::new("Wren"), Human)).id();
        app.update();
        app.update();

        let world = app.world_mut();
        let pip = world.entity(pip);
        assert!(pip.contains::<Frog>(), "Pip was cursed, but is not a Frog");
        assert!(!pip.contains::<Human>(), "Pip is a frog and still Human");
        assert!(!pip.contains::<Cursed>(), "the curse should be used up");
        assert!(pip.contains::<Name>(), "Pip should keep their name");

        let wren = world.entity(wren);
        assert!(wren.contains::<Human>() && !wren.contains::<Frog>(), "Wren was not cursed");

        let frogs = world.query::<&Frog>().iter(world).count();
        assert_eq!(frogs, 1, "there should be exactly one frog in the tower");
    }
}
