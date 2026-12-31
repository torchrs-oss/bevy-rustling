//! dungeon2 -- "It Hit My Armour First"
//!
//! The dungeon is furnished, but everybody in it is immortal. Time for some violence,
//! as a chain of events:
//!
//! ```text
//! Attack { by, on } --> Hit on the armour --(travels on)--> Hit on the wearer --> Died
//!                       the armour absorbs a part           hit points go down    loot!
//! ```
//!
//! In the chapter on observers a strike travelled from child to parent. An entity event
//! can follow *any* relationship, if you name the component that points onwards:
//!
//! ```ignore
//! #[derive(EntityEvent)]
//! #[entity_event(propagate = &'static ChildOf, auto_propagate)]
//! ```
//!
//! Our armour is not a child of the hero, it is `WornBy` the hero. The observers here are
//! global: each one runs at every stop of the journey, so each first has to look whether
//! this stop is any of its business.
//!
//! Then there is the loot. A pack is despawned together with its owner. Very tidy, but
//! the hero would like to *have* the amulet that the goblin chief carries around.
//!
//! Your mission: TODOs 1 to 5. The observers are already registered.
//!
//! Further reading:
//! https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/observer_propagation.rs

// Map (search for `====`):
//   Stage 2: blows (your work) -- `Attack`, `Hit`, `Died` and their observers
//   Stage 1: things (done) -- components, relationships, `attack_power`, `pick_up`
//   Given: `load_level`, `draw`, `main`

use bevy::prelude::*;

// ==== Stage 2: blows (your work) ====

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

