//! performance6 -- "The Night Shift"
//!
//! Ants find their way by scent. The ground is made of thousands of tiles, most of
//! them empty and quiet. Even so, the mapmaker copies the whole colony every night,
//! because somebody keeps telling her that everything has changed.
//!
//! One new tool. Checking `Changed<Scent>` still means looking at every tile. A
//! component can also keep one *summary tick* per table column: "when was anything in
//! here last changed?" If that was before your last run, skip the whole column.
//!
//! ```ignore
//! #[derive(Component)]
//! #[component(summary_tick)]
//! struct Water(u32);
//!
//! for water in query.contiguous_iter().unwrap() {     // query: Query<Ref<Water>>
//!     let (values, ticks) = ContiguousRef::split(water);  // values: &[Water]
//!     ticks.summary_tick_is_changed();                    // Option<bool>
//! }
//! ```
//!
//! The answer is `None` if the component keeps no summary tick. And it only helps if
//! nobody writes without need: a single careless `*scent = ..` wakes the column.
//!
//! Your mission, the rules of the night shift:
//! 1. `Trodden` moves on with every step. That must not move tiles between tables.
//! 2. `evaporate` halves the scent of all tiles that are not trodden. A tile whose
//!    scent stays the same must not be flagged as changed.
//! 3. `redraw` hands every column that may have changed to `ScentMap::copy`, whole,
//!    and skips the quiet ones. It asks the summary tick, not the tiles: a tile that
//!    changed may be gone by now, and then only the summary still knows.
//! 4. `find_trail` lists the three strongest tiles, strongest first. On a tie, the
//!    lower `TileId` comes first.
//!
//! Further reading:
//! https://docs.rs/bevy/0.20.1/bevy/ecs/change_detection/struct.ContiguousComponentTicksRef.html

use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct TileId(u32);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[component(summary_tick)]
struct Scent(u32);

/// An ant stands on this tile.
#[derive(Component)]
#[component(storage = "SparseSet")]
struct Trodden;

// Three kinds of ground, and therefore three tables.
#[derive(Component)]
struct Tunnel;
#[derive(Component)]
struct Garden;
#[derive(Component)]
struct Nursery;

/// Where the ants step next.
#[derive(Resource, Default)]
struct Footsteps(Vec<Entity>);

#[derive(Resource, Default)]
struct ScentMap {
    drawn: HashMap<TileId, Scent>,
    columns_copied: usize,
}

impl ScentMap {
    fn copy(&mut self, tiles: &[TileId], scents: &[Scent]) {
        assert_eq!(tiles.len(), scents.len());
        self.columns_copied += 1;
        self.drawn.extend(tiles.iter().copied().zip(scents.iter().copied()));
    }
}

/// The three strongest tiles.
#[derive(Resource, Default)]
struct Trail(Vec<TileId>);

/// The ants take a step, and leave 8 scent on every tile they enter.
fn march(
    mut commands: Commands,
    mut footsteps: ResMut<Footsteps>,
    trodden: Query<Entity, With<Trodden>>,
    mut scents: Query<&mut Scent>,
) {
    for tile in &trodden {
        commands.entity(tile).remove::<Trodden>();
    }
    for tile in footsteps.0.drain(..) {
        commands.entity(tile).insert(Trodden);
        scents.get_mut(tile).unwrap().0 += 8;
    }
}

fn evaporate(mut tiles: Query<&mut Scent, Without<Trodden>>) {
    tiles.par_iter_mut().for_each(|mut scent| {
        // An empty tile stays empty, and stays quiet.
        let halved = Scent(scent.0 / 2);
        scent.set_if_neq(halved);
    });
}

fn redraw(tiles: Query<(&TileId, Ref<Scent>)>, mut map: ResMut<ScentMap>) {
    // Dense, because the query does not mention `Trodden`.
    for (tiles, scents) in tiles.contiguous_iter().unwrap() {
        let (scents, ticks) = ContiguousRef::split(scents);
        // `None` would mean "unknown", so only a clear `Some(false)` is skipped.
        if ticks.summary_tick_is_changed() != Some(false) {
            map.copy(tiles, scents);
        }
    }
}

fn find_trail(tiles: Query<(&TileId, &Scent)>, mut trail: ResMut<Trail>) {
    trail.0 = tiles
        .iter()
        .sort_by::<(&Scent, &TileId)>(|a, b| b.0.cmp(a.0).then(a.1.cmp(b.1)))
        .take(3)
        .map(|(tile, _)| *tile)
        .collect();
}

fn night_shift(app: &mut App) {
    app.init_resource::<Footsteps>()
        .init_resource::<ScentMap>()
        .init_resource::<Trail>()
        .add_systems(Update, (march, evaporate, redraw, find_trail).chain());
}

