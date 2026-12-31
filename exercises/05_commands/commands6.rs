//! commands6 -- "No Credit for Golems"
//!
//! A golem costs mana. The wizard has 25, three orders for golems costing 10
//! each, and somehow ends up with all three golems. The guild is furious.
//!
//! The culprit: `Res<Mana>` still shows the old amount after you have ordered a
//! change, because the order has not run yet. So the check must happen when the
//! order runs. You can write your own command for that: any type implementing
//! `Command`. Its `apply` gets the whole `&mut World`, up to date:
//!
//!     struct Ring(u32);
//!     impl Command for Ring {
//!         type Out = ();                        // nothing to report back
//!         fn apply(self, world: &mut World) {
//!             world.resource_mut::<Bell>().0 += self.0;
//!         }
//!     }
//!     commands.queue(Ring(3));
//!
//! Queued commands run one at a time, so each sees what the previous one did.
//! (For one-offs, `commands.queue(|world: &mut World| { .. })` works too.)
//!
//! Your mission: finish the `SummonGolem` command and have the ritual queue one
//! for every order. Only the command may judge the purse: mana can still change
//! between the ritual giving its orders and the orders being carried out.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/system/trait.Command.html

use bevy::prelude::*;

#[derive(Component)]
struct Golem;

#[derive(Resource)]
struct Mana(u32);

/// Each entry is the price of one ordered golem.
#[derive(Resource)]
struct Orders(Vec<u32>);

/// "If there is at least `cost` mana: pay it and spawn a `Golem`."
struct SummonGolem {
    cost: u32,
}

impl Command for SummonGolem {
    type Out = ();

    fn apply(self, world: &mut World) {
        // TODO: if the `Mana` resource covers `self.cost`, subtract the cost and
        // spawn a `Golem`. Otherwise do nothing.
    }
}

fn ritual(mut commands: Commands, orders: Res<Orders>, mana: Res<Mana>) {
    for &cost in &orders.0 {
        // TODO: `mana` is stale here. Queue a `SummonGolem` for each order instead.
        if mana.0 >= cost {
            commands.insert_resource(Mana(mana.0 - cost));
            commands.spawn(Golem);
        }
    }
}

fn main() {
    App::new()
        .insert_resource(Mana(25))
        .insert_resource(Orders(vec![10, 10, 10]))
        .add_systems(Update, ritual)
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn golems(world: &mut World) -> usize {
        world.query::<&Golem>().iter(world).count()
    }

    #[test]
    fn the_command_checks_the_purse() {
        let mut world = World::new();
        world.insert_resource(Mana(15));
        world.commands().queue(SummonGolem { cost: 10 });
        world.commands().queue(SummonGolem { cost: 10 });
        world.commands().queue(SummonGolem { cost: 5 });
        world.flush();

        assert_eq!(golems(&mut world), 2, "15 mana buys the 10 and the 5, not both 10s");
        assert_eq!(world.resource::<Mana>().0, 0, "golems must be paid for");
    }

    #[test]
    fn the_ritual_never_overspends() {
        let mut app = App::new();
        app.insert_resource(Mana(25))
            .insert_resource(Orders(vec![10, 10, 10]))
            .add_systems(Update, ritual);
        app.update();

        assert_eq!(golems(app.world_mut()), 2, "25 mana only buys two golems");
        assert_eq!(app.world().resource::<Mana>().0, 5, "two golems cost 20 mana");
    }

    #[test]
    fn mana_is_checked_when_the_order_runs() {
        let mut world = World::new();
        world.insert_resource(Mana(25));
        world.insert_resource(Orders(vec![10, 10, 10]));

        // Run the ritual, but hold its orders back while an imp steals mana.
        let mut system = IntoSystem::into_system(ritual);
        system.initialize(&mut world);
        system.run_without_applying_deferred((), &mut world).unwrap();
        world.resource_mut::<Mana>().0 = 15;
        system.apply_deferred(&mut world);

        assert_eq!(
            (golems(&mut world), world.resource::<Mana>().0),
            (1, 5),
            "(golems, mana): an imp left 15 mana before the orders ran, so queue \
             a `SummonGolem` per order and let it check the purse"
        );
    }
}
