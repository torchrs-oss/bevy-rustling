//! dungeon5 -- "The Way Out"
//!
//! It is late, the hero is in the middle of a fight, and you have to catch a train. The
//! dungeon needs a save game. And then somebody has to win it.
//!
//! A `DynamicWorld` is a snapshot of chosen entities and resources, taken by reflection.
//! It can be written into another world, where every entity gets a *new* id:
//!
//! ```ignore
//! let registry = world.resource::<AppTypeRegistry>().read();
//! let snapshot = DynamicWorldBuilder::from_world(world, &registry)
//!     .extract_entities(ids)      // an iterator of `Entity`
//!     .extract_resources()
//!     .build();
//! snapshot.write_to_world(&mut other_world, &mut EntityHashMap::default())?;
//! ```
//!
//! Four things to know before you trust it with your hero:
//!
//! * A type without `Reflect` and `#[reflect(Component)]` (or `#[reflect(Resource)]`) is
//!   left out *silently*.
//! * Relationship hooks do not run while a snapshot is written. Both halves of a
//!   relationship have to be in it: `HeldBy` alone would give you an empty backpack. The
//!   entity ids inside them are translated to the new ones for you.
//! * Systems and observers are not data. They come from `dungeon_plugin`, as always.
//! * New ids mean a new query order. Our monsters act in reading order, not in query
//!   order, and so a restored game really continues in exactly the same way.
//!
//! The snapshot must hold everything the future depends on, and that includes the dice.
//! `Orders` stays out: it belongs to the player, not to the dungeon.
//!
//! Your mission: TODOs 1 to 3. The last test then plays a whole run to victory, twice:
//! once in one go, and once saved halfway and finished in a brand new app.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/scene/world_serialization.rs

// Map (search for `====`):
//   Stage 5: the save game (your work) -- relationships and `Dice`, `save`, `restore`
//   Stage 1: things (done) -- components, `attack_power`, `pick_up`
//   Stage 2: blows (done) -- `Attack`, `Hit`, `Died` and their observers
//   Stage 3: turns (done) -- `Order`, `Turn`, `Phase`, `Outcome`, `run_turns`, `judge`
//   Stage 4: the floor plan (done) -- `Dice::roll`, `Body`, `Dungeon`, `Step`, the actors
//   Given: `load_level`, `draw`, `give_orders`, `main`

use bevy::ecs::entity::EntityHashMap;
use bevy::ecs::query::QueryData;
use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::world_serialization::{DynamicWorld, DynamicWorldBuilder};
use std::collections::VecDeque;

// ==== Stage 5: the save game (your work) ====

/// On an item: who carries it.
#[derive(Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = Backpack)]
struct HeldBy(Entity);

/// On an actor: all it carries. Despawned together with its owner.
#[derive(Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = HeldBy, linked_spawn)]
struct Backpack(Vec<Entity>);

/// On a piece of armour: who wears it.
#[derive(Component, Reflect)]
#[reflect(Component)]
#[relationship(relationship_target = Wears)]
struct WornBy(Entity);

/// On an actor: the one piece of armour it wears.
#[derive(Component, Reflect)]
#[reflect(Component)]
#[relationship_target(relationship = WornBy)]
struct Wears(Entity);

/// A dice cup that always rolls the same numbers in the same order.
#[derive(Resource, Reflect)]
#[reflect(Resource)]
struct Dice(u32);

/// Takes a snapshot of every `Piece`, and of the three resources that belong to the run.
fn save(world: &mut World) -> DynamicWorld {
    let mut pieces = world.query_filtered::<Entity, With<Piece>>();
    let registry = world.resource::<AppTypeRegistry>().read();
    DynamicWorldBuilder::from_world(world, &registry)
        .deny_all_resources()
        .allow_resource::<TurnCount>()
        .allow_resource::<Outcome>()
        .allow_resource::<Dice>()
        .extract_entities(pieces.iter(world))
        .extract_resources()
        .build()
}

