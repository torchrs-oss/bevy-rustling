//! system_params1 -- "Everything on One Belt"
//!
//! Meet Pip, who fixes things for the whole village. Every job needs the same
//! gear: a look at the wobbly furniture, the jar of screws, the tally of finished
//! jobs. Pip is tired of carrying these separately, and buys a toolbelt.
//!
//! When several systems want the same group of parameters, put them in a struct
//! and derive `SystemParam`. The struct is then a parameter itself, and it can
//! have methods, so the rules for using the gear live in one place:
//!
//! ```ignore
//! #[derive(SystemParam)]
//! struct Lunchbox<'w, 's> {
//!     apples: Query<'w, 's, &'static Apple>,
//!     thermos: ResMut<'w, Thermos>,
//! }
//!
//! fn lunch_break(mut lunchbox: Lunchbox) { .. }
//! ```
//!
//! The lifetimes look scary but follow a fixed recipe. `'w` is data borrowed from
//! the *world*, `'s` is data borrowed from the system's own *state*. A `Query`
//! needs both, `Res` and `ResMut` need `'w`. References inside a query are written
//! `&'static T`; that is only notation, nothing really has to live forever.
//!
//! Your mission: turn `Toolbelt` into a system parameter and add the job tally.
//!
//! (A parameter that is not made of existing ones needs a hand-written
//! `unsafe impl SystemParam`. That is rare, and this course leaves it out.)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_param.rs

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

/// Something wobbles, and needs this many screws. At 0 it stands firm.
#[derive(Component, Debug, PartialEq)]
struct Wobbly(u32);

#[derive(Component)]
struct Chair;

#[derive(Component)]
struct Door;

#[derive(Resource)]
struct Screws(u32);

#[derive(Resource, Default)]
struct JobsDone(u32);

// TODO: make this struct usable as a system parameter.
struct Toolbelt<'w, 's> {
    furniture: Query<'w, 's, &'static mut Wobbly>,
    screws: ResMut<'w, Screws>,
    // TODO: add a field that gives write access to `JobsDone`.
}

impl Toolbelt<'_, '_> {
    /// Fixes one piece of furniture, if it wobbles and there are enough screws.
    fn fix(&mut self, target: Entity) {
        let Ok(mut wobbly) = self.furniture.get_mut(target) else {
            return;
        };
        if wobbly.0 == 0 || wobbly.0 > self.screws.0 {
            return;
        }
        self.screws.0 -= wobbly.0;
        wobbly.0 = 0;
        // TODO: count the finished job.
    }
}

// Look how short the systems are now. No need to change them.
fn fix_chairs(chairs: Query<Entity, With<Chair>>, mut belt: Toolbelt) {
    for chair in &chairs {
        belt.fix(chair);
    }
}

fn fix_doors(doors: Query<Entity, With<Door>>, mut belt: Toolbelt) {
    for door in &doors {
        belt.fix(door);
    }
}

fn main() {
    let mut app = App::new();
    app.insert_resource(Screws(10))
        .init_resource::<JobsDone>()
        .add_systems(Update, fix_chairs)
        .add_systems(PostUpdate, fix_doors);
    app.world_mut().spawn((Chair, Wobbly(4)));
    app.world_mut().spawn((Door, Wobbly(3)));
    app.update();
    println!("jobs done:   {}", app.world().resource::<JobsDone>().0);
    println!("screws left: {}", app.world().resource::<Screws>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn village(screws: u32) -> App {
        let mut app = App::new();
        app.insert_resource(Screws(screws))
            .init_resource::<JobsDone>()
            .add_systems(Update, fix_chairs)
            .add_systems(PostUpdate, fix_doors);
        app
    }

    #[test]
    fn both_systems_share_the_toolbelt() {
        let mut app = village(10);
        let chair = app.world_mut().spawn((Chair, Wobbly(4))).id();
        let door = app.world_mut().spawn((Door, Wobbly(3))).id();
        app.update();
        app.update();

        let world = app.world();
        assert_eq!(world.get(chair), Some(&Wobbly(0)), "the chair still wobbles");
        assert_eq!(world.get(door), Some(&Wobbly(0)), "the door still wobbles");
        assert_eq!(world.resource::<Screws>().0, 3, "4 + 3 screws should be used up");
        assert_eq!(world.resource::<JobsDone>().0, 2, "Pip finished two jobs: count them");
    }

    #[test]
    fn a_job_without_enough_screws_is_not_done() {
        let mut app = village(5);
        app.world_mut().spawn((Chair, Wobbly(4)));
        let door = app.world_mut().spawn((Door, Wobbly(3))).id();
        app.update();

        let world = app.world();
        assert_eq!(world.get(door), Some(&Wobbly(3)), "one screw cannot fix the door");
        assert_eq!(world.resource::<Screws>().0, 1, "the last screw should stay in the jar");
        assert_eq!(world.resource::<JobsDone>().0, 1, "only the chair was finished");
    }

    #[test]
    fn any_system_can_wear_the_toolbelt() {
        let mut world = World::new();
        world.insert_resource(Screws(9));
        world.init_resource::<JobsDone>();
        let shelf = world.spawn(Wobbly(2)).id();
        world.run_system_once(move |mut belt: Toolbelt| belt.fix(shelf)).unwrap();
        assert_eq!(world.get(shelf), Some(&Wobbly(0)), "the shelf still wobbles");
        assert_eq!(world.resource::<JobsDone>().0, 1, "`fix` itself should count the job");
    }
}
