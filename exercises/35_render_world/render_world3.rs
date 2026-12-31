//! render_world3 -- "Whose Shadow Is This?"
//!
//! Wiping the screen every frame works, but the screen can never remember anything
//! about a shadow. So the theatre now KEEPS its shadows, as Bevy's renderer does:
//! each puppet gets one partner entity in the screen world, for life.
//!
//! `bevy::extract` does the matchmaking. `ExtractPlugin` creates the sub-app, and
//! before each extraction it "syncs": every main entity with `SyncToSubWorld<L>`
//! gets a partner, and the partner of a despawned entity is despawned. (`L` is the
//! label of the sub-app.) The partners know each other:
//!
//! ```text
//! main world:  12v0  SubEntity<ScreenApp>(70v0)  ---.
//! sub world:   70v0  MainEntity(12v0)            <--'
//! ```
//!
//! An `Entity` is only meaningful in its own world. 12v0 may exist on the screen
//! too, but there it is somebody else!
//!
//! Next, the plugin runs `ExtractSchedule`. Its systems live in the SUB world, so
//! `Commands` and `Res` mean the sub world. Wrap a read-only param in `Extract<..>`
//! to read the main world. A query for `SubEntity<L>` (no `&`) yields the partner's id:
//!
//! ```ignore
//! fn extract_hats(mut commands: Commands, hats: Extract<Query<(SubEntity<L>, &Hat)>>) { .. }
//! ```
//!
//! Your mission: the lanterns behind the screen are wearing the puppets' shadows.
//! Give each shadow to the right entity.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/extraction.rs

use bevy::app::AppLabel;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::extract::sync_world::{MainEntity, SubEntity, SyncToSubWorld};
use bevy::extract::{Extract, ExtractPlugin, ExtractSchedule};
use bevy::prelude::*;

#[derive(AppLabel, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct ScreenApp;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Cast;

/// The steps of one `Cast`, in order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CastSystems {
    /// The commands issued in `ExtractSchedule` are carried out here.
    ApplyExtracted,
    Paint,
    Cleanup,
}

fn cast_schedule() -> Schedule {
    use CastSystems::*;
    let mut schedule = Schedule::new(Cast);
    schedule.configure_sets((ApplyExtracted, Paint, Cleanup).chain());
    schedule
}

// TODO: every puppet needs a partner on the screen. (`#[require(..)]` is handy.)
#[derive(Component)]
struct Puppet {
    height: u32,
}

#[derive(Component)]
#[require(Exposure)]
struct Shadow {
    height: u32,
}

/// How many frames this shadow has been on the screen. The stage doesn't know this.
#[derive(Component, Default)]
struct Exposure(u32);

/// Lanterns stand behind the screen. They exist in the screen world only.
#[derive(Component)]
struct Lantern;

// TODO: this puts the shadow on whoever has the puppet's id in the screen world.
fn extract_shadows(mut commands: Commands, puppets: Extract<Query<(Entity, &Puppet)>>) {
    for (entity, puppet) in &puppets {
        commands.entity(entity).insert(Shadow { height: puppet.height });
    }
}

fn expose(mut shadows: Query<&mut Exposure, With<Shadow>>) {
    for mut exposure in &mut shadows {
        exposure.0 += 1;
    }
}

fn theatre(app: &mut App) {
    app.add_plugins(ExtractPlugin::<ScreenApp>::new(
        |_stage, _screen| {}, // runs before each extraction; nothing to do
        cast_schedule,
        Cast.intern(),
        CastSystems::ApplyExtracted.intern(),
        CastSystems::Cleanup.intern(),
    ));
    let screen = app.sub_app_mut(ScreenApp);
    screen.update_schedule = Some(Cast.intern());
    screen
        .add_systems(ExtractSchedule, extract_shadows)
        .add_systems(Cast, expose.in_set(CastSystems::Paint));
    screen.world_mut().spawn_batch((0..200).map(|_| Lantern));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(theatre);
    let puppet = app.world_mut().spawn(Puppet { height: 3 }).id();
    app.update();
    let partner = app.world().get::<SubEntity<ScreenApp>>(puppet);
    println!("puppet {puppet}, partner on the screen: {partner:?}");
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn build() -> App {
        let mut app = App::new();
        app.add_plugins(theatre);
        app
    }

    /// (height, exposure) of the shadow on the partner that Bevy made for `puppet`.
    fn shadow_of(app: &App, puppet: Entity) -> Option<(u32, u32)> {
        let partner = app.world().get::<SubEntity<ScreenApp>>(puppet);
        let partner = partner.expect("the puppet has no partner: is it synced to the screen?").id();
        let partner = app.sub_app(ScreenApp).world().get_entity(partner).ok()?;
        assert_eq!(partner.get::<MainEntity>().map(|main| main.id()), Some(puppet));
        Some((partner.get::<Shadow>()?.height, partner.get::<Exposure>()?.0))
    }

    fn shadow_count(app: &mut App) -> usize {
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        screen.query::<&Shadow>().iter(screen).count()
    }

    #[test]
    fn no_lantern_wears_a_shadow() {
        let mut app = build();
        app.world_mut().spawn(Puppet { height: 3 });
        app.world_mut().spawn(Puppet { height: 5 });
        app.update();

        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let mut dressed = screen.query_filtered::<(), (With<Lantern>, With<Shadow>)>();
        let dressed = dressed.iter(screen).count();
        assert_eq!(dressed, 0, "lanterns wear shadows: ids from the stage were used on the screen");
    }

    #[test]
    fn each_puppet_has_its_own_shadow() {
        let mut app = build();
        let fox = app.world_mut().spawn(Puppet { height: 3 }).id();
        let owl = app.world_mut().spawn(Puppet { height: 5 }).id();
        app.update();
        assert_eq!(shadow_of(&app, fox), Some((3, 1)), "the fox's partner, 1 frame old");
        assert_eq!(shadow_of(&app, owl), Some((5, 1)), "the owl's partner, 1 frame old");
        assert_eq!(shadow_count(&mut app), 2, "two puppets, two shadows");
    }

    #[test]
    fn shadows_are_kept_and_follow_their_puppet() {
        let mut app = build();
        let fox = app.world_mut().spawn(Puppet { height: 3 }).id();
        let owl = app.world_mut().spawn(Puppet { height: 5 }).id();
        app.update();
        app.world_mut().get_mut::<Puppet>(fox).unwrap().height = 4;
        app.update();
        assert_eq!(
            shadow_of(&app, fox),
            Some((4, 2)),
            "the fox's shadow should have grown to 4 and still be the same, 2 frames old"
        );

        app.world_mut().despawn(fox);
        app.update();
        assert_eq!(shadow_of(&app, owl), Some((5, 3)), "the owl never left");
        assert_eq!(shadow_count(&mut app), 1, "the fox is gone, and so should be its shadow");
    }
}