/// Replaces the dungeon in `world`, if there is one, with the one from the snapshot.
fn restore(world: &mut World, snapshot: &DynamicWorld) {
    world.despawn_all::<With<Piece>>();
    snapshot.write_to_world(world, &mut EntityHashMap::default()).unwrap();
}

// ==== Stage 1: things (done) ====

/// A tile. `y` grows downwards and comes first, so sorting gives reading order.
#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[reflect(Component)]
struct Pos {
    y: i32,
    x: i32,
}

/// Everything that makes up the dungeon, and therefore everything worth saving.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
struct Piece;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Piece)]
struct Wall;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Piece)]
struct Stairs;

#[derive(Component, Reflect, Debug, PartialEq)]
#[reflect(Component)]
struct Hp(i32);

/// Damage dealt with bare hands (or teeth).
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Strength(i32);

/// Anything alive.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
#[require(Piece, Hp(1), Strength(1))]
struct Actor;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Actor, Hp(10))]
struct Hero;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Actor, Hp(3), Strength(2))]
struct Goblin;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Actor)]
struct Bat;

/// Anything that fits into a backpack.
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
#[require(Piece)]
struct Item;

/// Extra damage for whoever carries this.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Blade(i32);

/// Damage kept away from whoever wears this.
#[derive(Component, Reflect)]
#[reflect(Component)]
struct Armour(i32);

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Item, Name::new("sword"), Blade(2))]
struct Sword;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Item, Name::new("leather"), Armour(1))]
struct Leather;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Item, Name::new("chainmail"), Armour(2))]
struct Chainmail;

#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(Item, Name::new("amulet"))]
struct Amulet;

/// Strength plus the best blade in the pack.
fn attack_power(strength: &Strength, pack: Option<&Backpack>, blades: &Query<&Blade>) -> i32 {
    let carried = pack.into_iter().flat_map(|pack| pack.0.iter());
    let best = carried.filter_map(|item| blades.get(*item).ok()).map(|blade| blade.0).max();
    strength.0 + best.unwrap_or(0)
}

/// The hero grabs whatever lies on the same tile.
fn pick_up(
    mut commands: Commands,
    hero: Single<(Entity, &Pos, Option<&Wears>), With<Hero>>,
    floor: Query<(Entity, &Pos), With<Item>>,
    armour: Query<&Armour>,
) {
    let (hero, here, wears) = hero.into_inner();
    let worn = wears.and_then(|wears| armour.get(wears.0).ok());
    let mut best = worn.map_or(0, |armour| armour.0);
    for (item, pos) in &floor {
        if pos != here {
            continue;
        }
        commands.entity(item).remove::<Pos>().insert(HeldBy(hero));
        if let Ok(found) = armour.get(item)
            && found.0 > best
        {
            best = found.0;
            commands.entity(item).insert(WornBy(hero));
        }
    }
}

// ==== Stage 2: blows (done) ====

#[derive(Event)]
struct Attack {
    by: Entity,
    on: Entity,
}

/// Lands on a piece of armour, or on an actor who wears none.
#[derive(EntityEvent)]
#[entity_event(propagate = &'static WornBy, auto_propagate)]
struct Hit {
    entity: Entity,
    damage: i32,
}

/// Triggered on an actor at the moment its last hit point is gone.
#[derive(EntityEvent)]
struct Died {
    entity: Entity,
}

/// Somebody swings at somebody.
fn on_attack(
    attack: On<Attack>,
    mut commands: Commands,
    attackers: Query<(&Strength, Option<&Backpack>)>,
    blades: Query<&Blade>,
    wearers: Query<&Wears>,
) {
    let Ok((strength, pack)) = attackers.get(attack.by) else { return };
    let damage = attack_power(strength, pack, &blades);
    let entity = wearers.get(attack.on).map_or(attack.on, |wears| wears.0);
    commands.trigger(Hit { entity, damage });
}

