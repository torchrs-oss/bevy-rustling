//! commands1 -- "Drawing the Circle"
//!
//! Every good summoning starts with a circle: five candles, and a familiar who
//! keeps the wizard company.
//!
//! A system does not poke the `World` directly to create things. It asks for
//! `Commands` and writes down orders, which Bevy carries out shortly after:
//!
//!     let cat = commands.spawn(Cat).id(); // an order: "make a cat"
//!     commands.insert_resource(Pet(cat)); // another: "remember which one"
//!
//! `spawn` hands back an `EntityCommands` for the new entity, and `.id()` gives
//! you its `Entity` right away, ready to be stored for later.
//!
//! Your mission: light the candles, call the familiar, and write down who it is.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Commands.html

use bevy::prelude::*;

/// A candle and its place in the circle: 0, 1, 2, 3 or 4.
#[derive(Component)]
struct Candle(u32);

#[derive(Component)]
struct Familiar;

/// The wizard's bond: which entity is the familiar.
#[derive(Resource)]
struct Bond(Entity);

fn draw_circle(mut commands: Commands) {
    for place in 0..5 {
        commands.spawn(Candle(place));
    }
    let familiar = commands.spawn(Familiar).id();
    commands.insert_resource(Bond(familiar));
}

fn main() {
    App::new().add_systems(Startup, draw_circle).run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_candles_stand_in_the_circle() {
        let mut app = App::new();
        app.add_systems(Startup, draw_circle);
        app.update();

        let world = app.world_mut();
        let mut query = world.query::<&Candle>();
        let mut places: Vec<u32> = query.iter(world).map(|c| c.0).collect();
        places.sort();
        assert_eq!(places, [0, 1, 2, 3, 4], "the circle needs candles 0 to 4");
    }

    #[test]
    fn the_wizard_knows_their_familiar() {
        let mut app = App::new();
        app.add_systems(Startup, draw_circle);
        app.update();

        let world = app.world_mut();
        let mut query = world.query_filtered::<Entity, With<Familiar>>();
        let familiar = query.single(world).expect("there should be exactly one Familiar");
        let bond = world.get_resource::<Bond>().expect("no Bond was recorded");
        assert_eq!(bond.0, familiar, "the Bond points at the wrong entity");
    }
}