fn dungeon_plugin(app: &mut App) {
    app.add_systems(Update, pick_up)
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

fn main() {
    let mut app = App::new();
    app.add_plugins(dungeon_plugin);
    load_level(app.world_mut(), "#####\n#@G.#\n#####\n");
    let world = app.world_mut();
    let hero = world.query_filtered::<Entity, With<Hero>>().single(world).unwrap();
    let chief = world.query_filtered::<Entity, With<Goblin>>().single(world).unwrap();
    world.spawn((Sword, HeldBy(hero)));
    for _ in 0..2 {
        println!("{}", draw(app.world_mut()));
        app.world_mut().trigger(Attack { by: hero, on: chief });
        app.world_mut().trigger(Attack { by: chief, on: hero });
        app.update();
    }
    println!("{}", draw(app.world_mut()));
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    /// Every stop of every `Hit` (with the damage on arrival), and every death.
    #[derive(Resource, Default)]
    struct Chronicle {
        hits: Vec<Entity>,
        deaths: Vec<Entity>,
    }

    fn start(level: &str) -> App {
        let mut app = App::new();
        app.add_plugins(dungeon_plugin).init_resource::<Chronicle>();
        app.add_observer(|hit: On<Hit>, mut log: ResMut<Chronicle>| log.hits.push(hit.entity));
        app.add_observer(|died: On<Died>, mut log: ResMut<Chronicle>| log.deaths.push(died.entity));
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

    fn find<T: Component>(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<T>>()
            .single(world)
            .expect("there should be exactly one")
    }

    fn attack(app: &mut App, by: Entity, on: Entity) {
        app.world_mut().trigger(Attack { by, on });
        app.world_mut().flush();
    }

    fn hp(app: &App, who: Entity) -> i32 {
        app.world().get::<Hp>(who).expect("somebody died too early").0
    }

    #[test]
    fn bare_fists_and_swords() {
        let mut app = start("@g");
        let (hero, goblin) = (find::<Hero>(&mut app), find::<Goblin>(&mut app));
        attack(&mut app, hero, goblin);
        assert_eq!(hp(&app, goblin), 2, "without a weapon, the hero deals 1 damage");
        attack(&mut app, goblin, hero);
        assert_eq!(hp(&app, hero), 8, "a goblin deals 2 damage");
        app.world_mut().entity_mut(goblin).insert(Hp(10));
        app.world_mut().spawn((Sword, HeldBy(hero)));
        attack(&mut app, hero, goblin);
        assert_eq!(hp(&app, goblin), 7, "with a sword in the pack, the hero deals 3 damage");
    }

    #[test]
    fn armour_takes_its_share() {
        let mut app = start("@g");
        let (hero, goblin) = (find::<Hero>(&mut app), find::<Goblin>(&mut app));
        let leather = app.world_mut().spawn((Leather, HeldBy(hero), WornBy(hero))).id();
        attack(&mut app, goblin, hero);
        assert_eq!(hp(&app, hero), 9, "leather should keep 1 of the 2 damage away");
        assert_eq!(
            app.world().resource::<Chronicle>().hits,
            [leather, hero],
            "a Hit should land on the armour first and then travel on to the wearer"
        );
        app.world_mut().spawn((Chainmail, HeldBy(hero), WornBy(hero)));
        app.world_mut().resource_mut::<Chronicle>().hits.clear();
        attack(&mut app, goblin, hero);
        assert_eq!(hp(&app, hero), 9, "chainmail should keep all of the 2 damage away");
        let hits = app.world().resource::<Chronicle>().hits.len();
        assert_eq!(hits, 1, "a Hit without any damage left should end at the armour");
        // A silly hat takes the place of the chainmail. It is no `Armour`, but it is worn.
        app.world_mut().spawn((Item, WornBy(hero)));
        attack(&mut app, goblin, hero);
        assert_eq!(hp(&app, hero), 7, "a Hit should travel along WornBy from anything worn");
    }

    #[test]
    fn armour_in_the_pack_is_just_luggage() {
        let mut app = start("@g");
        let (hero, goblin) = (find::<Hero>(&mut app), find::<Goblin>(&mut app));
        app.world_mut().spawn((Chainmail, HeldBy(hero)));
        attack(&mut app, goblin, hero);
        assert_eq!(hp(&app, hero), 8, "only armour that is worn should absorb damage");
    }

    #[test]
    fn the_chief_leaves_his_loot() {
        let mut app = start("@.G");
        let (hero, chief) = (find::<Hero>(&mut app), find::<Goblin>(&mut app));
        app.world_mut().spawn((Sword, HeldBy(hero)));
        attack(&mut app, hero, chief);
        assert_eq!(hp(&app, chief), 2, "3 damage, minus 1 for the chief's leather");
        attack(&mut app, hero, chief);
        assert!(app.world().get_entity(chief).is_err(), "at 0 hit points the body is despawned");

        for item in [find::<Leather>(&mut app), find::<Amulet>(&mut app)] {
            let item = app.world().entity(item);
            assert_eq!(
                item.get::<Pos>(),
                Some(&Pos { x: 2, y: 0 }),
                "loot lies where the owner died"
            );
            assert!(!item.contains::<HeldBy>() && !item.contains::<WornBy>(), "nobody has it now");
        }
        app.world_mut().entity_mut(hero).insert(Pos { x: 2, y: 0 });
        app.update();
        let scene = "..@\nhp 10, carries [\"amulet\", \"leather\", \"sword\"], wears leather\n";
        assert_scene(&mut app, scene, "the hero should be able to pick up and wear the loot");
    }

    #[test]
    fn nobody_dies_twice_and_the_dead_do_not_bite() {
        let mut app = start("gg@");
        let hero = find::<Hero>(&mut app);
        app.world_mut().entity_mut(hero).insert(Hp(2));
        let world = app.world_mut();
        let goblins: Vec<Entity> =
            world.query_filtered::<Entity, With<Goblin>>().iter(world).collect();
        let mut commands = world.commands();
        for by in &goblins {
            commands.trigger(Attack { by: *by, on: hero });
        }
        commands.trigger(Attack { by: hero, on: goblins[0] });
        world.flush();
        assert_eq!(app.world().resource::<Chronicle>().deaths, [hero], "exactly one death, please");
        assert_eq!(hp(&app, goblins[0]), 3, "the hero was dead before he could strike back");
    }
}
