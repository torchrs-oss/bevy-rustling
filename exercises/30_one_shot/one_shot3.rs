//! one_shot3 -- "Exact Change"
//!
//! A customer wants two chocolate bars from slot C. The machine charges for one
//! bottle from slot A, keeps the change, and hums innocently.
//!
//! One-shot systems can work like functions: they take an input and give back an
//! output. The input is the first parameter, `In<T>`, as with piping. The output
//! is whatever the system returns.
//!
//! ```ignore
//! fn weigh(In(item): In<Entity>, items: Query<&Weight>) -> u32 { .. }
//!
//! let grams = world.run_system_cached_with(weigh, item).unwrap();
//! ```
//!
//! With an id, the call is `world.run_system_with(id, input)`, and the types show
//! up in the id: `SystemId<In<Entity>, u32>`. You get a `Result`, because the run
//! itself can fail, for example if the id is stale.
//!
//! The answer comes back at once, and that takes `&mut World`. The `Commands`
//! versions run later, so they accept an input but have no output to give you.
//!
//! Your mission: let `quote` answer for any order, then finish `checkout`.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/world/struct.World.html#method.run_system_with

use bevy::prelude::*;

#[derive(Component)]
struct Slot(char);

/// Price of one item, in cents.
#[derive(Component)]
struct Price(u32);

#[derive(Clone, Copy)]
struct Order {
    slot: char,
    amount: u32,
}

/// The coins inside the machine as (value, how many), largest first.
#[derive(Resource)]
struct CoinBox(Vec<(u32, u32)>);

/// What does the order cost?
// TODO: take the `Order` as input, instead of always selling one item from slot A.
fn quote(shelf: Query<(&Slot, &Price)>) -> u32 {
    let order = Order { slot: 'A', amount: 1 };
    let (_, price) = shelf.iter().find(|(slot, _)| slot.0 == order.slot).expect("no such slot");
    price.0 * order.amount
}

/// Takes coins worth `cents` out of the box and returns them.
fn give_change(In(mut cents): In<u32>, mut coins: ResMut<CoinBox>) -> Vec<u32> {
    let mut change = Vec::new();
    for (value, count) in &mut coins.0 {
        while cents >= *value && *count > 0 {
            cents -= *value;
            *count -= 1;
            change.push(*value);
        }
    }
    change
}

/// Handles one customer, who always pays enough. Returns the change.
fn checkout(world: &mut World, order: Order, paid: u32) -> Vec<u32> {
    let price = world.run_system_cached(quote).unwrap();
    // TODO: pass `order` to `quote`. Then run `give_change` with what was paid
    // too much, and return the coins it hands out.
    Vec::new()
}

fn stock_up(world: &mut World) {
    world.spawn((Slot('A'), Price(120)));
    world.spawn((Slot('B'), Price(200)));
    world.spawn((Slot('C'), Price(90)));
    world.insert_resource(CoinBox(vec![(100, 2), (50, 2), (20, 5), (10, 5)]));
}

fn main() {
    let mut world = World::new();
    stock_up(&mut world);
    let change = checkout(&mut world, Order { slot: 'C', amount: 2 }, 200);
    println!("Two bars from slot C for 2.00. Change: {change:?}");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemIdMarker;

    fn build() -> World {
        let mut world = World::new();
        stock_up(&mut world);
        world
    }

    #[test]
    fn the_price_depends_on_the_order() {
        let mut world = build();
        let change = checkout(&mut world, Order { slot: 'C', amount: 2 }, 200);
        assert_eq!(change, [20], "two items at 90 cost 180, so 200 leaves 20");
        let change = checkout(&mut world, Order { slot: 'B', amount: 1 }, 500);
        assert_eq!(change, [100, 100, 50, 50], "one item at 200, so 500 leaves 300");
        let change = checkout(&mut world, Order { slot: 'A', amount: 1 }, 120);
        assert!(change.is_empty(), "paid exactly, so there is no change");

        world.spawn((Slot('D'), Price(80)));
        let change = checkout(&mut world, Order { slot: 'D', amount: 3 }, 300);
        assert_eq!(change, [20, 20, 20], "look up the price: three from the new slot D cost 240");
    }

    #[test]
    fn change_comes_out_of_the_coin_box() {
        let mut world = build();
        for _ in 0..2 {
            let change = checkout(&mut world, Order { slot: 'A', amount: 1 }, 220);
            assert_eq!(change, [100], "one item at 120, so 220 leaves 100");
        }
        let change = checkout(&mut world, Order { slot: 'A', amount: 1 }, 220);
        assert_eq!(change, [50, 50], "the 100s have run out, so two 50s must do");
        let coins = &world.resource::<CoinBox>().0;
        assert_eq!(*coins, [(100, 0), (50, 0), (20, 5), (10, 5)], "wrong coins are left");
    }

    #[test]
    fn checkout_runs_both_systems() {
        fn input_of<I: SystemInput, O, M>(_: impl IntoSystem<I, O, M>) -> &'static str {
            std::any::type_name::<I>()
        }
        assert!(input_of(quote).contains("Order"), "`quote` should take the `Order` as `In`");

        let mut world = build();
        for _ in 0..3 {
            checkout(&mut world, Order { slot: 'B', amount: 1 }, 210);
        }
        let registered = world.query::<&SystemIdMarker>().iter(&world).count();
        assert_eq!(
            registered, 2,
            "`checkout` should run `quote` and `give_change` as cached one-shot systems"
        );
    }
}
