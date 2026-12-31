//! conflicts4 -- "Blades Crossed"
//!
//! The blades lock! Whoever has more stamina (the attacker wins a tie) gains 1,
//! and the other loses 2. To decide, the system must hold *both* fencers at once.
//!
//! This time it is the Rust compiler that objects: each `get_mut` borrows the
//! whole query mutably until you are done with the result. A query can instead
//! hand out several entities in one go, after checking that they are different:
//!
//! ```ignore
//! if let Ok([mut a, mut b]) = query.get_many_mut([first, second]) {
//!     // `a` and `b` are both usable here
//! }
//! ```
//!
//! It returns an `Err` if an entity doesn't match the query, or if the same
//! entity is listed twice. A fencer cannot cross blades with themselves: then
//! (or if someone has left the hall) nothing should happen.
//!
//! Your mission: borrow both fencers at the same time.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/struct.Query.html#method.get_many_mut

use bevy::prelude::*;

#[derive(Component)]
struct Stamina(u32);

/// Who is crossing blades with whom.
#[derive(Resource)]
struct Clash {
    attacker: Entity,
    defender: Entity,
}

// TODO: fetch both fencers in a single call, so that both can be changed.
fn cross_blades(clash: Res<Clash>, mut fencers: Query<&mut Stamina>) {
    let Ok(mut attacker) = fencers.get_mut(clash.attacker) else {
        return;
    };
    let Ok(mut defender) = fencers.get_mut(clash.defender) else {
        return;
    };

    if attacker.0 >= defender.0 {
        attacker.0 += 1;
        defender.0 = defender.0.saturating_sub(2);
    } else {
        defender.0 += 1;
        attacker.0 = attacker.0.saturating_sub(2);
    }
}

fn main() {
    let mut app = App::new();
    let attacker = app.world_mut().spawn(Stamina(7)).id();
    let defender = app.world_mut().spawn(Stamina(4)).id();
    app.insert_resource(Clash { attacker, defender })
        .add_systems(Update, cross_blades)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Runs one clash and returns the stamina of the two fencers afterwards.
    fn clash(attacker: u32, defender: u32) -> (u32, u32) {
        let mut app = App::new();
        let a = app.world_mut().spawn(Stamina(attacker)).id();
        let d = app.world_mut().spawn(Stamina(defender)).id();
        app.insert_resource(Clash { attacker: a, defender: d })
            .add_systems(Update, cross_blades);
        app.update();
        let stamina = |e| app.world().get::<Stamina>(e).unwrap().0;
        (stamina(a), stamina(d))
    }

    #[test]
    fn the_stronger_fencer_wins_the_clash() {
        assert_eq!(clash(7, 4), (8, 2), "the stronger attacker should win");
        assert_eq!(clash(3, 9), (1, 10), "the stronger defender should win");
        assert_eq!(clash(5, 5), (6, 3), "the attacker wins a tie");
    }

    #[test]
    fn nobody_can_duel_themselves() {
        let mut app = App::new();
        let lonely = app.world_mut().spawn(Stamina(5)).id();
        app.insert_resource(Clash { attacker: lonely, defender: lonely })
            .add_systems(Update, cross_blades);
        app.update();
        let stamina = app.world().get::<Stamina>(lonely).unwrap().0;
        assert_eq!(stamina, 5, "a clash with yourself should change nothing");
    }
}
