//! dungeon1 -- "What to Pack for a Dungeon"
//!
//! Welcome to the last chapter! Over five exercises you will build a complete, very
//! small roguelike: a hero (`@`), goblins, bats, loot, and an amulet to carry back to
//! the stairs. Each file contains the finished code of the stages before it, and leaves
//! more to you than the usual exercise. Today: things, and who has them.
//!
//! What a thing *is* comes from required components. A `Sword` is one word to spawn, and
//! arrives as an `Item` with a `Name` and a `Blade`.
//!
//! Who *has* a thing is a relationship, and we need two of them:
//!
//! ```text
//! HeldBy(hero)  on the item   <->   Backpack(vec![..])  on the hero
//! WornBy(hero)  on the item   <->   Wears(item)         on the hero
//! ```
//!
//! They differ in two ways. A pack holds many items, but a body has room for one piece of
//! armour: if the target side holds a plain `Entity` instead of a `Vec`, the relationship
//! is one-to-one, and a newcomer pushes the old one out. And only the pack *owns* things:
//! with `linked_spawn` on the target side, despawning an actor despawns the contents.
//!
//! An item lies on the floor when it has a `Pos`. In a pack it has none.
//!
//! Your mission: TODOs 1 to 4. To see your dungeon drawn as text, run
//! `cargo run -p ch36_puzzle_dungeon --bin dungeon1`. (Works for all five stages.)
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs
//! and https://docs.rs/bevy/0.20.1/bevy/ecs/relationship/trait.Relationship.html

// Map (search for `====`):
//   Stage 1: things (your work) -- components, relationships, `attack_power`, `pick_up`
//   Given: `load_level`, `draw`, `main`

use bevy::prelude::*;

// ==== Stage 1: things (your work) ====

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

fn dungeon_plugin(app: &mut App) {
    app.add_systems(Update, pick_up);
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
    load_level(app.world_mut(), "#######\n#@/.m.#\n#######\n");
    for x in 1..6 {
        let world = app.world_mut();
        let hero = world.query_filtered::<Entity, With<Hero>>().single(world).unwrap();
        world.entity_mut(hero).insert(Pos { x, y: 1 });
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

    fn find<T: Component>(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<T>>()
            .single(world)
            .expect("there should be exactly one")
    }

    fn hero_walks_to(app: &mut App, x: i32) {
        let hero = find::<Hero>(app);
        app.world_mut().entity_mut(hero).insert(Pos { x, y: 0 });
        app.update();
    }

    #[test]
    fn things_know_what_they_are() {
        let mut world = World::new();
        let things = [
            (world.spawn(Leather).id(), "leather", Some(1)),
            (world.spawn(Chainmail).id(), "chainmail", Some(2)),
            (world.spawn(Amulet).id(), "amulet", None),
        ];
        for (thing, name, armour) in things {
            assert!(world.get::<Item>(thing).is_some(), "the {name} should be an Item");
            assert_eq!(world.get::<Name>(thing).map(|n| n.as_str()), Some(name), "wrong Name");
            assert_eq!(world.get::<Armour>(thing).map(|a| a.0), armour, "Armour of the {name}");
        }
    }

    #[test]
    fn owners_and_belongings() {
        let mut world = World::new();
        let hero = world.spawn(Hero).id();
        let leather = world.spawn((Leather, HeldBy(hero), WornBy(hero))).id();
        let chainmail = world.spawn((Chainmail, HeldBy(hero))).id();
        let pack = world.get::<Backpack>(hero).map(|pack| pack.0.clone());
        assert_eq!(pack, Some(vec![leather, chainmail]), "HeldBy should fill the Backpack");
        assert_eq!(world.get::<Wears>(hero).map(|w| w.0), Some(leather), "WornBy should set Wears");

        world.entity_mut(chainmail).insert(WornBy(hero));
        assert_eq!(world.get::<Wears>(hero).map(|w| w.0), Some(chainmail));
        assert!(world.get::<WornBy>(leather).is_none(), "one body, one armour: the leather is off");
        assert!(world.get::<HeldBy>(leather).is_some(), "but it is still in the pack");

        let borrowed = world.spawn((Leather, WornBy(hero))).id();
        world.despawn(hero);
        assert!(world.get_entity(leather).is_err(), "the pack's contents go with their owner");
        assert!(
            world.get_entity(borrowed).is_ok(),
            "wearing alone is not owning: this should stay"
        );
    }

    #[test]
    fn only_the_best_blade_counts() {
        fn power(world: &mut World) -> i32 {
            let ask =
                |hero: Single<(&Strength, Option<&Backpack>), With<Hero>>,
                 blades: Query<&Blade>| attack_power(hero.0, hero.1, &blades);
            world.run_system_once(ask).unwrap()
        }
        let mut world = World::new();
        let hero = world.spawn((Hero, Strength(3))).id();
        assert_eq!(power(&mut world), 3, "with an empty pack, only the strength counts");
        world.spawn((Amulet, HeldBy(hero)));
        assert_eq!(power(&mut world), 3, "an amulet is not a blade");
        world.spawn((Sword, HeldBy(hero)));
        world.spawn((Sword, Blade(5), HeldBy(hero)));
        world.spawn((Sword, HeldBy(hero)));
        world.spawn((Sword, Blade(50)));
        assert_eq!(power(&mut world), 8, "strength 3 plus the best blade in the pack (2, 5 and 2)");
    }

    #[test]
    fn the_hero_packs_and_dresses() {
        let mut app = start("@/lm\"l");
        app.update();
        assert_scene(
            &mut app,
            "@!!!!!\nhp 10, carries [], wears nothing\n",
            "too far away to grab",
        );

        hero_walks_to(&mut app, 1);
        let scene = ".@!!!!\nhp 10, carries [\"sword\"], wears nothing\n";
        assert_scene(&mut app, scene, "the sword goes into the pack, and nobody wears a sword");

        hero_walks_to(&mut app, 2);
        let scene = "..@!!!\nhp 10, carries [\"leather\", \"sword\"], wears leather\n";
        assert_scene(&mut app, scene, "leather is better than nothing");

        hero_walks_to(&mut app, 3);
        let scene =
            "...@!!\nhp 10, carries [\"chainmail\", \"leather\", \"sword\"], wears chainmail\n";
        assert_scene(&mut app, scene, "chainmail is better than leather, which stays in the pack");

        hero_walks_to(&mut app, 5);
        let scene = "....!@\nhp 10, carries [\"chainmail\", \"leather\", \"leather\", \"sword\"], \
                     wears chainmail\n";
        assert_scene(&mut app, scene, "nobody swaps chainmail for leather");

        let hero = find::<Hero>(&mut app);
        let worn = app.world().get::<Wears>(hero).map(|worn| worn.0);
        app.world_mut().spawn((Chainmail, Pos { x: 5, y: 0 }));
        app.update();
        let now = app.world().get::<Wears>(hero).map(|worn| worn.0);
        assert_eq!(now, worn, "a second chainmail is not stronger, so the hero should not change");
    }

    #[test]
    fn a_whole_pile_at_once() {
        for pile in ["ml", "lm"] {
            let mut app = start(&format!("@/{pile}"));
            let world = app.world_mut();
            let mut items = world.query_filtered::<&mut Pos, With<Item>>();
            for mut pos in items.iter_mut(world) {
                pos.x = 3;
            }
            hero_walks_to(&mut app, 3);
            let scene =
                "...@\nhp 10, carries [\"chainmail\", \"leather\", \"sword\"], wears chainmail\n";
            assert_scene(&mut app, scene, "from a pile, the hero should wear the strongest armour");
        }
    }
}
