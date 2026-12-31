//! one_shot6 -- "The Service Log"
//!
//! Grand opening tomorrow, one machine for the whole railway station. If a slot is
//! sold out, someone should refill it *some time*. If the fridge is warm, someone
//! should come *today*. If the wiring is on fire, the machine must stop *now*. At
//! the moment it is the other way round: a warm fridge blows up the whole machine,
//! while a fire behind a button is politely ignored.
//!
//! Every `BevyError` has a `Severity`: `Ignore`, `Trace`, `Debug`, `Info`, `Warning`,
//! `Error` or `Panic`, in ascending order. An error is `Panic` unless you say so:
//!
//! ```ignore
//! let fuse = fuses.get(id).with_severity(Severity::Warning)?;
//! ```
//!
//! Errors that nobody handles, from systems, observers and commands alike, end up in
//! the app's *fallback error handler*. The normal one logs an error or panics,
//! depending on the severity. You can install your own, once per app, with
//! `app.set_error_handler(f)`, where `f` is a plain function (not a system):
//!
//! ```ignore
//! fn f(error: BevyError, context: ErrorContext) { .. }   // context: who failed?
//! ```
//!
//! A callback that returns a `Result` can keep it as output: `SystemId<In<Entity>,
//! Result>`. Running it gives a result inside a result: could it run, and if so, did it
//! succeed? A custom command that returns `Result` can pass both on. The convenient
//! `commands.run_system(..)` cannot: it writes any error to the console as a warning,
//! and your handler never hears of it.
//!
//! Your mission: work through the four TODOs.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/error/index.html

use bevy::ecs::error::ErrorContext;
use bevy::ecs::system::SystemId;
use bevy::prelude::*;
use std::sync::{Mutex, PoisonError};

/// What the service team reads. It is a `static` because an error handler is a plain
/// function without access to the world.
static SERVICE_LOG: Mutex<Vec<(Severity, String)>> = Mutex::new(Vec::new());

fn write_log(severity: Severity, message: String) {
    SERVICE_LOG.lock().unwrap_or_else(PoisonError::into_inner).push((severity, message));
}

#[derive(EntityEvent)]
struct Press {
    entity: Entity,
}

#[derive(Component)]
struct OnPress(SystemId<In<Entity>, Result>);

#[derive(Component)]
struct Stock(u32);

/// The number of items in the tray.
#[derive(Resource, Default)]
struct Tray(u32);

/// Degrees Celsius.
#[derive(Resource)]
struct Fridge(i32);

/// Callback: drops one item from the stock of the pressed button.
fn vend(In(button): In<Entity>, mut stocks: Query<&mut Stock>, mut tray: ResMut<Tray>) -> Result {
    let mut stock = stocks.get_mut(button)?;
    // TODO 1: "sold out" is only a `Warning`...
    stock.0 = stock.0.checked_sub(1).context("sold out")?;
    tray.0 += 1;
    Ok(())
}

fn check_fridge(fridge: Res<Fridge>) -> Result {
    if fridge.0 > 8 {
        // TODO 1: ...and "fridge too warm" is an `Error`.
        return Err("fridge too warm".into());
    }
    Ok(())
}

fn press_button(press: On<Press>, callbacks: Query<&OnPress>, mut commands: Commands) {
    let Ok(&OnPress(callback)) = callbacks.get(press.entity) else { return };
    let button = press.entity;
    // TODO 2: this command drops the result on the floor. Let it return a `Result`,
    // and pass on both kinds of failure: the callback could not run, or it ran and
    // returned an error itself.
    commands.queue(move |world: &mut World| {
        let _ = world.run_system_with(callback, button);
    });
}

/// TODO 3: the error handler.
/// - `Panic`: hand the error over to Bevy's own handler `bevy::ecs::error::panic`.
/// - `Warning` and `Error`: `write_log` the severity and the error as text.
/// - Anything less: not worth the paper.
fn service_handler(error: BevyError, context: ErrorContext) {}

fn build_machine() -> App {
    let mut app = App::new();
    // TODO 4: install `service_handler`.
    app.init_resource::<Tray>()
        .insert_resource(Fridge(4))
        .add_systems(Update, check_fridge)
        .add_observer(press_button);
    app
}

