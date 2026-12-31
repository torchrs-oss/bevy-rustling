//! tasks5 -- "The Health Inspector's Logbook"
//!
//! The inspector is coming! The bakery writes everything down with `info!`, so
//! the one burnt loaf hides among a thousand fine ones, and "low on flour" is
//! written again every single frame.
//!
//! Bevy logs have five levels, from loudest to quietest:
//!
//! * `error!` -- something is broken
//! * `warn!`  -- suspicious, somebody should look
//! * `info!`  -- normal news
//! * `debug!` -- details for whoever is hunting a bug
//! * `trace!` -- every tiny step
//!
//! `LogPlugin` (part of `DefaultPlugins`) prints `info!` and louder unless you
//! set its `level`. `warn_once!` and its siblings speak only the first time
//! that line of code is reached in the whole program, no matter which system or
//! schedule gets there. That suits systems that run every frame.
//!
//! The inspector's rules:
//!
//! 1. Every new loaf is noted at *debug* level, by name.
//! 2. Then its verdict, by name: over 45 minutes is an *error*, anything else
//!    is *info*.
//! 3. Fewer than 10 scoops of flour is a *warning*, written once per program.
//! 4. The bakery's `LogPlugin` must let debug notes through.
//!
//! Your mission: get the logbook past inspection.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/app/logs.rs

use bevy::app::ScheduleRunnerPlugin;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;

#[derive(Component)]
struct Loaf {
    name: &'static str,
    minutes_baked: u32,
}

/// Scoops of flour left in the sack.
#[derive(Resource)]
struct Flour(u32);

fn inspect_loaves(loaves: Query<&Loaf, Added<Loaf>>) {
    for loaf in &loaves {
        // TODO: follow rules 1 and 2.
        info!("inspecting {}", loaf.name);
        if loaf.minutes_baked > 45 {
            info!("{} is charcoal", loaf.name);
        } else {
            info!("{} passes", loaf.name);
        }
    }
}

fn check_flour(flour: Res<Flour>) {
    if flour.0 < 10 {
        // TODO: follow rule 3.
        info!("low on flour");
    }
}

fn bakery_log() -> LogPlugin {
    // TODO: follow rule 4.
    LogPlugin::default()
}

fn main() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_once()),
        bakery_log(),
    ))
    .insert_resource(Flour(3))
    .add_systems(Update, (inspect_loaves, check_flour));
    app.world_mut().spawn(Loaf {
        name: "brioche",
        minutes_baked: 25,
    });
    app.world_mut().spawn(Loaf {
        name: "focaccia",
        minutes_baked: 70,
    });
    app.run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::SingleThreadedExecutor;
    use bevy::log::tracing::{
        self,
        field::{Field, Visit},
        Event, Subscriber,
    };
    use bevy::log::tracing_subscriber::{
        layer::{Context, SubscriberExt},
        Layer, Registry,
    };
    use std::sync::{Arc, Mutex};

    type Lines = Arc<Mutex<Vec<(Level, String)>>>;

    /// The inspector's notepad: keeps every line this file logs.
    struct Notepad(Lines);

    impl<S: Subscriber> Layer<S> for Notepad {
        fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
            struct Message(String);
            impl Visit for Message {
                fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
                    if field.name() == "message" {
                        self.0 = format!("{value:?}");
                    }
                }
            }
            let mut message = Message(String::new());
            event.record(&mut message);
            if event
                .metadata()
                .target()
                .starts_with(env!("CARGO_CRATE_NAME"))
            {
                let line = (*event.metadata().level(), message.0);
                self.0.lock().unwrap().push(line);
            }
        }
    }

    /// The levels of all lines that mention `word`.
    fn levels(lines: &[(Level, String)], word: &str) -> Vec<Level> {
        let mentions = lines.iter().filter(|(_, text)| text.contains(word));
        mentions.map(|(level, _)| *level).collect()
    }

    // One test does all the logging: a `_once!` line speaks once per program.
    #[test]
    fn the_logbook_passes_inspection() {
        let lines = Lines::default();
        let notepad = Registry::default().with(Notepad(lines.clone()));

        tracing::subscriber::with_default(notepad, || {
            let mut world = World::new();
            world.insert_resource(Flour(50));
            world.spawn(Loaf {
                name: "brioche",
                minutes_baked: 45,
            });
            world.spawn(Loaf {
                name: "focaccia",
                minutes_baked: 46,
            });

            let mut frame = Schedule::default();
            frame.set_executor(SingleThreadedExecutor::new());
            frame.add_systems((inspect_loaves, check_flour));
            frame.run(&mut world);
            assert!(
                levels(&lines.lock().unwrap(), "flour").is_empty(),
                "50 scoops is plenty: nothing to say about flour"
            );

            world.resource_mut::<Flour>().0 = 9;
            for _ in 0..5 {
                frame.run(&mut world);
            }
            // The night shift checks the flour, too, in a schedule of its own.
            let mut night = Schedule::default();
            night.set_executor(SingleThreadedExecutor::new());
            night.add_systems(check_flour);
            night.run(&mut world);
        });

        let lines = lines.lock().unwrap();
        assert_eq!(
            levels(&lines, "brioche"),
            [Level::DEBUG, Level::INFO],
            "a good loaf gets a debug note, then an info verdict. The book says: {lines:?}"
        );
        assert_eq!(
            levels(&lines, "focaccia"),
            [Level::DEBUG, Level::ERROR],
            "a burnt loaf gets a debug note, then an error. The book says: {lines:?}"
        );
        assert_eq!(
            levels(&lines, "flour"),
            [Level::WARN],
            "low flour is one warning in the whole program, not one per frame or per schedule. \
             The book says: {lines:?}"
        );
    }

    #[test]
    fn debug_notes_are_not_filtered_out() {
        // In `tracing`, a chattier level is a greater one: TRACE > DEBUG > INFO.
        let level = bakery_log().level;
        assert!(
            level >= Level::DEBUG,
            "the plugin should let `debug!` through (rule 4), but its level is {level}"
        );
    }
}
