//! performance1 -- "One Nest, Many Chambers"
//!
//! The colony is growing, and the Queen has noticed that her ants spend more time
//! moving house than working. Every ant that picks up a crumb is packed up and
//! carried to another chamber. When she drops the crumb, she is carried back.
//!
//! The chambers are real. Bevy files every entity by its exact set of components:
//!
//! * An *archetype* is one such set, for example `[Ant, Position]`. Inserting or
//!   removing a component always moves the entity to another archetype.
//! * A *table* is where the data lives: one tightly packed column per component.
//!   Reading a column from top to bottom is the fastest thing a CPU can do.
//!
//! By default a component is a table column, so inserting or removing it copies
//! *all* the table data of that entity into another table. A component with
//! `#[component(storage = "SparseSet")]` lives in its own side storage instead. The
//! archetype still changes, but that is mere bookkeeping: the table data stays put.
//! The price is paid when reading: each value has to be looked up entity by entity.
//!
//! So: tables for what you *read* all the time, sparse sets for what *comes and
//! goes* all the time.
//!
//! Your mission: one of the four components below changes hands every frame. Give
//! that one, and only that one, the right storage.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/component/trait.Component.html#choosing-a-storage-type

use bevy::prelude::*;

#[derive(Component)]
struct Ant;

#[derive(Component)]
struct Position(Vec2);

#[derive(Component)]
struct Speed(Vec2);

// Inserted and removed all day long, so it lives beside the tables, not in them.
#[derive(Component)]
#[component(storage = "SparseSet")]
struct Carrying;

/// Reads every ant, every frame.
fn walk(mut ants: Query<(&mut Position, &Speed), With<Ant>>) {
    for (mut position, speed) in &mut ants {
        position.0 += speed.0;
    }
}

/// Every ant either picks up a crumb or drops the one she has, every frame.
fn pick_up_or_drop(mut commands: Commands, ants: Query<(Entity, Has<Carrying>), With<Ant>>) {
    for (ant, carrying) in &ants {
        if carrying {
            commands.entity(ant).remove::<Carrying>();
        } else {
            commands.entity(ant).insert(Carrying);
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_systems(Update, (walk, pick_up_or_drop).chain());
    let ant = app
        .world_mut()
        .spawn((Ant, Position(Vec2::ZERO), Speed(Vec2::X)))
        .id();
    for _ in 0..4 {
        app.update();
        let ant = app.world().entity(ant);
        let archetype = ant.archetype();
        println!("{:?} in {:?}", archetype.id(), archetype.table_id());
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::component::StorageType;

    fn storage_of<T: Component>() -> StorageType {
        let mut world = World::new();
        let id = world.register_component::<T>();
        world.components().get_info(id).unwrap().storage_type()
    }

    #[test]
    fn ants_do_not_move_house_to_carry_a_crumb() {
        let mut app = App::new();
        app.add_systems(Update, (walk, pick_up_or_drop).chain());
        let ants: Vec<Entity> = app
            .world_mut()
            .spawn_batch((0..50).map(|_| (Ant, Position(Vec2::ZERO), Speed(Vec2::X))))
            .collect();
        let home = app.world().entity(ants[0]).archetype().table_id();

        for frame in 1..=6 {
            let before = app.world().entity(ants[0]).archetype().id();
            app.update();
            for &ant in &ants {
                let ant = app.world().entity(ant);
                assert_eq!(
                    ant.contains::<Carrying>(),
                    frame % 2 == 1,
                    "ants should pick up a crumb in one frame and drop it in the next"
                );
                assert_eq!(ant.get::<Position>().unwrap().0.x, frame as f32);
                assert_ne!(
                    ant.archetype().id(),
                    before,
                    "another set of components is always another archetype"
                );
                assert_eq!(
                    ant.archetype().table_id(),
                    home,
                    "frame {frame}: the data of an ant was copied to another table, \
                     just because she picked up or dropped a crumb"
                );
            }
        }
    }

    #[test]
    fn data_that_is_read_every_frame_stays_in_tables() {
        assert_eq!(storage_of::<Ant>(), StorageType::Table, "`Ant` never changes");
        assert_eq!(
            storage_of::<Position>(),
            StorageType::Table,
            "`walk` goes through every `Position`: that is what tables are for"
        );
        assert_eq!(
            storage_of::<Speed>(),
            StorageType::Table,
            "`walk` goes through every `Speed`: that is what tables are for"
        );
    }
}
