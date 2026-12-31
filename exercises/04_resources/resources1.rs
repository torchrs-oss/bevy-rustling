//! resources1 -- "Opening the Vault"
//!
//! Welcome to the First Bank of Bevy. Some data belongs to no particular
//! entity: there is exactly one vault. Bevy calls such data a `Resource`:
//!
//! * `#[derive(Resource)]` turns a type into a resource.
//! * `app.insert_resource(value)` puts it in the world.
//! * `Res<T>` is a system parameter that reads it, `ResMut<T>` changes it:
//!
//! ```ignore
//! fn heist(mut vault: ResMut<Vault>) { vault.gold = 0; }
//! ```
//!
//! A system asking for a resource that was never inserted is an error, and by
//! default that error stops the program.
//!
//! Your mission: open the bank with 100 gold, and make every frame's deposit
//! add 50 gold to the vault.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

#[derive(Resource)]
struct Vault {
    gold: u32,
}

// TODO: each run of this system should add 50 gold to the vault.
fn deposit(vault: Res<Vault>) {}

fn build_bank(app: &mut App) {
    // TODO: the bank needs its one and only `Vault`, holding 100 gold.
    app.add_systems(Update, deposit);
}

fn main() {
    let mut app = App::new();
    build_bank(&mut app);
    app.update();
    println!("The vault holds {} gold.", app.world().resource::<Vault>().gold);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bank_opens_with_gold_and_takes_deposits() {
        let mut app = App::new();
        build_bank(&mut app);
        assert!(
            app.world().contains_resource::<Vault>(),
            "the bank has no Vault resource"
        );
        app.update();
        let gold = app.world().resource::<Vault>().gold;
        assert_eq!(gold, 150, "100 to start with, plus one deposit of 50");
        app.update();
        let gold = app.world().resource::<Vault>().gold;
        assert_eq!(gold, 200, "each frame should deposit another 50");
    }

    #[test]
    fn deposits_add_to_whatever_is_there() {
        let mut app = App::new();
        app.insert_resource(Vault { gold: 7 })
            .add_systems(Update, deposit);
        app.update();
        let gold = app.world().resource::<Vault>().gold;
        assert_eq!(gold, 57, "a deposit adds 50 to the existing gold");
    }
}
