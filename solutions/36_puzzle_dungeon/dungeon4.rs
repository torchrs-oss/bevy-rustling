//! dungeon4 -- "The Floor Plan"
//!
//! The monsters have been standing around long enough. But to walk, they need answers.
//! Is there a wall? Who is standing there? Where is the hero? Each answer costs a query,
//! those queries conflict with each other, and hero and monsters need the same ones.
//!
//! This is what a parameter of your own is for. `Dungeon` bundles the queries and
//! answers the questions, and any system can simply ask for a `dungeon: Dungeon`. Look
//! at `hero_acts`, which uses it already: it hardly mentions the ECS any more.
//!
//! The query inside returns a type of your own as well, `Body`, so that the methods can
//! say `body.is_hero` instead of counting tuple fields. A `QueryData` that wants to write
//! has to say so with an extra attribute, `#[query_data(mutable)]`.
//!
//! One rule needs care. Monsters act one after the other, and the first one may block the
//! way for the next. So the order matters, but the order of a query is no order at all:
//! it depends on how the entities are stored. Ours is *reading order*: from top to
//! bottom, and from left to right in each row. `Pos` sorts that way.
//!
//! Bats are unpredictable, but the game is not: `Dice` always rolls the same numbers in
//! the same order, as long as everybody rolls in turn.
//!
//! Your mission: TODOs 1 to 4.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/system_param.rs
//! and https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_query_param.rs

// Map (search for `====`):
//   Stage 4: the floor plan (your work) -- `Dice`, `Body`, `Dungeon`, `Step`, the actors
//   Stage 1: things (done) -- components, relationships, `attack_power`, `pick_up`
//   Stage 2: blows (done) -- `Attack`, `Hit`, `Died` and their observers
//   Stage 3: turns (done) -- `Order`, `Turn`, `Phase`, `Outcome`, `run_turns`, `judge`
//   Given: `load_level`, `draw`, `give_orders`, `main`

use bevy::ecs::query::QueryData;
use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use std::collections::VecDeque;

// ==== Stage 4: the floor plan (your work) ====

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

/// A dice cup that always rolls the same numbers in the same order.
#[derive(Resource)]
struct Dice(u32);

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

// ==== Stage 1: things (done) ====

/// A tile. `y` grows downwards and comes first, so sorting gives reading order.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Pos {
    y: i32,
    x: i32,
}

#[derive(Component)]
struct Wall;

#[derive(Component)]
struct Stairs;

#[derive(Component, Debug, PartialEq)]
struct Hp(i32);

/// Damage dealt with bare hands (or teeth).
#[derive(Component)]
struct Strength(i32);

/// Anything alive.
#[derive(Component, Default)]
#[require(Hp(1), Strength(1))]
struct Actor;

#[derive(Component)]
#[require(Actor, Hp(10))]
struct Hero;

#[derive(Component)]
#[require(Actor, Hp(3), Strength(2))]
struct Goblin;

#[derive(Component)]
#[require(Actor)]
struct Bat;

/// Anything that fits into a backpack.
#[derive(Component, Default)]
struct Item;

/// Extra damage for whoever carries this.
#[derive(Component)]
struct Blade(i32);

/// Damage kept away from whoever wears this.
#[derive(Component)]
struct Armour(i32);

#[derive(Component)]
#[require(Item, Name::new("sword"), Blade(2))]
struct Sword;

#[derive(Component)]
#[require(Item, Name::new("leather"), Armour(1))]
struct Leather;

#[derive(Component)]
#[require(Item, Name::new("chainmail"), Armour(2))]
struct Chainmail;

#[derive(Component)]
#[require(Item, Name::new("amulet"))]
struct Amulet;

/// On an item: who carries it.
#[derive(Component)]
#[relationship(relationship_target = Backpack)]
struct HeldBy(Entity);

