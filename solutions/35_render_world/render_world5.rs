//! render_world5 -- "Opening Night"
//!
//! Tonight the screen gets a painter. After each extraction it paints the
//! silhouettes onto a `Canvas`, one character per column: `..###...*..`
//! The dress rehearsal shows two problems.
//!
//! 1. A puppet behind the curtain still casts a shadow.
//! 2. Sparks fly on the stage (as messages) and never show up on the screen.
//!
//! For the first: a hand-written `ExtractComponent` decides for itself what crosses over.
//!
//! * `QueryData` is what it reads on the main entity (like `Query`'s first parameter,
//!   with `&'static`), `Out` is what it inserts on the partner.
//! * Returning `None` REMOVES `SyncComponent::Target` from the partner. `Target` is
//!   also what goes when the main component is removed. What is not in there, stays.
//! * An entity that fails `QueryFilter` is not looked at, so its partner simply
//!   keeps whatever it got last time!
//!
//! For the second: a spark lasts one frame. It has no main entity, so extraction
//! just spawns one in the sub world. Kept worlds need a broom for such things: an
//! entity with `TemporaryEntity<L>` is despawned at the end of the sub-app's frame.
//! `Extract<MessageReader<..>>` reads the main world's messages, each one once.
//!
//! So: keep what lasts (and what the sub world wants to remember), and let what is
//! momentary be swept away. That is how Bevy's real render world works, too.
//!
//! Your mission: finish both extractions.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/extract/extract_component/trait.ExtractComponent.html

use bevy::app::AppLabel;
use bevy::ecs::{query::QueryItem, schedule::ScheduleLabel};
use bevy::extract::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::extract::sync_component::SyncComponent;
use bevy::extract::sync_world::{MainEntity, TemporaryEntity};
use bevy::extract::{Extract, ExtractPlugin, ExtractSchedule};
use bevy::prelude::*;

#[derive(AppLabel, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct ScreenApp;

#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Cast;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum CastSystems {
    ApplyExtracted,
    Paint,
    /// `TemporaryEntity`s are despawned here.
    Cleanup,
}

fn cast_schedule() -> Schedule {
    use CastSystems::*;
    let mut schedule = Schedule::new(Cast);
    schedule.configure_sets((ApplyExtracted, Paint, Cleanup).chain());
    schedule
}

// ---- on the stage (main world) ----

#[derive(Component)]
struct Puppet {
    column: usize,
    width: usize,
}

#[derive(Component)]
struct BehindCurtain;

#[derive(Message)]
struct Spark {
    column: usize,
}

// ---- on the screen (sub world) ----

/// Covers the columns `from..to`.
#[derive(Component)]
#[require(Exposure)]
struct Silhouette {
    from: usize,
    to: usize,
}

/// For how many frames this partner has shown a silhouette, all told. It must not be
/// forgotten when the puppet is behind the curtain for a while.
#[derive(Component, Default)]
struct Exposure(u32);

#[derive(Component)]
struct Glow {
    column: usize,
}

#[derive(Resource, Default)]
struct Canvas(String);

// ---- extraction ----

impl SyncComponent<ScreenApp> for Puppet {
    type Target = Silhouette;
}

