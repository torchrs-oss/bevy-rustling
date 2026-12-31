//! relationships4 -- "Petitions Go Up, Orders Go Down"
//!
//! The kingdom contains duchies, which contain counties, which contain villages.
//! A villager's petition should reach the very top, but it always gets stuck on
//! the first desk. And when the crown calls for soldiers, only the ones sitting
//! right next to the throne are counted.
//!
//! `ChildOf` and `Children` each cover *one* step. To go the whole way, use the
//! traversal methods that `Query` has for relationships:
//!
//! ```ignore
//! fn explore(parents: Query<&ChildOf>, children: Query<&Children>) {
//!     parents.iter_ancestors(entity);    // parent, grandparent, ... up to the root
//!     parents.root_ancestor(entity);     // just the root (or `entity` itself)
//!     children.iter_descendants(entity); // children, grandchildren, ... all of them
//! }
//! ```
//!
//! None of them include the starting entity, except that the root of a root is
//! itself. The query must fetch exactly the component being followed: `&ChildOf`
//! to climb, `&Children` to descend. (They trust you to have a tree. In a loop,
//! where A is a child of B and B of A, they would walk in circles forever.)
//!
//! Your mission: deliver the petitions to the top and count the whole army.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html

use bevy::prelude::*;

/// A request to the highest authority in the land.
#[derive(Component, Default)]
struct Petition {
    /// Everyone above the petitioner stamps it once, including the last recipient.
    stamps: usize,
    delivered_to: Option<Entity>,
}

#[derive(Component)]
struct Soldier;

/// The number of soldiers anywhere below this entity.
#[derive(Component, Default)]
struct Army(usize);

fn deliver_petitions(
    mut petitions: Query<(Entity, &mut Petition)>,
    parents: Query<&ChildOf>,
) {
    for (sender, mut petition) in &mut petitions {
        // TODO: this stops at the first desk. Go all the way to the top, and
        // collect one stamp from everyone on the way.
        if let Ok(child_of) = parents.get(sender) {
            petition.stamps = 1;
            petition.delivered_to = Some(child_of.parent());
        }
    }
}

fn count_armies(
    mut armies: Query<(Entity, &mut Army)>,
    children: Query<&Children>,
    soldiers: Query<(), With<Soldier>>,
) {
    for (lord, mut army) in &mut armies {
        // TODO: this only counts direct children. Count soldiers at any depth.
        army.0 = children
            .get(lord)
            .map(|children| children.iter().filter(|child| soldiers.contains(*child)).count())
            .unwrap_or(0);
    }
}

fn report(petitions: Query<&Petition>, armies: Query<(&Name, &Army)>, names: Query<&Name>) {
    for petition in &petitions {
        let recipient = petition.delivered_to.and_then(|entity| names.get(entity).ok());
        let recipient = recipient.map_or("nobody", |name| name.as_str());
        println!("Petition: {} stamps, read by {recipient}", petition.stamps);
    }
    for (name, army) in &armies {
        println!("{name} commands {} soldiers", army.0);
    }
}

fn main() {
    App::new()
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                Name::new("Kingdom"),
                Army::default(),
                children![
                    Soldier,
                    (
                        Name::new("Duchy"),
                        Army::default(),
                        children![Soldier, Soldier, (Name::new("Village"), Petition::default())],
                    ),
                ],
            ));
        })
        .add_systems(Update, (deliver_petitions, count_armies, report).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn petitions_reach_the_top() {
        let mut app = App::new();
        app.add_systems(Update, deliver_petitions);
        let world = app.world_mut();
        let kingdom = world.spawn_empty().id();
        let duchy = world.spawn(ChildOf(kingdom)).id();
        let county = world.spawn((ChildOf(duchy), Petition::default())).id();
        let village = world.spawn(ChildOf(county)).id();
        let miller = world.spawn((ChildOf(village), Petition::default())).id();
        // A tiny independent realm with a different top.
        let island = world.spawn_empty().id();
        let fisher = world.spawn((ChildOf(island), Petition::default())).id();
        app.update();

        let check = |sender: Entity, who: &str, top: Entity, stamps: usize| {
            let petition = app.world().get::<Petition>(sender).unwrap();
            assert_eq!(
                petition.delivered_to,
                Some(top),
                "the petition of the {who} did not reach the top of the realm"
            );
            assert_eq!(petition.stamps, stamps, "stamps on the petition of the {who}");
        };
        check(fisher, "fisher", island, 1);
        check(county, "county", kingdom, 2);
        check(miller, "miller", kingdom, 4);
    }

    #[test]
    fn every_soldier_below_a_lord_is_counted() {
        let mut app = App::new();
        app.add_systems(Update, count_armies);
        let world = app.world_mut();
        let king = world.spawn(Army::default()).id();
        let duke = world.spawn((Army::default(), Soldier, ChildOf(king))).id();
        let count = world.spawn((Army::default(), ChildOf(duke))).id();
        world.spawn((Soldier, ChildOf(king)));
        world.spawn((Soldier, ChildOf(duke)));
        world.spawn(ChildOf(count)); // a peaceful farmer
        world.spawn((Soldier, ChildOf(count)));
        world.spawn((Soldier, ChildOf(count)));
        let hermit = world.spawn((Army::default(), Soldier)).id();
        app.update();

        let army = |lord: Entity| app.world().get::<Army>(lord).unwrap().0;
        assert_eq!(army(count), 2, "soldiers below the count");
        assert_eq!(army(duke), 3, "soldiers below the duke (he is not below himself)");
        assert_eq!(army(king), 5, "soldiers below the king, at any depth");
        assert_eq!(army(hermit), 0, "nobody is below the hermit");
    }
}