/// Runs when a hit lands on something, and does its work if that is armour.
fn absorb(mut hit: On<Hit>, armour: Query<&Armour>) {
    let Ok(armour) = armour.get(hit.entity) else { return };
    hit.damage -= armour.0;
    if hit.damage <= 0 {
        hit.propagate(false);
    }
}

/// Runs when a hit lands on something, and does its work if that is a living body.
fn wound(hit: On<Hit>, mut commands: Commands, mut bodies: Query<&mut Hp>) {
    let Ok(mut hp) = bodies.get_mut(hit.entity) else { return };
    hp.0 -= hit.damage;
    if hp.0 <= 0 {
        commands.trigger(Died { entity: hit.entity });
    }
}

/// Leaves the loot behind.
fn die(died: On<Died>, mut commands: Commands, bodies: Query<(&Pos, Option<&Backpack>)>) {
    let Ok((pos, pack)) = bodies.get(died.entity) else { return };
    for item in pack.into_iter().flat_map(|pack| pack.0.iter()) {
        commands.entity(*item).remove::<(HeldBy, WornBy)>().insert(*pos);
    }
    commands.entity(died.entity).despawn();
}

// ==== Stage 3: turns (done) ====

#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {
    Up,
    Down,
    Left,
    Right,
    Wait,
}

/// What the player wants, oldest first.
#[derive(Resource, Default)]
struct Orders(VecDeque<Order>);

/// The order that the hero follows in this turn.
#[derive(Resource)]
struct CurrentOrder(Order);

#[derive(Resource)]
struct TurnsPerFrame(u32);

#[derive(Resource, Reflect, Default)]
#[reflect(Resource)]
struct TurnCount(u32);

#[derive(Resource, Reflect, Default, Debug, Clone, Copy, PartialEq)]
#[reflect(Resource)]
enum Outcome {
    #[default]
    Playing,
    Won,
    Lost,
}

/// One turn of the game. Not one frame!
#[derive(ScheduleLabel, Debug, Clone, PartialEq, Eq, Hash)]
struct Turn;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum Phase {
    Hero,
    Monsters,
    End,
}

impl Pos {
    fn step(self, order: Order) -> Pos {
        let Pos { x, y } = self;
        match order {
            Order::Up => Pos { x, y: y - 1 },
            Order::Down => Pos { x, y: y + 1 },
            Order::Left => Pos { x: x - 1, y },
            Order::Right => Pos { x: x + 1, y },
            Order::Wait => self,
        }
    }
}

/// Lets the player's orders happen, a few turns per frame.
fn run_turns(world: &mut World) {
    for _ in 0..world.resource::<TurnsPerFrame>().0 {
        if *world.resource::<Outcome>() != Outcome::Playing {
            return;
        }
        let Some(order) = world.resource_mut::<Orders>().0.pop_front() else { return };
        world.insert_resource(CurrentOrder(order));
        world.run_schedule(Turn);
    }
}

fn count_turn(mut turns: ResMut<TurnCount>) {
    turns.0 += 1;
}

fn judge(
    mut outcome: ResMut<Outcome>,
    hero: Option<Single<(Entity, &Pos), With<Hero>>>,
    stairs: Query<&Pos, With<Stairs>>,
    amulets: Query<&HeldBy, With<Amulet>>,
) {
    let Some(hero) = hero else {
        *outcome = Outcome::Lost;
        return;
    };
    let (hero, here) = hero.into_inner();
    if stairs.iter().any(|pos| pos == here) && amulets.iter().any(|holder| holder.0 == hero) {
        *outcome = Outcome::Won;
    }
}

// ==== Stage 4: the floor plan (done) ====

/// The four ways a bat can flutter.
const COMPASS: [Order; 4] = [Order::Up, Order::Down, Order::Left, Order::Right];

