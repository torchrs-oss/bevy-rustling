//! relationships6 -- "Not My Children!"
//!
//! The Baroness has raised a warband, and the herald proudly announced all of
//! them as her *children*. She is not amused: they are her sworn vassals.
//!
//! `children![...]` always builds `ChildOf` links. For any other relationship,
//! `related!` does the same job. It takes the *target* component (the one that
//! holds the list) and then the entities to spawn:
//!
//! ```ignore
//! commands.spawn((
//!     Name::new("Black Pearl"),
//!     related!(Passengers[
//!         Name::new("Jack"),
//!         (Name::new("Polly"), Parrot),
//!     ]),
//! ));
//! ```
//!
//! Each listed entity is spawned with the matching source component, here
//! `Aboard(pearl)`. It nests, just like `children!`. In fact `children![..]` is
//! short for `related!(Children[..])`. When you already have an entity and want to
//! add to it, there is `commands.entity(e).with_related::<Aboard>(bundle)`, which
//! names the *source* component instead.
//!
//! Your mission: correct the herald. The Baroness has two knights sworn to her,
//! and Dame Isolde in turn has a squire. The Baroness's falcon really does belong
//! to her household, so it stays a child.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/prelude/macro.related.html

use bevy::prelude::*;

#[derive(Component)]
#[relationship(relationship_target = Vassals)]
struct SwornTo(Entity);

#[derive(Component)]
#[relationship_target(relationship = SwornTo)]
struct Vassals(Vec<Entity>);

fn raise_warband(mut commands: Commands) {
    // One entity can be the target of several relationships at the same time.
    commands.spawn((
        Name::new("Baroness"),
        children![Name::new("Falcon")],
        related!(Vassals[
            Name::new("Sir Osric"),
            (Name::new("Dame Isolde"), related!(Vassals[Name::new("Squire Pip")])),
        ]),
    ));
}

fn announce(lieges: Query<(&Name, &Vassals)>, names: Query<&Name>) {
    for (liege, vassals) in &lieges {
        for vassal in names.iter_many(vassals.iter()).flatten() {
            println!("{vassal} serves {liege}");
        }
    }
}

fn main() {
    App::new()
        .add_systems(Startup, raise_warband)
        .add_systems(Update, announce)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// For the entity called `name`: (the name of its liege, the name of its parent).
    fn links(app: &mut App, name: &str) -> (Option<String>, Option<String>) {
        let world = app.world_mut();
        let mut query = world.query::<(&Name, Option<&SwornTo>, Option<&ChildOf>)>();
        let mut found = query.iter(world).filter(|(n, ..)| n.as_str() == name);
        let (_, sworn_to, child_of) =
            found.next().unwrap_or_else(|| panic!("`{name}` was never spawned"));
        assert!(found.next().is_none(), "there should be only one `{name}`");
        let name_of = |entity: Entity| world.get::<Name>(entity).unwrap().to_string();
        (
            sworn_to.map(|sworn_to| name_of(sworn_to.0)),
            child_of.map(|child_of| name_of(child_of.parent())),
        )
    }

    fn warband() -> App {
        let mut app = App::new();
        app.add_systems(Startup, raise_warband);
        app.update();
        app
    }

    #[test]
    fn the_warband_is_sworn_and_not_adopted() {
        let mut app = warband();
        for (vassal, liege) in [
            ("Sir Osric", "Baroness"),
            ("Dame Isolde", "Baroness"),
            ("Squire Pip", "Dame Isolde"),
        ] {
            let (sworn_to, child_of) = links(&mut app, vassal);
            assert_eq!(child_of, None, "{vassal} is nobody's child");
            assert_eq!(sworn_to.as_deref(), Some(liege), "the liege of {vassal}");
        }
        assert_eq!(links(&mut app, "Baroness"), (None, None), "she serves nobody");
    }

    #[test]
    fn the_falcon_stays_in_the_household() {
        let mut app = warband();
        let (sworn_to, child_of) = links(&mut app, "Falcon");
        assert_eq!(child_of.as_deref(), Some("Baroness"), "the falcon's household");
        assert_eq!(sworn_to, None, "a falcon swears no oaths");
    }
}