fn main() {
    let mut app = App::new();
    app.add_plugins(night_shift);
    let tile = app.world_mut().spawn((TileId(0), Scent(0), Tunnel)).id();
    app.world_mut().spawn((TileId(1), Scent(4), Garden));
    app.world_mut().resource_mut::<Footsteps>().0.push(tile);
    for _ in 0..8 {
        app.update();
        let copied = app.world().resource::<ScentMap>().columns_copied;
        println!("columns copied so far: {copied}");
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// 64 tiles of each kind: tunnels from 0, gardens from 64, nurseries from 128.
    fn colony(scent: fn(u32) -> u32) -> (App, Vec<Entity>) {
        let mut app = App::new();
        app.add_plugins(night_shift);
        let world = app.world_mut();
        let ground = move |i| (TileId(i), Scent(scent(i)));
        let mut tiles: Vec<Entity> = Vec::new();
        tiles.extend(world.spawn_batch((0..64).map(move |i| (ground(i), Tunnel))));
        tiles.extend(world.spawn_batch((64..128).map(move |i| (ground(i), Garden))));
        tiles.extend(world.spawn_batch((128..192).map(move |i| (ground(i), Nursery))));
        (app, tiles)
    }

    fn step_on(app: &mut App, tiles: &[Entity]) {
        app.world_mut().resource_mut::<Footsteps>().0.extend(tiles);
    }

    /// Runs one frame, returns how many columns were copied, and checks the map.
    fn copied(app: &mut App) -> usize {
        app.world_mut().resource_mut::<ScentMap>().columns_copied = 0;
        app.update();
        let world = app.world_mut();
        let mut tiles = world.query::<(&TileId, &Scent)>();
        let map = world.resource::<ScentMap>();
        for (tile, scent) in tiles.iter(world) {
            assert_eq!(map.drawn.get(tile), Some(scent), "the map is wrong at {tile:?}");
        }
        map.columns_copied
    }

    #[test]
    fn rule_1_footsteps_do_not_move_the_ground() {
        let (mut app, tiles) = colony(|_| 0);
        let table = |app: &App, tile: Entity| app.world().entity(tile).archetype().table_id();
        let home = table(&app, tiles[0]);
        for step in 0..4 {
            step_on(&mut app, &tiles[step..=step]);
            app.update();
            assert!(app.world().entity(tiles[step]).contains::<Trodden>());
            assert_eq!(
                table(&app, tiles[step]),
                home,
                "a footstep copied tile {step} into another table"
            );
        }
    }

    #[test]
    fn rule_2_scent_evaporates_without_false_alarms() {
        #[derive(Resource, Default)]
        struct Flagged(Vec<TileId>);
        fn spy(tiles: Query<&TileId, Changed<Scent>>, mut flagged: ResMut<Flagged>) {
            flagged.0 = tiles.iter().copied().collect();
            flagged.0.sort();
        }
        let (mut app, tiles) = colony(|i| if i == 5 { 3 } else { 0 });
        app.init_resource::<Flagged>()
            .add_systems(Update, spy.after(evaporate).before(redraw));
        let scent = |app: &App, i: usize| app.world().get::<Scent>(tiles[i]).unwrap().0;

        step_on(&mut app, &tiles[70..71]);
        app.update(); // In the first frame everything is new.
        assert_eq!((scent(&app, 5), scent(&app, 70)), (1, 8), "no loss while trodden");
        app.update();
        assert_eq!((scent(&app, 5), scent(&app, 70)), (0, 4), "scents should halve");
        let flagged = &app.world().resource::<Flagged>().0;
        assert_eq!(
            flagged.len(),
            2,
            "only two scents really changed, but this many tiles were flagged"
        );
        assert_eq!(flagged, &[TileId(5), TileId(70)]);
        app.update();
        assert_eq!(app.world().resource::<Flagged>().0, [TileId(70)]);
    }

    #[test]
    fn rule_3_quiet_columns_are_skipped() {
        let mut world = World::new();
        let id = world.register_component::<Scent>();
        assert!(
            world.components().get_info(id).unwrap().summary_tick(),
            "`Scent` should keep a summary tick"
        );

        let (mut app, tiles) = colony(|_| 0);
        assert_eq!(copied(&mut app), 3, "the first map needs all three columns, whole");
        assert_eq!(copied(&mut app), 0, "nothing happened, so nothing should be copied");

        step_on(&mut app, &tiles[100..101]);
        assert_eq!(copied(&mut app), 1, "an ant walked in the garden, and only there");
        for scent in [4, 2, 1, 0] {
            assert_eq!(copied(&mut app), 1, "the garden scent just dropped to {scent}");
        }
        assert_eq!(copied(&mut app), 0, "the scent is gone and all is quiet again");

        step_on(&mut app, &[tiles[3], tiles[4], tiles[130]]);
        assert_eq!(copied(&mut app), 2, "ants in the tunnel and in the nursery");

        let (mut app, tiles) = colony(|_| 0);
        assert_eq!(copied(&mut app), 3);
        app.world_mut().get_mut::<Scent>(tiles[100]).unwrap().0 = 1;
        app.world_mut().despawn(tiles[100]);
        assert_eq!(
            copied(&mut app),
            1,
            "a garden tile changed and then caved in. No tile that is left has changed, but \
             the summary tick of the garden has: `redraw` should go by the summary tick"
        );
    }

    #[test]
    fn rule_4_the_trail_follows_the_strongest_scent() {
        let (mut app, tiles) = colony(|i| match i {
            20 => 40,
            90 | 150 => 60,
            _ => 2,
        });
        app.update();
        let trail = |app: &App| app.world().resource::<Trail>().0.clone();
        assert_eq!(
            trail(&app),
            [TileId(90), TileId(150), TileId(20)],
            "the scents are 30, 30 and 20; all other tiles have 1"
        );

        // Now 30, 30 and 20 will halve to 15, 15 and 10, but a trodden tile keeps 20 + 8.
        step_on(&mut app, &tiles[20..21]);
        app.update();
        assert_eq!(
            trail(&app),
            [TileId(20), TileId(90), TileId(150)],
            "the scents are now 28, 15 and 15"
        );
    }
}
