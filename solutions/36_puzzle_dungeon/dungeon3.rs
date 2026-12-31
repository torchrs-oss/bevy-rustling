//! dungeon3 -- "One Turn at a Time"
//!
//! In a turn-based dungeon nothing moves until the hero does. That is a different clock
//! from the frames of `Update`: while the player thinks, a thousand frames go by without
//! a turn, and when a replay runs at full speed, one frame holds many turns.
//!
//! So a turn gets a schedule of its own, and an exclusive system in `Update` decides
//! when to run it, and how often:
//!
//! ```text
//! Update:  run_turns --> Turn --> Turn --> Turn      (one per order, up to a limit)
//!                         |
//!                         Phase::Hero -> Phase::Monsters -> Phase::End
//! ```
//!
//! The order inside a turn is a rule of the game. Attacks are commands, and they are
//! carried out between the phases: a goblin that dies in `Phase::Hero` no longer bites in
//! `Phase::Monsters`. If the order were left to luck, so would be the hero's life.
//!
//! You can have Bevy watch over that. With `ambiguity_detection: LogLevel::Error` in its
//! `ScheduleBuildSettings`, a schedule refuses to run as soon as two of its systems touch
//! the same data without a fixed order. The next person who adds a system to `Turn` and
//! forgets the phase will hear about it at once.
//!
//! Your mission: TODOs 1 to 3. `hero_acts` and `monsters_act` are given.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_schedule.rs
//! and https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/nondeterministic_system_order.rs

// Map (search for `====`):
//   Stage 3: turns (your work) -- `Order`, `Turn`, `Phase`, `Outcome`, `run_turns`, `judge`
//   Stage 1: things (done) -- components, relationships, `attack_power`, `pick_up`
//   Stage 2: blows (done) -- `Attack`, `Hit`, `Died` and their observers
//   Given: `load_level`, `draw`, `give_orders`, `main`

use bevy::ecs::schedule::{LogLevel, ScheduleBuildSettings, ScheduleLabel};
use bevy::prelude::*;
use std::collections::VecDeque;

// ==== Stage 3: turns (your work) ====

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

/// Walks, or attacks whoever is in the way.
fn hero_acts(
    order: Res<CurrentOrder>,
    mut commands: Commands,
    hero: Single<(Entity, &mut Pos), With<Hero>>,
    others: Query<(Entity, &Pos), (With<Actor>, Without<Hero>)>,
    walls: Query<&Pos, (With<Wall>, Without<Hero>)>,
) {
    let (hero, mut here) = hero.into_inner();
    let target = here.step(order.0);
    if let Some((monster, _)) = others.iter().find(|(_, pos)| **pos == target) {
        commands.trigger(Attack { by: hero, on: monster });
    } else if !walls.iter().any(|wall| *wall == target) {
        *here = target;
    }
}

