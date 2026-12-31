//! observers3 -- "One Statue at a Time"
//!
//! Stone knights line both walls. Tap one with a hammer and it should crack.
//! Right now, tapping one cracks *all* of them, and the noise is dreadful.
//!
//! A plain `Event` happens to the world in general. An `EntityEvent` happens *to
//! one entity*, its target. The target is stored in a field called `entity`:
//!
//! ```ignore
//! #[derive(EntityEvent)]
//! struct Poke { entity: Entity, strength: u32 }
//!
//! commands.trigger(Poke { entity: sleeping_dragon, strength: 1 });
//!
//! fn wake(poke: On<Poke>, mut dragons: Query<&mut Dragon>) {
//!     // `poke.entity` is the dragon that was poked: look up that one only.
//! }
//! ```
//!
//! An observer added with `add_observer` still hears about *every* target, so it
//! is the observer's job to look at `poke.entity`. The target may lack the
//! component you want (somebody poked a chair), so expect `query.get_mut(..)`
//! to return an `Err` and ignore it.
//!
//! Your mission: make `HammerBlow` an `EntityEvent` and crack only its target.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/ecs/event/trait.EntityEvent.html

use bevy::prelude::*;

/// How many more points of force a statue can take.
#[derive(Component, Debug, PartialEq)]
struct Stone(u32);

// TODO: this blow should be an `EntityEvent`, and name its target in a field
// `entity: Entity`.
#[derive(Event)]
struct HammerBlow {
    force: u32,
}

/// What the hammer is pointed at.
#[derive(Resource)]
struct AimedAt(Entity);

fn swing_hammer(aim: Res<AimedAt>, mut commands: Commands) {
    // TODO: hit the entity stored in `aim`.
    commands.trigger(HammerBlow { force: 4 });
}

fn crack_stone(blow: On<HammerBlow>, mut statues: Query<&mut Stone>) {
    // TODO: only the statue that was hit should crack.
    for mut stone in &mut statues {
        stone.0 = stone.0.saturating_sub(blow.force);
    }
}

fn hall_of_statues(app: &mut App) {
    app.add_observer(crack_stone).add_systems(Update, swing_hammer);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(hall_of_statues);
    let left = app.world_mut().spawn(Stone(10)).id();
    let right = app.world_mut().spawn(Stone(10)).id();
    app.insert_resource(AimedAt(left));
    app.update();
    println!("left:  {:?}", app.world().get::<Stone>(left));
    println!("right: {:?}", app.world().get::<Stone>(right));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// The targets of the blows that were heard.
    #[derive(Resource, Default)]
    struct Heard(Vec<Entity>);

    fn listen(blow: On<HammerBlow>, mut heard: ResMut<Heard>) {
        heard.0.push(blow.entity);
    }

    #[test]
    fn only_the_statue_that_was_hit_cracks() {
        let mut app = App::new();
        app.add_plugins(hall_of_statues)
            .init_resource::<Heard>()
            .add_observer(listen);
        let statues = [10, 20, 30].map(|s| app.world_mut().spawn(Stone(s)).id());
        app.insert_resource(AimedAt(statues[1]));
        app.update();
        app.update();

        assert_eq!(
            app.world().resource::<Heard>().0,
            [statues[1]; 2],
            "`swing_hammer` should trigger one `HammerBlow` per frame, at the aimed statue"
        );
        let stone = |i: usize| app.world().get::<Stone>(statues[i]).unwrap().0;
        assert_eq!(stone(0), 10, "the first statue was never hit, but it cracked");
        assert_eq!(stone(1), 12, "the second statue took two blows of force 4");
        assert_eq!(stone(2), 30, "the third statue was never hit, but it cracked");
    }

    #[test]
    fn hitting_a_chair_is_harmless() {
        let mut app = App::new();
        app.add_plugins(hall_of_statues);
        let statue = app.world_mut().spawn(Stone(10)).id();
        let chair = app.world_mut().spawn_empty().id();
        app.insert_resource(AimedAt(chair));
        app.update();
        assert_eq!(
            app.world().get::<Stone>(statue),
            Some(&Stone(10)),
            "the hammer hit a chair, so the statue should be untouched"
        );
    }

    #[test]
    fn a_blow_strikes_its_own_target() {
        let mut app = App::new();
        app.add_plugins(hall_of_statues).init_resource::<Heard>();
        let [left, right] = [10, 20].map(|s| app.world_mut().spawn(Stone(s)).id());
        // This observer sits on the right statue only.
        app.world_mut().entity_mut(right).observe(listen);
        app.insert_resource(AimedAt(left));
        app.world_mut().trigger(HammerBlow { entity: right, force: 1 });

        assert_eq!(
            (app.world().get::<Stone>(left), app.world().get::<Stone>(right)),
            (Some(&Stone(10)), Some(&Stone(19))),
            "`crack_stone` should crack the statue named by the blow, `blow.entity`"
        );
        assert_eq!(
            app.world().resource::<Heard>().0,
            [right],
            "`HammerBlow` should derive `EntityEvent`: an observer on one statue hears its blows"
        );
    }
}
