//! A screen without a window, for the chapter about user interfaces.
//!
//! Layout, picking, widgets and keyboard focus are plain systems. They read the size of the
//! screen from a camera, and the input from messages. Normally the renderer fills in the
//! first, and the operating system sends the second. Here, [`app`] fills in the size, and
//! functions like [`click`] and [`tap`] send the messages. Everything in between is Bevy.

use bevy::camera::{ComputedCameraValues, NormalizedRenderTarget, RenderTargetInfo};
use bevy::ecs::system::RunSystemOnce;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::log::LogPlugin;
use bevy::picking::pointer::{Location, PointerAction, PointerId, PointerInput, PointerLocation};
use bevy::prelude::*;
use bevy::text::TextElement;
use bevy::window::{PrimaryWindow, WindowRef};

/// An app with the default plugins, and a camera that believes it is looking at a screen
/// of this size. The layout is ready after the first `app.update()`.
pub fn app(width: u32, height: u32) -> App {
    let screen =
        RenderTargetInfo { physical_size: UVec2::new(width, height), scale_factor: 1.0 };
    let window = Window { resolution: (width, height).into(), ..default() };
    let window_plugin = WindowPlugin { primary_window: Some(window), ..default() };

    let mut app = App::new();
    // Without the `LogPlugin`, because there can only be one per process, and `cargo test`
    // runs many apps in the same one.
    app.add_plugins(DefaultPlugins.set(window_plugin).disable::<LogPlugin>());
    app.world_mut().spawn((
        Camera2d,
        Camera {
            computed: ComputedCameraValues { target_info: Some(screen), ..default() },
            ..default()
        },
    ));
    app
}

/// Where a node is on the screen, in pixels. (0, 0) is the top left corner.
#[track_caller]
pub fn rect(app: &App, node: Entity) -> Rect {
    let computed = app.world().get::<ComputedNode>(node).expect("this is not a UI node");
    let transform = app.world().get::<UiGlobalTransform>(node).unwrap();
    Rect::from_center_size(transform.translation, computed.size())
}

/// The entity whose component `C` has this value.
#[track_caller]
pub fn find<C: Component + PartialEq>(app: &mut App, wanted: C) -> Entity {
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &C)>();
    let found = query.iter(world).find(|(_, value)| **value == wanted);
    let Some((entity, _)) = found else {
        panic!("a `{}` is missing from the screen", ShortName::of::<C>())
    };
    entity
}

/// The entity with this `Name`.
#[track_caller]
pub fn find_named(app: &mut App, name: &str) -> Entity {
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &Name)>();
    let found = query.iter(world).find(|(_, n)| n.as_str() == name);
    found.unwrap_or_else(|| panic!("there is no `{name}`")).0
}

/// The whole text of the one entity with the component `Root`: its own `Text`, and all the
/// spans that belong to it.
pub fn read_text<Root: Component>(app: &mut App) -> String {
    let read = |root: Single<Entity, With<Root>>, mut reader: TextUiReader| {
        let parts = reader.iter(*root).map(|(_, _, element)| match element {
            TextElement::Text { text, .. } => text.to_string(),
            TextElement::Box(_) => String::new(),
        });
        parts.collect::<String>()
    };
    app.world_mut().run_system_once(read).expect("there should be exactly one text to read")
}

/// Moves the pointer (a finger, if you like) to a spot on the screen.
pub fn move_to(app: &mut App, position: Vec2) {
    let world = app.world_mut();
    let pointer = world.query::<&PointerLocation>().iter(world).next().unwrap();
    let before = pointer.location().map_or(position, |location| location.position);
    // Bevy only notices that something is being dragged if `delta` is right, too.
    point(app, position, PointerAction::Move { delta: position - before });
}

/// Moves the pointer to a spot, and puts it down there.
pub fn press(app: &mut App, position: Vec2) {
    move_to(app, position);
    point(app, position, PointerAction::Press(PointerButton::Primary));
}

