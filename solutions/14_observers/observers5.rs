//! observers5 -- "The Torch Keeper's Journal"
//!
//! An old ghost writes down everything that happens to the torches. He has three
//! rules, but he reacts to the wrong moments and his journal is full of nonsense.
//!
//! You do not have to trigger everything yourself. Bevy triggers *lifecycle
//! events* on an entity whenever its components come and go. You name the
//! component you care about, and the target is again in the `entity` field:
//!
//! | observe            | runs when `T`                                            |
//! |--------------------|----------------------------------------------------------|
//! | `On<Add<T>>`       | was added to an entity that did not have it              |
//! | `On<Insert<T>>`    | was added, or its value was replaced by a new insert     |
//! | `On<Discard<T>>`   | is about to lose its value: replaced, removed, despawned |
//! | `On<Remove<T>>`    | is about to leave the entity: removed, or despawned      |
//! | `On<Despawn<T>>`   | is on an entity that is about to be despawned            |
//!
//! Changing a component through `&mut T` triggers none of these.
//!
//! The ghost's rules:
//! 1. Write "lit" when a torch starts burning. Adding fuel to a burning torch
//!    (inserting `Burning` again) is not worth any ink.
//! 2. Write "out" when a torch stops burning, whatever the reason.
//! 3. Write "smashed" when a torch, burning or not, is destroyed (despawned).
//!    A stick that merely stops being a `Torch` was not smashed.
//!
//! Your mission: pick the right lifecycle event for each of the three observers.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/lifecycle/index.html

use bevy::prelude::*;

#[derive(Component)]
struct Torch;

/// A burning torch, with the fuel it has left.
#[derive(Component)]
struct Burning(u32);

#[derive(Resource, Default)]
struct Journal(Vec<&'static str>);

// `Add` ignores refuelling, because the torch already had `Burning`.
fn note_lit(_: On<Add<Burning>>, mut journal: ResMut<Journal>) {
    journal.0.push("lit");
}

// `Remove` covers both `remove::<Burning>()` and a despawn, but not a replacement.
fn note_out(_: On<Remove<Burning>>, mut journal: ResMut<Journal>) {
    journal.0.push("out");
}

// Watch `Torch`, not `Burning`: a cold torch can be smashed too.
fn note_smashed(_: On<Despawn<Torch>>, mut journal: ResMut<Journal>) {
    journal.0.push("smashed");
}

fn ghost(app: &mut App) {
    app.init_resource::<Journal>()
        .add_observer(note_lit)
        .add_observer(note_out)
        .add_observer(note_smashed);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(ghost);
    let world = app.world_mut();
    let torch = world.spawn((Torch, Burning(5))).id();
    world.entity_mut(torch).insert(Burning(9));
    world.despawn(torch);
    println!("The journal says: {:?}", world.resource::<Journal>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(ghost);
        app
    }

    /// Returns what was written since the last time we looked.
    fn new_entries(app: &mut App) -> Vec<&'static str> {
        let mut entries = std::mem::take(&mut app.world_mut().resource_mut::<Journal>().0);
        entries.sort();
        entries
    }

    #[test]
    fn rule_1_lit_once_and_refuelling_is_ignored() {
        let mut app = build();
        let torch = app.world_mut().spawn(Torch).id();
        assert!(new_entries(&mut app).is_empty(), "a cold torch is not worth any ink");

        app.world_mut().entity_mut(torch).insert(Burning(5));
        assert_eq!(new_entries(&mut app), ["lit"], "the torch was lit");

        app.world_mut().entity_mut(torch).insert(Burning(9));
        let entries = new_entries(&mut app);
        assert!(entries.is_empty(), "the torch was only refuelled, but he wrote {entries:?}");
    }

    #[test]
    fn rule_2_out_when_the_flame_is_removed() {
        let mut app = build();
        let torch = app.world_mut().spawn((Torch, Burning(5))).id();
        new_entries(&mut app);

        app.world_mut().entity_mut(torch).remove::<Burning>();
        assert_eq!(
            new_entries(&mut app),
            ["out"],
            "the torch went out, but it is still hanging on the wall"
        );
    }

    #[test]
    fn rule_3_smashed_when_a_torch_is_destroyed() {
        let mut app = build();
        let cold = app.world_mut().spawn(Torch).id();
        app.world_mut().despawn(cold);
        assert_eq!(new_entries(&mut app), ["smashed"], "a cold torch was destroyed");

        let stick = app.world_mut().spawn(Torch).id();
        app.world_mut().entity_mut(stick).remove::<Torch>();
        let entries = new_entries(&mut app);
        assert!(
            entries.is_empty(),
            "the `Torch` component was removed but nothing was destroyed, yet he wrote {entries:?}"
        );

        let burning = app.world_mut().spawn((Torch, Burning(5))).id();
        new_entries(&mut app);
        app.world_mut().despawn(burning);
        assert_eq!(
            new_entries(&mut app),
            ["out", "smashed"],
            "a burning torch was destroyed: it is smashed, and its flame is out"
        );
    }
}