/// On an actor: all it carries. Despawned together with its owner.
#[derive(Component)]
#[relationship_target(relationship = HeldBy, linked_spawn)]
struct Backpack(Vec<Entity>);

/// On a piece of armour: who wears it.
#[derive(Component)]
#[relationship(relationship_target = Wears)]
struct WornBy(Entity);

/// On an actor: the one piece of armour it wears.
#[derive(Component)]
#[relationship_target(relationship = WornBy)]
struct Wears(Entity);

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

#[derive(Resource, Default)]
struct TurnCount(u32);

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq)]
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

fn main() {
    let mut app = App::new();
    app.add_plugins(dungeon_plugin);
    load_level(app.world_mut(), "#########\n#@/..#..#\n#.##...g#\n#..b..g.#\n#########\n");
    give_orders(app.world_mut(), ">.....");
    println!("{}", draw(app.world_mut()));
    for _ in 0..6 {
        app.update();
        println!("{}", draw(app.world_mut()));
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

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

    /// Lets the test ask the dungeon a few questions.
    fn ask<T: Send + Sync + 'static>(
        app: &mut App,
        question: impl Fn(Dungeon) -> T + Send + Sync + 'static,
    ) -> T {
        app.world_mut().run_system_once(move |dungeon: Dungeon| question(dungeon)).unwrap()
    }

    fn tile(x: i32, y: i32) -> Pos {
        Pos { x, y }
    }

    #[test]
    fn the_dungeon_answers() {
        let mut app = start("#@/.\n..g<\nb...");
        let world = app.world_mut();
        let hero = world.query_filtered::<Entity, With<Hero>>().single(world).unwrap();
        let goblin = world.query_filtered::<Entity, With<Goblin>>().single(world).unwrap();
        let bat = world.query_filtered::<Entity, With<Bat>>().single(world).unwrap();

        assert_eq!(ask(&mut app, |d| d.who_is_at(tile(1, 0))), Some(hero), "the hero is at (1, 0)");
        assert_eq!(
            ask(&mut app, |d| d.who_is_at(tile(2, 1))),
            Some(goblin),
            "a goblin is at (2, 1)"
        );
        assert_eq!(ask(&mut app, |d| d.who_is_at(tile(2, 0))), None, "a sword is not somebody");
        assert_eq!(ask(&mut app, |d| d.who_is_at(tile(0, 0))), None, "a wall is not somebody");
        assert!(!ask(&mut app, |d| d.is_walkable(tile(0, 0))), "nobody walks through walls");
        assert!(!ask(&mut app, |d| d.is_walkable(tile(2, 1))), "there is a goblin in the way");
        assert!(ask(&mut app, |d| d.is_walkable(tile(2, 0))), "items don't block the way");
        assert!(ask(&mut app, |d| d.is_walkable(tile(3, 1))), "stairs don't block the way");
        assert_eq!(ask(&mut app, |d| d.hero()), Some((hero, tile(1, 0))), "hero() finds the hero");
        assert_eq!(
            ask(&mut app, |d| d.monsters()),
            [(goblin, tile(2, 1)), (bat, tile(0, 2))],
            "all monsters, without the hero, in reading order"
        );
    }

    #[test]
    fn steps() {
        let mut app = start("#@.\n.g.");
        let (hero, _) = ask(&mut app, |d| d.hero()).expect("hero() should find the hero");
        let goblin =
            ask(&mut app, |d| d.who_is_at(tile(1, 1))).expect("who_is_at() should find the goblin");
        assert_eq!(ask(&mut app, move |mut d| d.step(hero, tile(0, 0))), Step::Blocked);
        assert_eq!(ask(&mut app, move |mut d| d.step(hero, tile(1, 1))), Step::Bumped(goblin));
        assert_eq!(ask(&mut app, |d| d.hero()), Some((hero, tile(1, 0))), "nothing has moved yet");
        assert_eq!(ask(&mut app, move |mut d| d.step(hero, tile(2, 0))), Step::Taken);
        assert_eq!(ask(&mut app, |d| d.hero()), Some((hero, tile(2, 0))), "this step was free");
    }

    #[test]
    fn goblins_give_chase() {
        let mut app = start("@....#\n.###.#\n....g#");
        play(&mut app, ".");
        let scene = "@....#\n.###.#\n...g.#\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "the hero is further away sideways, so step sideways first");
        play(&mut app, "....");
        let scene = "@....#\ng###.#\n.....#\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "four more steps, around the corner");
        play(&mut app, ".");
        let scene = "@....#\ng###.#\n.....#\nhp 8, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "bumping into the hero is an attack");
    }

    #[test]
    fn a_detour_when_the_way_is_blocked() {
        let mut app = start("...\n.#g\n@..");
        play(&mut app, ".");
        let scene = "...\n.#.\n@.g\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "a wall is in the way sideways, so the goblin goes down");

        let mut app = start(".gg..\n....@");
        play(&mut app, ".");
        let scene = "...g.\n.g..@\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "a goblin is in the way of the left one, so he goes down");
    }

    #[test]
    fn monsters_act_in_reading_order() {
        // Spawned from right to left on purpose.
        let mut app = start("@......#");
        for x in [5, 4] {
            app.world_mut().spawn((Goblin, tile(x, 0)));
        }
        play(&mut app, ".");
        let scene = "@..gg..#\nhp 10, carries [], wears nothing\n";
        assert_scene(
            &mut app,
            scene,
            "the left goblin goes first and makes room for the right one",
        );

        let mut app = start("......@");
        for x in [2, 1] {
            app.world_mut().spawn((Goblin, tile(x, 0)));
        }
        play(&mut app, ".");
        let scene = ".g.g..@\nhp 10, carries [], wears nothing\n";
        assert_scene(
            &mut app,
            scene,
            "the left goblin goes first, and finds the way still blocked",
        );
    }

    #[test]
    fn goblins_do_not_fight_each_other() {
        let mut app = start("@gg");
        play(&mut app, "..");
        let scene = "@gg\nhp 6, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "only the goblin next to the hero can attack him");
        let world = app.world_mut();
        for hp in world.query_filtered::<&Hp, With<Goblin>>().iter(world) {
            assert_eq!(hp, &Hp(3), "one goblin has bitten the other");
        }
    }

    #[test]
    fn bats_follow_the_dice() {
        let mut app = start("######\n#....#\n#....#\n#....#\n######\n#@####");
        // Spawned from bottom to top on purpose.
        let mut bats = [tile(1, 1), tile(4, 3)];
        for pos in [bats[1], bats[0]] {
            app.world_mut().spawn((Bat, pos));
        }
        let mut dice = Dice(7);
        app.insert_resource(Dice(7));
        for turn in 1..=30 {
            bats.sort();
            for i in 0..2 {
                let target = bats[i].step(COMPASS[dice.roll(4) as usize]);
                let room = (1..5).contains(&target.x) && (1..4).contains(&target.y);
                if room && !bats.contains(&target) {
                    bats[i] = target;
                }
            }
            play(&mut app, ".");
            let world = app.world_mut();
            let mut found: Vec<Pos> =
                world.query_filtered::<&Pos, With<Bat>>().iter(world).copied().collect();
            found.sort();
            let mut expected = bats;
            expected.sort();
            assert_eq!(found, expected, "turn {turn}: each bat, in reading order, rolls once");
        }
    }

    #[test]
    fn a_turn_is_still_a_turn() {
        let mut app = start("#####\n#@/g#\n#####");
        play(&mut app, "<");
        let scene = "#####\n#@g.#\n#####\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "the hero runs into a wall, the goblin comes closer");
        play(&mut app, ">>>");
        let scene = "#####\n#@!.#\n#####\nhp 6, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "three blows with bare fists, two bites in return");
    }
}