impl ExtractComponent<ScreenApp> for Puppet {
    type QueryData = (&'static Puppet, Has<BehindCurtain>);
    type QueryFilter = ();
    type Out = Silhouette;

    fn extract_component(
        (puppet, hidden): QueryItem<'_, '_, Self::QueryData>,
    ) -> Option<Silhouette> {
        if hidden {
            return None;
        }
        Some(Silhouette {
            from: puppet.column,
            to: puppet.column + puppet.width,
        })
    }
}

fn extract_sparks(mut commands: Commands, mut sparks: Extract<MessageReader<Spark>>) {
    for spark in sparks.read() {
        commands.spawn((
            Glow { column: spark.column },
            TemporaryEntity::<ScreenApp>::default(),
        ));
    }
}

// ---- painting ----

fn paint(
    mut canvas: ResMut<Canvas>,
    mut silhouettes: Query<(&Silhouette, &mut Exposure)>,
    glows: Query<&Glow>,
) {
    let mut row = ['.'; 12];
    for (silhouette, mut exposure) in &mut silhouettes {
        row[silhouette.from..silhouette.to].fill('#');
        exposure.0 += 1;
    }
    for glow in &glows {
        row[glow.column] = '*';
    }
    canvas.0 = row.iter().collect();
}

fn theatre(app: &mut App) {
    app.add_message::<Spark>().add_plugins((
        ExtractPlugin::<ScreenApp>::new(
            |_stage, _screen| {},
            cast_schedule,
            Cast.intern(),
            CastSystems::ApplyExtracted.intern(),
            CastSystems::Cleanup.intern(),
        ),
        ExtractComponentPlugin::<Puppet, ScreenApp>::default(),
    ));

    let screen = app.sub_app_mut(ScreenApp);
    screen.update_schedule = Some(Cast.intern());
    screen
        .init_resource::<Canvas>()
        .add_systems(ExtractSchedule, extract_sparks)
        .add_systems(Cast, paint.in_set(CastSystems::Paint));
}

fn main() {
    let mut app = App::new();
    app.add_plugins(theatre);
    app.world_mut().spawn(Puppet { column: 0, width: 3 });
    for column in 4..10 {
        app.world_mut().write_message(Spark { column });
        app.update();
        println!("{}", app.sub_app(ScreenApp).world().resource::<Canvas>().0);
    }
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

    /// Runs one frame and returns what the audience sees.
    fn frame(app: &mut App) -> String {
        app.update();
        app.sub_app(ScreenApp).world().resource::<Canvas>().0.clone()
    }

    fn exposure_of(app: &mut App, puppet: Entity) -> Option<u32> {
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let mut query = screen.query::<(&MainEntity, &Exposure)>();
        let mut partners = query.iter(screen);
        partners.find(|(main, _)| main.id() == puppet).map(|(_, exposure)| exposure.0)
    }

    #[test]
    fn the_curtain_hides_a_puppet() {
        let mut app = build();
        let fox = app.world_mut().spawn(Puppet { column: 1, width: 3 }).id();
        app.world_mut().spawn((Puppet { column: 8, width: 2 }, BehindCurtain));
        assert_eq!(frame(&mut app), ".###........", "only the fox is in front of the curtain");
        assert_eq!(frame(&mut app), ".###........", "nothing changed on the stage");

        app.world_mut().entity_mut(fox).insert(BehindCurtain);
        assert_eq!(frame(&mut app), "............", "the fox went behind the curtain");

        app.world_mut().entity_mut(fox).remove::<BehindCurtain>();
        app.world_mut().get_mut::<Puppet>(fox).unwrap().column = 5;
        assert_eq!(frame(&mut app), ".....###....", "the fox came back at column 5");
        assert_eq!(
            exposure_of(&mut app, fox),
            Some(3),
            "the screen should remember all 3 frames in which the fox was visible"
        );
    }

    #[test]
    fn a_retired_puppet_leaves_no_silhouette() {
        let mut app = build();
        let fox = app.world_mut().spawn(Puppet { column: 0, width: 2 }).id();
        assert_eq!(frame(&mut app), "##..........", "the fox is on the stage");
        app.world_mut().entity_mut(fox).remove::<Puppet>();
        assert_eq!(frame(&mut app), "............", "the entity is no longer a `Puppet`");
    }

    #[test]
    fn a_spark_glows_for_one_frame() {
        let mut app = build();
        app.world_mut().spawn(Puppet { column: 0, width: 2 });
        app.world_mut().write_message(Spark { column: 4 });
        app.world_mut().write_message(Spark { column: 6 });
        assert_eq!(frame(&mut app), "##..*.*.....", "two sparks fly");
        let screen = app.sub_app_mut(ScreenApp).world_mut();
        let glows = screen.query::<&Glow>().iter(screen).count();
        assert_eq!(glows, 0, "glows are temporary: `Cleanup` should sweep them out, every frame");

        app.world_mut().write_message(Spark { column: 9 });
        assert_eq!(frame(&mut app), "##.......*..", "old sparks are out, one new spark flies");
        assert_eq!(frame(&mut app), "##..........", "all sparks are out");
    }
}