impl Pos {
    /// The steps that lead closer to `target`, the most useful one first.
    fn steps_towards(self, target: Pos) -> Vec<Pos> {
        let (dx, dy) = (target.x - self.x, target.y - self.y);
        let sideways = (dx != 0).then(|| Pos { x: self.x + dx.signum(), ..self });
        let vertical = (dy != 0).then(|| Pos { y: self.y + dy.signum(), ..self });
        let steps = if dx.abs() >= dy.abs() { [sideways, vertical] } else { [vertical, sideways] };
        steps.into_iter().flatten().collect()
    }
}

impl Dice {
    /// A number from 0 up to, but not including, `sides`.
    fn roll(&mut self, sides: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 16) % sides
    }
}

/// What the dungeon knows about an actor.
#[derive(QueryData)]
#[query_data(mutable)]
struct Body {
    entity: Entity,
    pos: &'static mut Pos,
    is_hero: Has<Hero>,
}

/// One parameter that answers every question about the floor plan.
#[derive(SystemParam)]
struct Dungeon<'w, 's> {
    walls: Query<'w, 's, &'static Pos, (With<Wall>, Without<Actor>)>,
    bodies: Query<'w, 's, Body, With<Actor>>,
}

/// How an attempt to step onto a tile ended.
#[derive(Debug, PartialEq)]
enum Step {
    Taken,
    Bumped(Entity),
    Blocked,
}

impl Dungeon<'_, '_> {
    /// The actor on this tile, if any.
    fn who_is_at(&self, tile: Pos) -> Option<Entity> {
        self.bodies.iter().find(|body| *body.pos == tile).map(|body| body.entity)
    }

    /// No wall here, and nobody in the way.
    fn is_walkable(&self, tile: Pos) -> bool {
        !self.walls.iter().any(|wall| *wall == tile) && self.who_is_at(tile).is_none()
    }

    /// The hero and where he is, as long as he lives.
    fn hero(&self) -> Option<(Entity, Pos)> {
        self.bodies.iter().find(|body| body.is_hero).map(|body| (body.entity, *body.pos))
    }

    /// All other actors and where they are, in reading order (sorted by `Pos`).
    fn monsters(&self) -> Vec<(Entity, Pos)> {
        let monsters = self.bodies.iter().filter(|body| !body.is_hero);
        let mut monsters: Vec<_> = monsters.map(|body| (body.entity, *body.pos)).collect();
        monsters.sort_by_key(|(_, pos)| *pos);
        monsters
    }

    /// Moves `who` to a tile if it is walkable. Otherwise nothing moves.
    fn step(&mut self, who: Entity, to: Pos) -> Step {
        if let Some(other) = self.who_is_at(to) {
            return Step::Bumped(other);
        }
        if !self.is_walkable(to) {
            return Step::Blocked;
        }
        if let Ok(mut body) = self.bodies.get_mut(who) {
            *body.pos = to;
        }
        Step::Taken
    }
}

/// Walks, or attacks whoever is in the way.
fn hero_acts(order: Res<CurrentOrder>, mut dungeon: Dungeon, mut commands: Commands) {
    let Some((hero, here)) = dungeon.hero() else { return };
    if order.0 == Order::Wait {
        return;
    }
    if let Step::Bumped(monster) = dungeon.step(hero, here.step(order.0)) {
        commands.trigger(Attack { by: hero, on: monster });
    }
}

fn monsters_act(
    mut dungeon: Dungeon,
    mut dice: ResMut<Dice>,
    mut commands: Commands,
    bats: Query<(), With<Bat>>,
) {
    let Some((hero, target)) = dungeon.hero() else { return };
    for (monster, here) in dungeon.monsters() {
        let wishes = if bats.contains(monster) {
            vec![here.step(COMPASS[dice.roll(4) as usize])]
        } else {
            here.steps_towards(target)
        };
        for tile in wishes {
            match dungeon.step(monster, tile) {
                Step::Taken => break,
                Step::Bumped(other) if other == hero => {
                    commands.trigger(Attack { by: monster, on: hero });
                    break;
                }
                _ => {}
            }
        }
    }
}

