//! one_shot4 -- "Buttons with a Mind of Their Own"
//!
//! The machine has one big function that knows every button by name. The owner has
//! just glued on a new "Lucky Dip" button. Nothing happens when you press it, of
//! course: nobody told the big function.
//!
//! A `SystemId` is plain data, so it can be stored in a component. Then every entity
//! carries its own behaviour, and the code that runs it needs to know nothing about
//! it. That is a *callback*:
//!
//! ```ignore
//! #[derive(Component)]
//! struct OnPress(SystemId<In<Entity>>);   // our own component, not Bevy's
//! ```
//!
//! The input here is the button that was pressed. That way one registered system can
//! serve many buttons and look up on each what it needs, like `Sells` below.
//!
//! Your mission: give each button an `OnPress`, and turn `press_button` into three
//! lines that work for any button, even those that have not been invented yet.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/callbacks.rs

use bevy::ecs::system::SystemId;
use bevy::prelude::*;

/// Somebody pressed the button `entity`.
#[derive(EntityEvent)]
struct Press {
    entity: Entity,
}

/// The callback of a button. Its input is the button itself.
#[derive(Component, Clone, Copy)]
struct OnPress(SystemId<In<Entity>>);

#[derive(Component)]
struct Sells(&'static str);

#[derive(Resource, Default)]
struct Tray(Vec<&'static str>);

/// Callback: drops whatever the pressed button sells.
fn sell(In(button): In<Entity>, goods: Query<&Sells>, mut tray: ResMut<Tray>) {
    if let Ok(item) = goods.get(button) {
        tray.0.push(item.0);
    }
}

/// Callback: opens the flap, and everything falls into your hands.
fn open_flap(In(_button): In<Entity>, mut tray: ResMut<Tray>) {
    tray.0.clear();
}

fn install_buttons(mut commands: Commands) {
    // TODO: register `sell` and `open_flap` once each, and give every button its
    // `OnPress`.
    commands.spawn((Name::new("Cola"), Sells("cola")));
    commands.spawn((Name::new("Water"), Sells("water")));
    commands.spawn(Name::new("Flap"));
}

// TODO: forget about names. Run the callback of the pressed button, with the button
// as input. A button without a callback does nothing.
fn press_button(press: On<Press>, names: Query<&Name>, mut tray: ResMut<Tray>) {
    match names.get(press.entity).map(Name::as_str) {
        Ok("Cola") => tray.0.push("cola"),
        Ok("Water") => tray.0.push("water"),
        Ok("Flap") => tray.0.clear(),
        _ => {}
    }
}

fn front_panel(app: &mut App) {
    app.init_resource::<Tray>()
        .add_systems(Startup, install_buttons)
        .add_observer(press_button);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(front_panel);
    app.update();
    let world = app.world_mut();
    let cola = world.query_filtered::<Entity, With<Sells>>().iter(world).next().unwrap();
    world.trigger(Press { entity: cola });
    world.flush();
    println!("In the tray: {:?}", world.resource::<Tray>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemIdMarker;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(front_panel);
        app.update();
        app
    }

    fn button(app: &mut App, name: &str) -> Entity {
        let world = app.world_mut();
        let mut names = world.query::<(Entity, &Name)>();
        let found = names.iter(world).find(|(_, n)| n.as_str() == name);
        found.unwrap_or_else(|| panic!("the {name} button is missing")).0
    }

    fn press(app: &mut App, entity: Entity) {
        app.world_mut().trigger(Press { entity });
        app.world_mut().flush();
    }

    #[test]
    fn the_old_buttons_still_work() {
        let mut app = build();
        for name in ["Water", "Cola", "Water"] {
            let entity = button(&mut app, name);
            press(&mut app, entity);
        }
        assert_eq!(app.world().resource::<Tray>().0, ["water", "cola", "water"]);
        let flap = button(&mut app, "Flap");
        press(&mut app, flap);
        assert!(app.world().resource::<Tray>().0.is_empty(), "the flap should empty the tray");
    }

    #[test]
    fn a_brand_new_button_just_works() {
        let mut app = build();
        let lucky_dip = app.world_mut().register_system(
            |In(button): In<Entity>, mut commands: Commands, mut tray: ResMut<Tray>| {
                tray.0.push("rubber duck");
                commands.entity(button).insert(Name::new("Empty"));
            },
        );
        // It is made from an old Cola button, but only its `OnPress` says what it does.
        let dip = (Name::new("Cola"), Sells("cola"), OnPress(lucky_dip));
        let dip = app.world_mut().spawn(dip).id();
        press(&mut app, dip);
        assert_eq!(
            app.world().resource::<Tray>().0,
            ["rubber duck"],
            "pressing a button should run the system in its `OnPress`, and nothing else"
        );
        assert_eq!(
            app.world().get::<Name>(dip).unwrap().as_str(),
            "Empty",
            "the callback should receive the pressed button as its input"
        );
    }

    #[test]
    fn callbacks_are_shared_and_optional() {
        let mut app = build();
        let sticker = app.world_mut().spawn((Name::new("Cola"), Sells("cola"))).id();
        press(&mut app, sticker);
        assert!(
            app.world().resource::<Tray>().0.is_empty(),
            "a mere sticker that says Cola has no callback and should do nothing"
        );
        let world = app.world_mut();
        let registered = world.query::<&SystemIdMarker>().iter(world).count();
        assert_eq!(registered, 2, "register `sell` and `open_flap` once each, and share the ids");
    }
}
