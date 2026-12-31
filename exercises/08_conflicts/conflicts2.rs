//! conflicts2 -- "Second Wind"
//!
//! The team captain shouts a rallying cry: *every* fencer, the captain included,
//! gains as much stamina as the captain has at that moment. The system needs one
//! query to read the captain and one to write everybody, and those overlap.
//!
//! `Without<Captain>` would silence the panic, but then the captain would miss
//! out of the second query. When two parameters really do overlap, you can put
//! them in a `ParamSet`, which lets you use only one of them at a time:
//!
//! ```ignore
//! fn tally(mut set: ParamSet<(Query<&Gold, With<King>>, Query<&mut Gold>)>) {
//!     let royal = set.p0().iter().count();   // borrow the first, then let go
//!     for mut gold in &mut set.p1() { /* ... */ }
//! }
//! ```
//!
//! `p0()` and `p1()` borrow the whole set, so copy what you need out of one
//! before you ask for the other.
//!
//! Your mission: let the whole team, captain and all, catch its second wind.
//! There are other ways around this clash, but this bout is fought with a
//! `ParamSet`, and the referee checks for one.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/prelude/struct.ParamSet.html

use bevy::prelude::*;

#[derive(Component)]
struct Captain;

#[derive(Component)]
struct Stamina(u32);

// TODO: these two queries overlap on purpose. Put them in a `ParamSet`.
fn second_wind(captain: Query<&Stamina, With<Captain>>, mut team: Query<&mut Stamina>) {
    let Ok(captain) = captain.single() else {
        return;
    };
    let boost = captain.0;
    for mut stamina in &mut team {
        stamina.0 += boost;
    }
}

fn gather_team(mut commands: Commands) {
    commands.spawn((Captain, Stamina(5)));
    commands.spawn(Stamina(1));
}

fn main() {
    App::new()
        .add_systems(Startup, gather_team)
        .add_systems(Update, second_wind)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// The type names of a system's parameters.
    fn params<M>(_system: impl IntoSystem<(), (), M>) -> &'static str {
        std::any::type_name::<M>()
    }

    #[test]
    fn the_queries_share_a_param_set() {
        assert!(
            params(second_wind).contains("ParamSet<"),
            "put the two overlapping queries in one `ParamSet` parameter"
        );
    }

    #[test]
    fn everyone_gains_the_captains_stamina() {
        let mut app = App::new();
        app.add_systems(Update, second_wind);
        let world = app.world_mut();
        let rookie = world.spawn(Stamina(1)).id();
        let captain = world.spawn((Captain, Stamina(5))).id();
        let veteran = world.spawn(Stamina(8)).id();
        app.update();

        let stamina = |e| app.world().get::<Stamina>(e).unwrap().0;
        assert_eq!(stamina(captain), 10, "the captain is part of the team too");
        assert_eq!(stamina(rookie), 6, "the rookie should gain the captain's 5");
        assert_eq!(stamina(veteran), 13, "the veteran should gain the captain's 5");
    }
}