fn dungeon_plugin(app: &mut App) {
    app.init_schedule(Turn)
        .init_resource::<Orders>()
        .init_resource::<TurnCount>()
        .init_resource::<Outcome>()
        .insert_resource(TurnsPerFrame(1))
        .insert_resource(Dice(2026))
        .edit_schedule(Turn, |schedule| {
            schedule.set_build_settings(ScheduleBuildSettings {
                ambiguity_detection: LogLevel::Error,
                ..default()
            });
        })
        .configure_sets(Turn, (Phase::Hero, Phase::Monsters, Phase::End).chain())
        .add_systems(Turn, (hero_acts, pick_up).chain().in_set(Phase::Hero))
        .add_systems(Turn, monsters_act.in_set(Phase::Monsters))
        .add_systems(Turn, (count_turn, judge).in_set(Phase::End))
        .add_systems(Update, run_turns)
        .add_observer(on_attack)
        .add_observer(absorb)
        .add_observer(wound)
        .add_observer(die);
}

// ==== Given (no bugs here) ====

/// Builds a dungeon from its picture.
fn load_level(world: &mut World, level: &str) {
    for (y, row) in level.lines().enumerate() {
        for (x, symbol) in row.chars().enumerate() {
            let pos = Pos { x: x as i32, y: y as i32 };
            match symbol {
                '#' => drop(world.spawn((Wall, pos))),
                '<' => drop(world.spawn((Stairs, pos))),
                '@' => drop(world.spawn((Hero, pos))),
                'b' => drop(world.spawn((Bat, pos))),
                'g' => drop(world.spawn((Goblin, pos))),
                // The goblin chief wears leather, and has something that isn't his.
                'G' => {
                    let chief = world.spawn((Goblin, Hp(4), Strength(3), pos)).id();
                    world.spawn((Leather, HeldBy(chief), WornBy(chief)));
                    world.spawn((Amulet, HeldBy(chief)));
                }
                '/' => drop(world.spawn((Sword, pos))),
                'l' => drop(world.spawn((Leather, pos))),
                'm' => drop(world.spawn((Chainmail, pos))),
                '"' => drop(world.spawn((Amulet, pos))),
                _ => {}
            }
        }
    }
}

/// Draws the dungeon and lists what the hero has. `!` is an item, and `?` is something
/// that has a `Pos` but is no known thing (an item that is not an `Item` yet, say).
fn draw(world: &mut World) -> String {
    let mut picture = std::collections::BTreeMap::new();
    let mut things = world.query::<(
        &Pos,
        (Has<Wall>, Has<Stairs>, Has<Item>),
        (Has<Hero>, Has<Goblin>, Has<Bat>),
    )>();
    for (pos, (wall, stairs, item), (hero, goblin, bat)) in things.iter(world) {
        let (layer, symbol) = match () {
            _ if hero => (3, '@'),
            _ if goblin => (3, 'g'),
            _ if bat => (3, 'b'),
            _ if item => (2, '!'),
            _ if stairs => (1, '<'),
            _ if wall => (0, '#'),
            _ => (4, '?'),
        };
        let top = picture.entry(*pos).or_insert((layer, symbol));
        *top = (*top).max((layer, symbol));
    }
    let width = picture.keys().map(|pos| pos.x + 1).max().unwrap_or(0);
    let height = picture.keys().map(|pos| pos.y + 1).max().unwrap_or(0);
    let mut text = String::new();
    for y in 0..height {
        text.extend((0..width).map(|x| picture.get(&Pos { x, y }).map_or('.', |top| top.1)));
        text.push('\n');
    }
    let mut heroes = world.query_filtered::<(&Hp, Option<&Backpack>, Option<&Wears>), With<Hero>>();
    if let Ok((hp, pack, worn)) = heroes.single(world) {
        let name = |item: Entity| world.get::<Name>(item).map_or("?", |name| name.as_str());
        let mut pack: Vec<&str> =
            pack.into_iter().flat_map(|pack| pack.0.iter().copied()).map(name).collect();
        pack.sort();
        let worn = worn.map_or("nothing", |worn| name(worn.0));
        text += &format!("hp {}, carries {pack:?}, wears {worn}\n", hp.0);
    }
    text
}