/// The monsters cannot walk yet, but they can bite whoever stands next to them.
fn monsters_act(
    mut commands: Commands,
    hero: Single<(Entity, &Pos), With<Hero>>,
    monsters: Query<(Entity, &Pos), (With<Actor>, Without<Hero>)>,
) {
    let (hero, target) = *hero;
    for (monster, here) in &monsters {
        if (here.x - target.x).abs() + (here.y - target.y).abs() == 1 {
            commands.trigger(Attack { by: monster, on: hero });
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

fn dungeon_plugin(app: &mut App) {
    app.init_schedule(Turn)
        .init_resource::<Orders>()
        .init_resource::<TurnCount>()
        .init_resource::<Outcome>()
        .insert_resource(TurnsPerFrame(1))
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
    load_level(app.world_mut(), "########\n#@/.G.<#\n########\n");
    give_orders(app.world_mut(), ">>>>>>>");
    println!("{}", draw(app.world_mut()));
    for _ in 0..7 {
        app.update();
        println!("{}", draw(app.world_mut()));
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

    fn outcome(app: &App) -> Outcome {
        *app.world().resource::<Outcome>()
    }

    fn turns(app: &App) -> u32 {
        app.world().resource::<TurnCount>().0
    }

    #[test]
    fn turns_are_not_frames() {
        let mut app = start("@......#");
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(turns(&app), 0, "no orders, no turns");
        give_orders(app.world_mut(), ">>>>>");
        app.update();
        assert_eq!(turns(&app), 1, "one turn per frame, unless TurnsPerFrame says otherwise");
        app.world_mut().resource_mut::<TurnsPerFrame>().0 = 3;
        app.update();
        assert_eq!(turns(&app), 4, "with TurnsPerFrame(3), three more turns fit into this frame");
        let scene = "....@..#\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "four orders to the right have been carried out");
        app.update();
        assert_eq!(turns(&app), 5, "only one order was left");
    }

    #[test]
    fn orders_are_followed_in_the_order_given() {
        let mut app = start("@...#\n.##.#\n....#");
        app.world_mut().resource_mut::<TurnsPerFrame>().0 = 10;
        give_orders(app.world_mut(), ">>>vv<");
        app.update();
        let scene = "....#\n.##.#\n..@.#\nhp 10, carries [], wears nothing\n";
        assert_scene(&mut app, scene, "three to the right, two down, one to the left");
    }

    #[test]
    fn the_hero_strikes_first() {
        let mut app = start("@/g#");
        play(&mut app, ">");
        let scene = ".@g#\nhp 8, carries [\"sword\"], wears nothing\n";
        assert_scene(
            &mut app,
            scene,
            "the hero takes the sword, then the goblin next to him bites",
        );
        play(&mut app, ">");
        let scene = ".@.#\nhp 8, carries [\"sword\"], wears nothing\n";
        assert_scene(&mut app, scene, "a goblin that dies in Phase::Hero cannot bite any more");
    }

    #[test]
    fn victory_needs_the_amulet() {
        let mut app = start("\".@<.");
        app.world_mut().resource_mut::<TurnsPerFrame>().0 = 100;
        give_orders(app.world_mut(), ">");
        app.update();
        assert_eq!(outcome(&app), Outcome::Playing, "leaving without the amulet is no victory");
        give_orders(app.world_mut(), "<<<>>>>>>");
        app.update();
        assert_eq!(outcome(&app), Outcome::Won, "back on the stairs with the amulet: that's it");
        assert_eq!(
            turns(&app),
            7,
            "after the victory there are no more turns, not even in this frame"
        );
    }

    #[test]
    fn somebody_elses_amulet_does_not_count() {
        let mut app = start("@<..G");
        play(&mut app, ">");
        assert_eq!(outcome(&app), Outcome::Playing, "the amulet is still in the chief's pack");
    }

    #[test]
    fn defeat() {
        let mut app = start("g@g");
        play(&mut app, "...");
        assert_eq!(outcome(&app), Outcome::Lost, "three turns between two goblins are too many");
        play(&mut app, "...");
        assert_eq!(turns(&app), 3, "after the defeat there are no more turns");
    }

    /// Takes the `Turn` schedule out of the app, adds a system or two, and builds it.
    fn builds(add: impl FnOnce(&mut Schedule)) -> bool {
        let mut app = start("@");
        let mut turn = app.world_mut().resource_mut::<Schedules>().remove(Turn).unwrap();
        add(&mut turn);
        turn.initialize(app.world_mut()).is_ok()
    }

    #[test]
    fn the_order_of_a_turn_is_guarded() {
        fn meddle(mut turns: ResMut<TurnCount>) {
            turns.0 += 0;
        }
        fn peek(_: Query<&Pos, With<Hero>>) {}
        assert!(builds(|_| {}), "Turn should be free of ambiguities");
        assert!(
            !builds(|turn| drop(turn.add_systems(meddle))),
            "a system without a phase changes the TurnCount: building Turn should be an error"
        );
        assert!(builds(|turn| drop(turn.add_systems(peek.in_set(Phase::Monsters)))));
        assert!(
            builds(|turn| drop(turn.add_systems(meddle.in_set(Phase::Hero)))),
            "Phase::Hero should be over before Phase::End begins"
        );
    }
}