/// Lifts the pointer.
pub fn release(app: &mut App, position: Vec2) {
    point(app, position, PointerAction::Release(PointerButton::Primary));
}

/// A complete click: [`press`] and [`release`] in the same spot.
pub fn click(app: &mut App, position: Vec2) {
    press(app, position);
    release(app, position);
}

/// Presses and releases a key.
pub fn tap(app: &mut App, key_code: KeyCode) {
    let window = window(app);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Dead(None),
            state,
            text: None,
            repeat: false,
            window,
        });
    }
    app.update();
}

fn window(app: &mut App) -> Entity {
    let world = app.world_mut();
    world.query_filtered::<Entity, With<PrimaryWindow>>().single(world).unwrap()
}

/// Sends one message about the pointer, and runs a frame.
fn point(app: &mut App, position: Vec2, action: PointerAction) {
    let window = WindowRef::Primary.normalize(Some(window(app))).unwrap();
    let location = Location { target: NormalizedRenderTarget::Window(window), position };
    app.world_mut().write_message(PointerInput::new(PointerId::Mouse, location, action));
    app.update();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, PartialEq)]
    struct Number(u32);

    #[derive(Resource, Default)]
    struct Log(Vec<&'static str>);

    /// A 400 x 200 screen, with a node in the right half of it.
    fn half_screen() -> (App, Entity) {
        let mut app = app(400, 200);
        app.init_resource::<Log>();
        let node = Node { width: percent(50), height: percent(100), left: percent(50), ..default() };
        let node = app.world_mut().spawn((Number(7), Name::new("half"), node)).id();
        app.update();
        (app, node)
    }

    #[test]
    fn nodes_are_measured_and_found() {
        let (mut app, node) = half_screen();
        assert_eq!(rect(&app, node), Rect::new(200., 0., 400., 200.));
        assert_eq!(find(&mut app, Number(7)), node);
        assert_eq!(find_named(&mut app, "half"), node);
    }

    #[test]
    #[should_panic(expected = "a `Number` is missing")]
    fn find_names_the_missing_component() {
        find(&mut half_screen().0, Number(8));
    }

    #[test]
    fn the_pointer_hits_what_is_under_it() {
        let (mut app, node) = half_screen();
        app.world_mut()
            .entity_mut(node)
            .observe(|_: On<PointerPress>, mut log: ResMut<Log>| log.0.push("press"))
            .observe(|_: On<PointerDrag>, mut log: ResMut<Log>| log.0.push("drag"))
            .observe(|_: On<PointerClick>, mut log: ResMut<Log>| log.0.push("click"));
        click(&mut app, Vec2::new(100., 100.));
        assert!(app.world().resource::<Log>().0.is_empty(), "there is nothing on the left");
        press(&mut app, Vec2::new(300., 100.));
        move_to(&mut app, Vec2::new(320., 100.));
        release(&mut app, Vec2::new(320., 100.));
        assert_eq!(app.world().resource::<Log>().0, ["press", "drag", "click"]);
    }

    #[test]
    fn a_tap_is_a_press_and_a_release() {
        let (mut app, _) = half_screen();
        app.add_systems(Update, |mut keys: MessageReader<KeyboardInput>, mut log: ResMut<Log>| {
            for key in keys.read().filter(|key| key.key_code == KeyCode::Tab) {
                log.0.push(if key.state.is_pressed() { "down" } else { "up" });
            }
        });
        tap(&mut app, KeyCode::Tab);
        assert_eq!(app.world().resource::<Log>().0, ["down", "up"]);
    }

    #[test]
    fn text_is_read_with_its_spans() {
        let (mut app, _) = half_screen();
        app.world_mut().spawn((Number(1), Text::new("a"), children![TextSpan::new("b")]));
        let half = find(&mut app, Number(7));
        app.world_mut().despawn(half);
        app.update();
        assert_eq!(read_text::<Number>(&mut app), "ab");
    }
}