/// Turns `^ v < >` and `.` (wait) into orders.
fn give_orders(world: &mut World, orders: &str) {
    let orders = orders.chars().map(|symbol| match symbol {
        '^' => Order::Up,
        'v' => Order::Down,
        '<' => Order::Left,
        '>' => Order::Right,
        _ => Order::Wait,
    });
    world.resource_mut::<Orders>().0.extend(orders);
}

const LEVEL: &str = "\
##########
#@..#...<#
#...#.##.#
#/..g..b.#
#...##.#.#
#m..#..G.#
##########
";

fn main() {
    let mut app = App::new();
    app.add_plugins(dungeon_plugin);
    load_level(app.world_mut(), LEVEL);
    // Your turn, hero! (Does anybody get out in fewer turns?)
    give_orders(app.world_mut(), "vv>vv^^>>>>>>vvv^>>^^");
    println!("{}", draw(app.world_mut()));
    while !app.world().resource::<Orders>().0.is_empty() {
        app.update();
        println!("{}", draw(app.world_mut()));
        if app.world().resource::<Outcome>() != &Outcome::Playing {
            break;
        }
    }
    println!("{:?}", app.world().resource::<Outcome>());
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn start(level: &str) -> App {
        let mut app = App::new();
        app.add_plugins(dungeon_plugin);
        load_level(app.world_mut(), level);
        app
    }

    #[track_caller]
    fn assert_scene(app: &mut App, expected: &str, rule: &str) {
        let actual = draw(app.world_mut());
        assert!(
            actual == expected,
            "{rule}\n\nexpected:\n{expected}\nbut the dungeon is:\n{actual}"
        );
    }

    /// Gives one order per frame.
    fn play(app: &mut App, orders: &str) {
        for order in orders.chars() {
            give_orders(app.world_mut(), &order.to_string());
            app.update();
        }
    }

    const DEEP: &str = "\
##########
#@..#...<#
#...#.##.#
#/..g..b.#
#...##.#.#
#m..#..G.#
##########
";
    const RUN: &str = "vv>vv^^>>>>>>vvv^>>^^";

    /// Everything a player could notice, and a few things only the game knows.
    fn state(app: &mut App) -> String {
        let scene = draw(app.world_mut());
        let world = app.world_mut();
        let mut bodies: Vec<(Pos, i32, Option<String>)> = Vec::new();
        for (pos, hp, wears) in world.query::<(&Pos, &Hp, Option<&Wears>)>().iter(world) {
            let armour = wears.and_then(|wears| world.get::<Name>(wears.0));
            bodies.push((*pos, hp.0, armour.map(|name| name.to_string())));
        }
        bodies.sort();
        let pieces = world.query_filtered::<(), With<Piece>>().iter(world).count();
        format!(
            "{scene}bodies: {bodies:?}\nturn {}, dice {}, {:?}, {pieces} pieces\n",
            world.resource::<TurnCount>().0,
            world.resource::<Dice>().0,
            world.resource::<Outcome>(),
        )
    }

    #[track_caller]
    fn assert_same(original: &mut App, restored: &mut App, when: &str) {
        let (original, restored) = (state(original), state(restored));
        assert!(
            original == restored,
            "{when}, the restored game differs.\n\nThe original:\n{original}\nThe restored one:\n{restored}"
        );
    }

    fn new_app() -> App {
        start("")
    }

    #[test]
    fn a_snapshot_forgets_nothing() {
        let mut original = start(DEEP);
        play(&mut original, &RUN[..9]);
        let snapshot = save(original.world_mut());
        let mut restored = new_app();
        // A few strangers, so that the entity ids cannot be the same by accident.
        restored.world_mut().spawn_batch((0..50).map(|n| Name::new(format!("stranger {n}"))));
        restore(restored.world_mut(), &snapshot);
        assert_same(&mut original, &mut restored, "right after restoring");
    }

    #[test]
    fn both_ends_of_every_relationship_are_restored() {
        let mut original = start("@G");
        let snapshot = save(original.world_mut());
        let mut app = new_app();
        app.world_mut().spawn_batch((0..50).map(|n| Name::new(format!("stranger {n}"))));
        restore(app.world_mut(), &snapshot);
        let world = app.world_mut();
        let chief = world.query_filtered::<Entity, With<Goblin>>().single(world);
        let chief = chief.expect("the chief should be in the snapshot");
        let leather = world.query_filtered::<Entity, With<Leather>>().single(world).unwrap();
        let amulet = world.query_filtered::<Entity, With<Amulet>>().single(world).unwrap();
        assert_eq!(world.get::<HeldBy>(amulet).map(|held| held.0), Some(chief), "HeldBy is wrong");
        assert_eq!(world.get::<WornBy>(leather).map(|worn| worn.0), Some(chief), "WornBy is wrong");
        assert_eq!(world.get::<Wears>(chief).map(|wears| wears.0), Some(leather), "Wears is wrong");
        let mut pack = world.get::<Backpack>(chief).map_or(vec![], |pack| pack.0.clone());
        pack.sort();
        let mut expected = vec![leather, amulet];
        expected.sort();
        assert_eq!(pack, expected, "the Backpack is wrong");
    }

    #[test]
    fn restoring_replaces_the_old_dungeon() {
        let mut app = start(DEEP);
        play(&mut app, "vv>");
        let before = state(&mut app);
        let snapshot = save(app.world_mut());
        play(&mut app, "vv^^>>");
        assert_ne!(state(&mut app), before);
        for _ in 0..2 {
            restore(app.world_mut(), &snapshot);
            let after = state(&mut app);
            assert!(after == before, "expected the saved game:\n{before}\nbut got:\n{after}");
        }
    }

    #[test]
    fn only_the_run_is_saved() {
        let mut original = start("@.");
        original.world_mut().spawn(Name::new("not a piece of the dungeon"));
        original.insert_resource(TurnsPerFrame(5));
        give_orders(original.world_mut(), ">");
        let snapshot = save(original.world_mut());
        assert_eq!(snapshot.entities.len(), 1, "only the hero is a `Piece` here");
        assert_eq!(snapshot.resources.len(), 3, "TurnCount, Outcome and Dice, and nothing else");
    }

    #[test]
    fn the_same_future() {
        let mut original = start("########\n#@....b#\n#.b..b.#\n#..b...#\n#g....g#\n########\n");
        play(&mut original, "...");
        let snapshot = save(original.world_mut());
        let mut restored = new_app();
        restore(restored.world_mut(), &snapshot);
        for turn in 1..=20 {
            play(&mut original, ".");
            play(&mut restored, ".");
            assert_same(&mut original, &mut restored, &format!("{turn} turns after restoring"));
        }
    }

    #[test]
    fn the_way_out() {
        // Once in one go...
        let mut original = start(DEEP);
        play(&mut original, RUN);
        let end = "##########\n#...#...@#\n#...#.##.#\n#........#\n#...##.#.#\n#...#....#\n\
                   ##########\nhp 9, carries [\"amulet\", \"chainmail\", \"leather\", \"sword\"], \
                   wears chainmail\n";
        assert_scene(&mut original, end, "the hero should be on the stairs with all the loot");
        assert_eq!(original.world().resource::<Outcome>(), &Outcome::Won, "that is a victory");

        // ...and once with a break, wherever the train happens to leave.
        for halfway in 1..RUN.len() {
            let mut first_half = start(DEEP);
            play(&mut first_half, &RUN[..halfway]);
            let snapshot = save(first_half.world_mut());
            drop(first_half);

            let mut second_half = new_app();
            restore(second_half.world_mut(), &snapshot);
            play(&mut second_half, &RUN[halfway..]);
            assert_same(&mut original, &mut second_half, &format!("saved after turn {halfway}"));
        }
    }
}
