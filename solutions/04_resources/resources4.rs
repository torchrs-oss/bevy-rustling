//! resources4 -- "The Night Guard"
//!
//! An `Alarm` resource exists only while an alarm is ringing. Most nights
//! there is none, and the guard's system crashes the whole bank.
//!
//! A resource that may be missing is requested as `Option<Res<T>>`:
//!
//! ```ignore
//! fn peek(secret: Option<Res<Secret>>) {
//!     if let Some(secret) = secret { /* it exists */ }
//! }
//! ```
//!
//! A system can also take a resource away again, using `Commands`:
//! `commands.remove_resource::<T>()`. It happens shortly after the system
//! has run.
//!
//! Your mission: on each round the guard writes one line in the `Logbook`:
//! `"all quiet"`, or `"intruder at the <door>"` if the alarm is ringing.
//! After reporting an alarm, she switches it off by removing the resource.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/struct.Res.html

use bevy::prelude::*;

#[derive(Resource)]
struct Alarm {
    door: &'static str,
}

#[derive(Resource, Default)]
struct Logbook(Vec<String>);

fn guard_round(alarm: Option<Res<Alarm>>, mut log: ResMut<Logbook>, mut commands: Commands) {
    match alarm {
        Some(alarm) => {
            log.0.push(format!("intruder at the {}", alarm.door));
            commands.remove_resource::<Alarm>();
        }
        None => log.0.push("all quiet".to_string()),
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Logbook>()
        .add_systems(Update, guard_round);
    app.update();
    app.insert_resource(Alarm { door: "back door" });
    app.update();
    println!("{:#?}", app.world().resource::<Logbook>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn night() -> App {
        let mut app = App::new();
        app.init_resource::<Logbook>()
            .add_systems(Update, guard_round);
        app
    }

    #[test]
    fn a_quiet_night() {
        let mut app = night();
        app.update();
        app.update();
        let log = &app.world().resource::<Logbook>().0;
        assert_eq!(log, &["all quiet", "all quiet"], "one line per round");
    }

    #[test]
    fn an_alarm_is_reported_once_and_switched_off() {
        let mut app = night();
        app.insert_resource(Alarm { door: "back door" });
        app.update();
        assert!(
            !app.world().contains_resource::<Alarm>(),
            "the guard should switch the alarm off"
        );
        app.update();
        app.insert_resource(Alarm { door: "roof hatch" });
        app.update();
        let log = &app.world().resource::<Logbook>().0;
        assert_eq!(
            log,
            &[
                "intruder at the back door",
                "all quiet",
                "intruder at the roof hatch"
            ],
            "the logbook is wrong"
        );
    }
}
