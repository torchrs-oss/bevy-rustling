//! system_params6 -- "Lamp Out, Vise Empty"
//!
//! To repair something, Pip needs a lit lamp *and* one item clamped in the vise.
//! `Workbench` bundles the two. A derived parameter is only as good as its fields:
//! if one of them cannot be fetched, neither can the whole. What happens then
//! depends on the field:
//!
//! * a missing `Res` is an *error*, and by default the app panics;
//! * a `Single` without its one match *skips* the system, silently.
//!
//! You can overrule that by wrapping any parameter, including your own `P`:
//!
//! | parameter                               | if `P` cannot be fetched      |
//! |-----------------------------------------|-------------------------------|
//! | `If<P>`                                 | always skips, never panics    |
//! | `Option<P>`                             | the system runs, with `None`  |
//! | `Result<P, SystemParamValidationError>` | the system runs, with the why |
//!
//! `If` is a tuple struct, so you can unpack it on the spot: `If(x): If<P>`. The
//! error in the last row has a `message`. You can choose its text per field, with
//! `#[system_param(validation_message = "..")]` on that field.
//!
//! (`Option<P>` with an early `return` also skips the work. That is fine, but `If<P>`
//! says so right in the signature.)
//!
//! Your mission: give every system below the wrapper that fits its description.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/fallible_params.rs

use bevy::ecs::system::{SystemParam, SystemParamValidationError};
use bevy::prelude::*;

/// Exists only while the lamp is lit.
#[derive(Resource)]
struct LampLight;

/// The item in the vise.
#[derive(Component)]
struct Clamped;

#[derive(Component)]
struct Cracks(u32);

/// One line for every frame.
#[derive(Resource, Default)]
struct Diary(Vec<&'static str>);

/// The sign on the workshop door.
#[derive(Resource, Default)]
struct DoorSign(String);

#[derive(SystemParam)]
struct Workbench<'w, 's> {
    // TODO: if this is missing, the message should be "the lamp is out".
    lamp: Res<'w, LampLight>,
    #[system_param(validation_message = "the vise is empty")]
    item: Single<'w, 's, &'static mut Cracks, With<Clamped>>,
}

/// Mends one crack per frame. Does nothing while the workbench is not usable.
// TODO: without a lamp this panics. It should be skipped instead.
fn repair(mut bench: Workbench) {
    bench.item.0 = bench.item.0.saturating_sub(1);
}

/// Notes "busy" or "idle" every single frame.
// TODO: write "idle" whenever the workbench is not usable.
fn write_diary(bench: Workbench, mut diary: ResMut<Diary>) {
    diary.0.push("busy");
}

/// Tells the customers "open", or else the reason why Pip cannot work.
// TODO: if the workbench is not usable, show the error's `message`.
fn update_sign(bench: Workbench, mut sign: ResMut<DoorSign>) {
    sign.0 = "open".to_string();
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Diary>()
        .init_resource::<DoorSign>()
        .add_systems(Update, (repair, write_diary, update_sign));
    app.world_mut().spawn((Clamped, Cracks(3)));
    app.update();
    println!("The sign says: {}", app.world().resource::<DoorSign>().0);
    app.insert_resource(LampLight);
    app.update();
    println!("The sign says: {}", app.world().resource::<DoorSign>().0);
    println!("The diary: {:?}", app.world().resource::<Diary>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::{RunSystemOnce, SystemParamFunction};

    #[test]
    fn repairs_wait_for_lamp_and_vise() {
        let mut app = App::new();
        app.add_systems(Update, repair);
        let vase = app.world_mut().spawn((Clamped, Cracks(5))).id();
        app.update();
        assert_eq!(app.world().get::<Cracks>(vase).unwrap().0, 5, "it is dark, don't work");

        app.insert_resource(LampLight);
        app.update();
        assert_eq!(app.world().get::<Cracks>(vase).unwrap().0, 4, "mend one crack per frame");

        app.world_mut().entity_mut(vase).remove::<Clamped>();
        app.update();
        assert_eq!(app.world().get::<Cracks>(vase).unwrap().0, 4, "the vase is not clamped");
    }

    #[test]
    fn the_diary_has_no_gaps() {
        let mut app = App::new();
        app.init_resource::<Diary>().add_systems(Update, write_diary);
        app.insert_resource(LampLight);
        app.update();
        app.world_mut().spawn((Clamped, Cracks(1)));
        app.update();
        app.world_mut().remove_resource::<LampLight>();
        app.update();
        assert_eq!(
            app.world().resource::<Diary>().0,
            ["idle", "busy", "idle"],
            "frame 1: no item, frame 2: all fine, frame 3: no lamp"
        );
    }

    #[test]
    fn the_sign_gives_the_reason() {
        let mut app = App::new();
        app.init_resource::<DoorSign>().add_systems(Update, update_sign);
        app.insert_resource(LampLight);
        app.update();
        assert_eq!(app.world().resource::<DoorSign>().0, "the vise is empty");

        app.world_mut().spawn((Clamped, Cracks(1)));
        app.update();
        assert_eq!(app.world().resource::<DoorSign>().0, "open");

        app.world_mut().remove_resource::<LampLight>();
        app.update();
        assert_eq!(app.world().resource::<DoorSign>().0, "the lamp is out");
    }

    #[test]
    fn the_reason_comes_from_the_workbench() {
        fn reason(bench: Result<Workbench, SystemParamValidationError>) -> String {
            bench.err().map(|why| why.message.to_string()).unwrap_or_default()
        }
        let mut world = World::new();
        world.spawn((Clamped, Cracks(1)));
        let message = world.run_system_once(reason).unwrap();
        assert_eq!(message, "the lamp is out", "set the `validation_message` of `lamp`");

        fn params_of<M, F: SystemParamFunction<M>>(_: F) -> &'static str {
            std::any::type_name::<F::Param>()
        }
        assert!(
            params_of(update_sign).contains("SystemParamValidationError"),
            "`update_sign` should take a `Result` and show the error's own `message`"
        );
    }
}
