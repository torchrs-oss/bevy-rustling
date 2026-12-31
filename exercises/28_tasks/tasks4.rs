//! tasks4 -- "The Telephone"
//!
//! The bakery got a telephone! Somebody has to sit by it, and it must not be
//! the game loop: waiting for a ring would stop everything else. So far the
//! "clerk" is the main thread itself, and it only takes one call per frame.
//!
//! Work that never really ends (a phone, a socket, a sensor) suits a thread of
//! its own. It talks to the ECS through a channel:
//!
//! ```ignore
//! let (sender, receiver) = std::sync::mpsc::channel::<u32>();
//! std::thread::spawn(move || sender.send(7));   // the other thread
//! // ...later, in a system, take everything that has arrived without waiting:
//! for number in receiver.try_iter() { /* turn it into a message */ }
//! ```
//!
//! A std `Receiver` cannot be shared between threads on its own, so it sits in
//! a `Mutex` to be a resource. Messages then carry the news to any system that
//! cares.
//!
//! Your mission: give the caller a thread of its own, and pin every call that
//! has arrived to the board in the same frame.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/async_tasks/external_source_external_thread.rs

use bevy::prelude::*;
use std::sync::{
    mpsc::{channel, Receiver, Sender},
    Mutex,
};

/// The receiving end of the telephone.
#[derive(Resource)]
struct PhoneLine(Mutex<Receiver<String>>);

/// A customer's order, fresh off the phone.
#[derive(Message)]
struct PhoneOrder(String);

/// The orders pinned up for the baker.
#[derive(Resource, Default)]
struct Board(Vec<String>);

/// Connects a caller to the bakery. `caller` talks whenever it likes, for as
/// long as it likes.
fn open_phone_line(caller: impl FnOnce(Sender<String>) + Send + 'static) -> PhoneLine {
    let (sender, receiver) = channel();
    // TODO: the caller may talk for ages. It needs a thread of its own.
    caller(sender);
    PhoneLine(Mutex::new(receiver))
}

fn answer_phone(line: Res<PhoneLine>, mut orders: MessageWriter<PhoneOrder>) {
    let receiver = line.0.lock().unwrap();
    // TODO: take every call that has arrived, still without waiting for more.
    if let Ok(call) = receiver.try_recv() {
        orders.write(PhoneOrder(call));
    }
}

fn pin_orders(mut orders: MessageReader<PhoneOrder>, mut board: ResMut<Board>) {
    board.0.extend(orders.read().map(|order| order.0.clone()));
}

fn phone_desk(app: &mut App) {
    app.add_message::<PhoneOrder>()
        .init_resource::<Board>()
        .add_systems(Update, (answer_phone, pin_orders).chain());
}

fn main() {
    let line = open_phone_line(|phone| {
        let _ = phone.send("two baguettes".to_string());
    });
    let mut app = App::new();
    app.add_plugins(phone_desk).insert_resource(line);
    while app.world().resource::<Board>().0.is_empty() {
        app.update();
        std::thread::yield_now();
    }
    println!("On the board: {:?}", app.world().resource::<Board>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::RecvTimeoutError;
    use std::time::Duration;

    /// Runs `scene` on a side thread, so that a frozen bakery fails the test
    /// instead of hanging it.
    fn or_frozen(what: &str, scene: impl FnOnce() + Send + 'static) {
        let (done, finished) = channel();
        std::thread::spawn(move || {
            scene();
            let _ = done.send(());
        });
        match finished.recv_timeout(Duration::from_secs(5)) {
            Ok(()) => {}
            Err(RecvTimeoutError::Timeout) => panic!("the bakery froze: {what}"),
            Err(RecvTimeoutError::Disconnected) => panic!("see the panic message above"),
        }
    }

    fn board(app: &App) -> Vec<String> {
        app.world().resource::<Board>().0.clone()
    }

    #[test]
    fn a_silent_line_stops_nothing() {
        or_frozen("something waited for the phone to ring", || {
            // This caller stays on the line without saying a word.
            let (_hang_up, silence) = channel::<()>();
            let line = open_phone_line(move |_phone| {
                let _ = silence.recv();
            });
            let mut app = App::new();
            app.add_plugins(phone_desk).insert_resource(line);
            app.update();
            app.update();
            assert!(board(&app).is_empty(), "nobody has ordered anything");
        });
    }

    #[test]
    fn every_waiting_call_reaches_the_board_at_once() {
        or_frozen("`open_phone_line` must not wait for the caller", || {
            let (speak, cue) = channel::<()>();
            let (spoke, all_said) = channel::<()>();
            let line = open_phone_line(move |phone| {
                let _ = cue.recv();
                for order in ["rye", "bagels", "a cake"] {
                    let _ = phone.send(order.to_string());
                }
                let _ = spoke.send(());
            });
            let mut app = App::new();
            app.add_plugins(phone_desk).insert_resource(line);
            app.update();
            assert!(board(&app).is_empty(), "the caller has not spoken yet");

            speak
                .send(())
                .expect("the caller should still be on the line");
            all_said.recv().expect("the caller should finish speaking");
            app.update();
            assert_eq!(
                board(&app),
                ["rye", "bagels", "a cake"],
                "all three calls had arrived, so all three belong on the board this frame"
            );
            assert_eq!(
                app.world().resource::<Messages<PhoneOrder>>().len(),
                3,
                "each call should become a `PhoneOrder` message, for any system that cares"
            );
            app.update();
            assert_eq!(
                board(&app).len(),
                3,
                "each call should be pinned exactly once"
            );
        });
    }
}
