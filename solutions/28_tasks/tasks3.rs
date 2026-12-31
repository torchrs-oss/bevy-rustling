//! tasks3 -- "Rush Hour"
//!
//! The baker wants a sign that says RUSH when the queue stays long. She already
//! has a system that measures the queue every frame, but her measurements seem
//! to vanish into thin air.
//!
//! A *diagnostic* is a named series of numbers with a short history. FPS is one,
//! and you can make your own. Three parts:
//!
//! ```ignore
//! const HEAT: DiagnosticPath = DiagnosticPath::const_new("oven/heat");
//!
//! // 1. Register it on the app (keeping, say, the last 10 values).
//! app.register_diagnostic(Diagnostic::new(HEAT).with_max_history_length(10));
//! // 2. Measure in a system with a `Diagnostics` parameter.
//! diagnostics.add_measurement(&HEAT, || 230.0);
//! // 3. Read from the `DiagnosticsStore` resource.
//! let average: Option<f64> = store.get(&HEAT).and_then(|d| d.average());
//! ```
//!
//! A measurement for a path nobody registered is silently thrown away. One busy
//! frame should not flip the sign, which is why we read the *average*.
//!
//! Your mission: keep the last 4 measurements of the queue, and light the sign
//! while their average is above 5.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/diagnostics/custom_diagnostic.rs

use bevy::diagnostic::{
    Diagnostic, DiagnosticPath, Diagnostics, DiagnosticsPlugin, DiagnosticsStore,
    RegisterDiagnostic,
};
use bevy::prelude::*;

const QUEUE: DiagnosticPath = DiagnosticPath::const_new("bakery/queue");

/// One per customer waiting.
#[derive(Component)]
struct Customer;

#[derive(Resource, Default)]
struct RushSign(bool);

fn measure_queue(customers: Query<&Customer>, mut diagnostics: Diagnostics) {
    diagnostics.add_measurement(&QUEUE, || customers.iter().count() as f64);
}

fn update_sign(store: Res<DiagnosticsStore>, mut sign: ResMut<RushSign>) {
    if let Some(average) = store.get(&QUEUE).and_then(|queue| queue.average()) {
        sign.0 = average > 5.0;
    }
}

fn queue_board(app: &mut App) {
    app.add_plugins(DiagnosticsPlugin)
        .register_diagnostic(Diagnostic::new(QUEUE).with_max_history_length(4))
        .init_resource::<RushSign>()
        .add_systems(Update, (measure_queue, update_sign).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(queue_board);
    for _ in 0..8 {
        app.world_mut().spawn(Customer);
    }
    app.update();
    println!("RUSH sign lit: {}", app.world().resource::<RushSign>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{diagnostic::DiagnosticMeasurement, ecs::system::RunSystemOnce};
    use std::time::Instant;

    fn bakery_with(customers: usize) -> App {
        let mut app = App::new();
        app.add_plugins(queue_board);
        arrive(&mut app, customers);
        app
    }

    fn arrive(app: &mut App, customers: usize) {
        for _ in 0..customers {
            app.world_mut().spawn(Customer);
        }
    }

    fn sign(app: &App) -> bool {
        app.world().resource::<RushSign>().0
    }

    #[test]
    fn the_queue_is_on_record() {
        let mut app = bakery_with(3);
        app.update();
        let store = app.world().resource::<DiagnosticsStore>();
        let queue = store
            .get(&QUEUE)
            .expect("`QUEUE` was never registered, so its measurements are thrown away");
        assert_eq!(queue.value(), Some(3.0), "three customers are waiting");
    }

    #[test]
    fn only_the_last_four_frames_are_kept() {
        let mut app = bakery_with(2);
        for _ in 0..10 {
            app.update();
        }
        let store = app.world().resource::<DiagnosticsStore>();
        let kept = store.get(&QUEUE).map(|queue| queue.history_len());
        assert_eq!(
            kept,
            Some(4),
            "the history should hold the last 4 measurements"
        );
    }

    #[test]
    fn one_busy_frame_is_not_a_rush() {
        let mut app = bakery_with(2);
        for _ in 0..10 {
            app.update();
        }
        assert!(!sign(&app), "two customers is a quiet morning");

        arrive(&mut app, 10);
        app.update();
        // Last four: 2, 2, 2, 12.
        assert!(
            !sign(&app),
            "the average is 4.5: one crowded frame is not a rush yet"
        );

        app.update();
        // Last four: 2, 2, 12, 12.
        assert!(
            sign(&app),
            "the average of the last 4 frames is 7: light the sign"
        );
    }

    #[test]
    fn the_sign_trusts_the_store() {
        // No customers and no other systems here: only numbers in the store.
        let mut queue = Diagnostic::new(QUEUE);
        for value in [1.0, 20.0, 3.0] {
            queue.add_measurement(DiagnosticMeasurement { time: Instant::now(), value });
        }
        let mut world = World::new();
        world.init_resource::<DiagnosticsStore>();
        world.init_resource::<RushSign>();
        world.resource_mut::<DiagnosticsStore>().add(queue);
        world.run_system_once(update_sign).unwrap();
        assert!(
            world.resource::<RushSign>().0,
            "`update_sign` should read the average (here 8) from the `DiagnosticsStore`"
        );
    }

    #[test]
    fn the_sign_goes_dark_again() {
        let mut app = bakery_with(8);
        app.update();
        assert!(sign(&app), "eight customers: that is a rush");

        let everyone: Vec<Entity> = app
            .world_mut()
            .query_filtered::<Entity, With<Customer>>()
            .iter(app.world())
            .collect();
        for customer in everyone {
            app.world_mut().despawn(customer);
        }
        for _ in 0..4 {
            app.update();
        }
        assert!(!sign(&app), "the shop has been empty for four frames");
    }
}
