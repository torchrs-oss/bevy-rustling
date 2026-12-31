//! observers4 -- "Two Levers"
//!
//! Two levers stick out of the wall. The brass one opens the door. The bone one
//! opens the pit under your feet. Whoever wired them up connected both levers to
//! both mechanisms, so every visitor gets a door *and* a pit.
//!
//! `app.add_observer(f)` is global: `f` runs whichever entity is targeted. You can
//! also attach an observer to one entity, and it runs only for events that target
//! that entity:
//!
//! ```ignore
//! commands.spawn(Dragon).observe(breathe_fire);   // this dragon only
//! ```
//!
//! This is how you give things individual behaviour (think of buttons in a menu)
//! without a marker component and an `if` for each. Such an observer goes away
//! together with the entity it watches.
//!
//! Your mission: attach each mechanism to its own lever, and to nothing else.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.EntityCommands.html#method.observe

use bevy::prelude::*;

#[derive(Component)]
struct BrassLever;

#[derive(Component)]
struct BoneLever;

/// Somebody pulled the lever `entity`.
#[derive(EntityEvent)]
struct Pull {
    entity: Entity,
}

#[derive(Resource, Default, Debug, PartialEq)]
struct Corridor {
    door_open: bool,
    pit_open: bool,
}

fn open_door(_pull: On<Pull>, mut corridor: ResMut<Corridor>) {
    corridor.door_open = true;
}

fn open_pit(_pull: On<Pull>, mut corridor: ResMut<Corridor>) {
    corridor.pit_open = true;
}

fn install_levers(mut commands: Commands) {
    // TODO: the brass lever opens the door, the bone lever opens the pit.
    commands.spawn(BrassLever);
    commands.spawn(BoneLever);
}

fn lever_room(app: &mut App) {
    app.init_resource::<Corridor>()
        .add_systems(Startup, install_levers)
        // TODO: these react to every lever in the dungeon. They should not be global.
        .add_observer(open_door)
        .add_observer(open_pit);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(lever_room);
    app.update();
    let world = app.world_mut();
    let brass = world.query_filtered::<Entity, With<BrassLever>>().single(world).unwrap();
    world.trigger(Pull { entity: brass });
    println!("After pulling the brass lever: {:?}", world.resource::<Corridor>());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::observer::ObservedBy;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(lever_room);
        app.update();
        app
    }

    fn lever<L: Component>(app: &mut App) -> Entity {
        let world = app.world_mut();
        let mut levers = world.query_filtered::<Entity, With<L>>();
        levers.single(world).expect("there should be exactly one lever of each kind")
    }

    #[test]
    fn the_brass_lever_opens_only_the_door() {
        let mut app = build();
        let brass = lever::<BrassLever>(&mut app);
        app.world_mut().trigger(Pull { entity: brass });
        let corridor = app.world().resource::<Corridor>();
        assert!(corridor.door_open, "the brass lever should open the door");
        assert!(!corridor.pit_open, "the brass lever should not open the pit");
    }

    #[test]
    fn the_bone_lever_opens_only_the_pit() {
        let mut app = build();
        let bone = lever::<BoneLever>(&mut app);
        app.world_mut().trigger(Pull { entity: bone });
        let corridor = app.world().resource::<Corridor>();
        assert!(corridor.pit_open, "the bone lever should open the pit");
        assert!(!corridor.door_open, "the bone lever should not open the door");
    }

    #[test]
    fn a_loose_lever_does_nothing() {
        let mut app = build();
        let loose = app.world_mut().spawn_empty().id();
        app.world_mut().trigger(Pull { entity: loose });
        assert_eq!(
            *app.world().resource::<Corridor>(),
            Corridor::default(),
            "a lever that is not wired to anything should do nothing"
        );
    }

    #[test]
    fn the_observers_sit_on_the_levers() {
        let mut app = build();
        for lever in [lever::<BrassLever>(&mut app), lever::<BoneLever>(&mut app)] {
            // Bevy adds `ObservedBy` to every entity that has an observer of its own.
            assert!(
                app.world().get::<ObservedBy>(lever).is_some(),
                "each lever should have its own observer, attached with `.observe(..)`"
            );
        }
    }
}
