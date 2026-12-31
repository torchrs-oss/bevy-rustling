//! world_access4 -- "The Understudies"
//!
//! An actor has fallen ill! You send in an understudy, then immediately reprint the
//! programme with the number of understudies playing. Reprinting looks at the world
//! after the change, so the system is exclusive. But illness is reported by message,
//! and a `MessageReader` is a system parameter: how do you get one from a `&mut World`?
//!
//! With `SystemState`. It holds whatever a system would keep for its parameters:
//!
//!     fn audit(world: &mut World, state: &mut SystemState<(Query<&Coin>, Commands)>) -> Result {
//!         let (coins, mut commands) = state.get_mut(world)?;  // borrow the parameters
//!         commands.spawn(Receipt(coins.iter().count()));      // use them
//!         state.apply(world);                                 // carry out the commands
//!         Ok(())                                              // `world` is free again
//!     }
//!
//! Two things that Bevy does for ordinary systems are now up to you:
//!
//! * **Apply.** Commands from a `SystemState` go nowhere until you call `apply`.
//! * **Remember.** The state is the memory: which messages were read, what `Changed`
//!   has already seen. A state made with `SystemState::new(world)` remembers nothing.
//!   Taken as a `&mut SystemState<..>` parameter, as above, Bevy keeps it between runs.
//!
//! Your mission: `send_understudies` gets both wrong. No understudy ever arrives, and
//! once they do, you will find that every illness is reported twice. (Others read the
//! reports too, so do not take the messages away.)
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.SystemState.html

use bevy::ecs::system::SystemState;
use bevy::prelude::*;

#[derive(Message)]
struct FellIll {
    role: &'static str,
}

#[derive(Component)]
struct Understudy {
    role: &'static str,
}

/// The printed programme: how many understudies are playing tonight?
#[derive(Resource, Default)]
struct Programme {
    understudies: usize,
}

// TODO: a state created here forgets which messages it has read. Let Bevy keep it.
fn send_understudies(world: &mut World) -> Result {
    let mut state: SystemState<(MessageReader<FellIll>, Commands)> = SystemState::new(world);
    let (mut reports, mut commands) = state.get_mut(world)?;
    for report in reports.read() {
        commands.spawn(Understudy { role: report.role });
    }
    // TODO: the understudies have been ordered, but nobody carries out the order.

    // Reprint the programme.
    let understudies = world.query::<&Understudy>().iter(world).count();
    world.resource_mut::<Programme>().understudies = understudies;
    Ok(())
}

fn main() {
    let mut app = App::new();
    app.add_message::<FellIll>()
        .init_resource::<Programme>()
        .add_systems(Startup, |mut reports: MessageWriter<FellIll>| {
            reports.write(FellIll { role: "Hamlet" });
        })
        .add_systems(Update, send_understudies);
    for night in 1..=3 {
        app.update();
        let programme = app.world().resource::<Programme>();
        println!("Night {night}: {} understudies", programme.understudies);
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::System;

    /// Who falls ill in the next frame?
    #[derive(Resource, Default)]
    struct Flu(Vec<&'static str>);

    fn spread_flu(mut flu: ResMut<Flu>, mut reports: MessageWriter<FellIll>) {
        for role in flu.0.drain(..) {
            reports.write(FellIll { role });
        }
    }

    fn theatre() -> App {
        let mut app = App::new();
        app.add_message::<FellIll>()
            .init_resource::<Programme>()
            .init_resource::<Flu>()
            .add_systems(PreUpdate, spread_flu)
            .add_systems(Update, send_understudies);
        app
    }

    fn playing(app: &mut App) -> Vec<&'static str> {
        let world = app.world_mut();
        let mut query = world.query::<&Understudy>();
        let mut roles: Vec<_> = query.iter(world).map(|u| u.role).collect();
        roles.sort();
        roles
    }

    #[test]
    fn understudies_arrive_before_the_programme_is_printed() {
        let mut app = theatre();
        app.world_mut().resource_mut::<Flu>().0 = vec!["Hamlet", "Ophelia"];
        app.update();
        assert_eq!(
            playing(&mut app),
            ["Hamlet", "Ophelia"],
            "two actors fell ill, so two understudies should be on stage: \
             were the state's commands applied?"
        );
        assert_eq!(
            app.world().resource::<Programme>().understudies,
            2,
            "the programme should already count the understudies sent in this frame"
        );
        let reports = app.world().resource::<Messages<FellIll>>().len();
        assert_eq!(reports, 2, "read the reports, but leave them there for other readers");
        let mut system = IntoSystem::<(), (), _>::into_system(send_understudies);
        let access = system.initialize(app.world_mut());
        assert!(access.is_exclusive(), "count after `apply`, with `&mut World`: do not guess");
    }

    #[test]
    fn every_report_is_handled_once() {
        let mut app = theatre();
        app.world_mut().resource_mut::<Flu>().0 = vec!["Hamlet"];
        app.update();
        app.update();
        app.update();
        assert_eq!(
            playing(&mut app),
            ["Hamlet"],
            "Hamlet fell ill once and needs exactly one understudy: \
             does the MessageReader remember what it has read?"
        );

        app.world_mut().resource_mut::<Flu>().0 = vec!["Yorick", "Hamlet"];
        app.update();
        app.update();
        assert_eq!(
            playing(&mut app),
            ["Hamlet", "Hamlet", "Yorick"],
            "each later report should be handled once, too, even if the role fell ill before"
        );
        assert_eq!(app.world().resource::<Programme>().understudies, 3);
    }
}