fn main() {
    let mut app = build_machine();
    let vend = app.register_system(vend);
    let cola = app.world_mut().spawn((OnPress(vend), Stock(1))).id();
    app.world_mut().trigger(Press { entity: cola });
    app.world_mut().trigger(Press { entity: cola });
    app.insert_resource(Fridge(15));
    app.update();
    println!("Service log: {:#?}", SERVICE_LOG.lock().unwrap());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::error::FallbackErrorHandler;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::sync::MutexGuard;

    /// All tests share the one service log, so they take turns.
    static TURN: Mutex<()> = Mutex::new(());

    fn build() -> (App, MutexGuard<'static, ()>) {
        let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
        take_log();
        (build_machine(), turn)
    }

    fn take_log() -> Vec<(Severity, String)> {
        std::mem::take(&mut *SERVICE_LOG.lock().unwrap_or_else(PoisonError::into_inner))
    }

    #[track_caller]
    fn assert_logged(severity: Severity, message: &str) {
        let log = take_log();
        assert_eq!(log.len(), 1, "expected one log entry, {message:?}, but the log is {log:?}");
        assert_eq!(log[0].0, severity, "{message:?} has the wrong severity");
        assert!(log[0].1.contains(message), "expected {message:?}, but the log is {log:?}");
    }

    fn press(app: &mut App, entity: Entity) {
        app.world_mut().trigger(Press { entity });
        app.world_mut().flush();
    }

    /// A button whose callback always fails with the given severity.
    fn faulty_button(app: &mut App, severity: Severity) -> Entity {
        let callback = app.register_system(move |_: In<Entity>| -> Result {
            Err(BevyError::new(severity, "wiring trouble"))
        });
        app.world_mut().spawn(OnPress(callback)).id()
    }

    #[test]
    fn sold_out_is_a_warning() {
        let (mut app, _turn) = build();
        let vend = app.register_system(vend);
        let cola = app.world_mut().spawn((OnPress(vend), Stock(2))).id();
        press(&mut app, cola);
        press(&mut app, cola);
        assert_eq!(app.world().resource::<Tray>().0, 2, "two in stock, two sold");
        assert!(take_log().is_empty(), "nothing went wrong yet");
        press(&mut app, cola);
        assert_eq!(app.world().resource::<Tray>().0, 2, "there is no third one");
        assert_logged(Severity::Warning, "sold out");
    }

    #[test]
    fn a_warm_fridge_is_an_error() {
        let (mut app, _turn) = build();
        app.update();
        assert!(take_log().is_empty(), "4 degrees are fine");
        app.insert_resource(Fridge(12));
        app.update();
        assert_logged(Severity::Error, "fridge too warm");
    }

    #[test]
    fn small_troubles_are_not_logged() {
        let (mut app, _turn) = build();
        for severity in [Severity::Ignore, Severity::Debug, Severity::Info] {
            let button = faulty_button(&mut app, severity);
            press(&mut app, button);
            let log = take_log();
            assert!(log.is_empty(), "{severity:?} should not be logged, but the log is {log:?}");
        }
        let button = faulty_button(&mut app, Severity::Error);
        press(&mut app, button);
        assert_logged(Severity::Error, "wiring trouble");
    }

    #[test]
    fn a_fire_stops_the_machine() {
        let (mut app, _turn) = build();
        let button = faulty_button(&mut app, Severity::Panic);
        let outcome = catch_unwind(AssertUnwindSafe(|| press(&mut app, button)));
        assert!(outcome.is_err(), "an error of severity `Panic` should stop the machine");
    }

    #[test]
    fn every_error_reaches_the_handler() {
        /// Takes the place of `service_handler`, and signs what it writes.
        fn spy(error: BevyError, _: ErrorContext) {
            write_log(error.severity(), format!("spy: {error}"));
        }
        let (mut app, _turn) = build();
        app.insert_resource(FallbackErrorHandler(spy)).insert_resource(Fridge(12));
        app.update();
        let vend = app.register_system(vend);
        let empty = app.world_mut().spawn((OnPress(vend), Stock(0))).id();
        press(&mut app, empty);
        app.world_mut().unregister_system(vend).unwrap();
        press(&mut app, empty);

        let log = take_log();
        assert!(
            log.len() == 3 && log.iter().all(|(_, text)| text.starts_with("spy: ")),
            "a warm fridge, a sold out slot and a callback that cannot run: each should be \
             returned as an error, and reach the app's error handler (now a spy): {log:?}"
        );
        let severities: Vec<_> = log.iter().map(|(severity, _)| *severity).collect();
        assert_eq!(
            severities,
            [Severity::Error, Severity::Warning, Severity::Panic],
            "the error itself should carry the severity: {log:?}"
        );
    }
}
