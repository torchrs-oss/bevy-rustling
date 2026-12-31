//! scheduling1 -- "Light the Stove First"
//!
//! Welcome to the kitchen. The brigade is three systems: one lights the stove,
//! one cooks the soup, one serves it.
//!
//! Listing systems in a tuple does NOT make them run in that order (or in any
//! particular order). Bevy may run unrelated systems in parallel, so if one
//! system must go first, you have to say so:
//!
//! ```ignore
//! app.add_systems(Update, (eat.after(wash_hands), set_table.before(eat)));
//! ```
//!
//! The tests are a fussy inspector: they open your kitchen 64 times, each time
//! shuffling every order that you did not declare. It starts each visit with a
//! cold kitchen (`Kitchen::default()`) and runs only the `Update` schedule.
//!
//! Your mission: the stove is lit, then the soup is cooked, then it is served,
//! all three in `Update`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs

use bevy::prelude::*;

#[derive(Resource, Default)]
struct Kitchen {
    stove_lit: bool,
    soup_hot: bool,
    happy_guests: u32,
    cold_complaints: u32,
}

fn light_stove(mut kitchen: ResMut<Kitchen>) {
    kitchen.stove_lit = true;
}

fn cook_soup(mut kitchen: ResMut<Kitchen>) {
    if kitchen.stove_lit {
        kitchen.soup_hot = true;
    }
}

fn serve_soup(mut kitchen: ResMut<Kitchen>) {
    if kitchen.soup_hot {
        kitchen.happy_guests += 1;
    } else {
        kitchen.cold_complaints += 1;
    }
}

fn kitchen(app: &mut App) {
    app.init_resource::<Kitchen>();
    // TODO: nothing here says which system goes first. Add the two ordering
    // rules this kitchen needs.
    app.add_systems(Update, (serve_soup, cook_soup, light_stove));
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.update();
    let kitchen = app.world().resource::<Kitchen>();
    println!("Happy guests: {}, cold soup complaints: {}", kitchen.happy_guests, kitchen.cold_complaints);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{ScheduleBuildSettings, SingleThreadedExecutor};

    /// Builds the kitchen, then shuffles every order in `Update` that you did
    /// not declare. The same seed always gives the same shuffle.
    fn shuffled_kitchen(seed: u64) -> App {
        let mut app = App::new();
        kitchen(&mut app);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule.set_build_settings(ScheduleBuildSettings {
                shuffle_seed: Some(seed),
                ..default()
            });
        });
        app
    }

    #[test]
    fn the_soup_is_always_served_hot() {
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.insert_resource(Kitchen::default());
            app.world_mut().run_schedule(Update);
            let kitchen = app.world().resource::<Kitchen>();
            assert_eq!(
                (kitchen.happy_guests, kitchen.cold_complaints),
                (1, 0),
                "shuffle {seed}: (happy guests, cold soup complaints). The stove must be \
                 lit before cooking, and the soup cooked before serving, all in `Update`"
            );
        }
    }
}
