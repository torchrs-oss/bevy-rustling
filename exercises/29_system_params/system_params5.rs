//! system_params5 -- "Pass Me the Planks"
//!
//! Pip's helpers form a line. The first reads the customer's note, the second saws
//! that many planks, the third stacks them. Each hands the result to the next.
//!
//! Systems can return values, and `pipe` feeds one system's output to the next. The
//! receiver takes it as `In<T>`, which must be its *first* parameter:
//!
//! ```ignore
//! fn pick(tree: Res<Tree>) -> u32 { tree.ripe }
//! fn bake(In(apples): In<u32>, mut pies: ResMut<Pies>) { pies.0 += apples / 4; }
//!
//! app.add_systems(Update, pick.pipe(bake));
//! ```
//!
//! The types must match. If they don't, `system.map(|out| ..)` converts the output
//! with a plain closure, and the result can be piped on:
//! `count.map(|n| n * 2).pipe(bake)`. A piped line counts as *one* system, so
//! there is nothing to order: it always runs from left to right.
//!
//! (A schedule takes systems that return `()` or Bevy's `Result<()>`. If the last
//! system in a line returns something else, end with `.map(drop)`.)
//!
//! Your mission: write `saw_planks`, then connect the line in `workshop`. A note
//! that nobody can read counts as an order for 0 planks.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_piping.rs

use bevy::prelude::*;
use std::num::ParseIntError;

/// What the customer wrote.
#[derive(Resource)]
struct Note(String);

/// Planks' worth of wood that we have left.
#[derive(Resource)]
struct Wood(u32);

/// Finished planks.
#[derive(Resource, Default)]
struct Stack(u32);

fn read_note(note: Res<Note>) -> Result<u32, ParseIntError> {
    note.0.trim().parse()
}

/// Takes the number of planks ordered, returns the number of planks sawn.
fn saw_planks(In(ordered): In<u32>, mut wood: ResMut<Wood>) -> u32 {
    // TODO: use up one `Wood` per plank. If there is too little, saw what you can.
    0
}

fn stack_planks(In(planks): In<u32>, mut stack: ResMut<Stack>) {
    stack.0 += planks;
}

fn workshop(app: &mut App) {
    // TODO: the note is read, and then thrown away. Pipe it down the line:
    // read the note, saw the planks, stack them.
    app.add_systems(Update, read_note.map(drop));
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Note("6".into()))
        .insert_resource(Wood(10))
        .init_resource::<Stack>()
        .add_plugins(workshop);
    app.update();
    println!("planks on the stack: {}", app.world().resource::<Stack>().0);
    println!("wood left:           {}", app.world().resource::<Wood>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn sawing_turns_wood_into_planks() {
        let mut world = World::new();
        world.insert_resource(Wood(10));
        let sawn = world.run_system_once_with(saw_planks, 4).unwrap();
        assert_eq!(sawn, 4, "4 planks were ordered, and there was plenty of wood");
        assert_eq!(world.resource::<Wood>().0, 6, "4 planks take 4 wood");

        let sawn = world.run_system_once_with(saw_planks, 9).unwrap();
        assert_eq!(sawn, 6, "there was only wood for 6 more planks");
        assert_eq!(world.resource::<Wood>().0, 0, "all the wood should be used");
    }

    #[test]
    fn the_line_works_in_a_single_frame() {
        let mut app = App::new();
        app.insert_resource(Note("6".into()))
            .insert_resource(Wood(10))
            .init_resource::<Stack>()
            .add_plugins(workshop);
        app.update();
        assert_eq!(app.world().resource::<Stack>().0, 6, "6 planks were ordered");
        assert_eq!(app.world().resource::<Wood>().0, 4, "6 of the 10 wood should be gone");

        app.insert_resource(Note("a few, please".into()));
        app.update();
        assert_eq!(app.world().resource::<Stack>().0, 6, "an unreadable note orders nothing");

        app.insert_resource(Note(" 7 ".into()));
        app.update();
        assert_eq!(app.world().resource::<Stack>().0, 10, "only 4 of the 7 planks were possible");
        assert_eq!(app.world().resource::<Wood>().0, 0, "all the wood should be used");

        // A piped line is one system, named after all the systems in it.
        let mut systems = app.get_schedule(Update).unwrap().systems().unwrap();
        let helpers = ["read_note", "saw_planks", "stack_planks"];
        assert!(
            systems.any(|(_, line)| helpers.iter().all(|h| line.name().contains(h))),
            "`pipe` should join `read_note`, `saw_planks` and `stack_planks` into one system"
        );
    }
}
