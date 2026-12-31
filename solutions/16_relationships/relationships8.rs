//! relationships8 -- "The Royal Tax Office"
//!
//! Congratulations, you have been appointed Royal Tax Collector! The realm is
//! held together by oaths, and money flows along them, from the smallest knight
//! up to the crown. All you need is everything you learned in this chapter.
//!
//! The realm to found (harvests in brackets):
//!
//! ```text
//! King [100]
//! |-- Duke [40]
//! |   `-- Baron [20]
//! |       `-- Knight [11]
//! `-- Duchess [30]
//! ```
//!
//! The rules of the tax office:
//!
//! 1. Every noble starts with their own harvest.
//! 2. A noble with a liege first receives the tribute of all their vassals, and
//!    then passes on *half of the total* (`total / 2`, rounded down) to the liege.
//! 3. A noble without a liege is a sovereign, and keeps everything.
//! 4. What a noble has left at the end is their `Treasury`. It is computed anew
//!    each time: last year's treasury does not count.
//!
//! So the Knight sends 5 of his 11 coins, the Baron sends 12 of his 20 + 5, ...
//! Rule 2 means that order matters: no noble may pay before all of their vassals
//! have paid. `iter_descendants` visits lieges *before* their vassals. If only you
//! could turn that around...
//!
//! Your mission: found the realm, record everyone's chain of lieges, and collect
//! the taxes. It must work for any realm, not just this one.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/relationships.rs

use bevy::prelude::*;

#[derive(Component)]
#[relationship(relationship_target = Vassals)]
struct SwornTo(Entity);

#[derive(Component)]
#[relationship_target(relationship = SwornTo)]
struct Vassals(Vec<Entity>);

#[derive(Component)]
struct Harvest(u32);

#[derive(Component, Default)]
struct Treasury(u32);

/// The names of all lieges above a noble: the direct liege first, the sovereign last.
#[derive(Component, Default)]
struct LiegeChain(Vec<String>);

/// Everything a noble needs, except for the oaths.
fn noble(name: &'static str, harvest: u32) -> impl Bundle {
    (
        Name::new(name),
        Harvest(harvest),
        Treasury::default(),
        LiegeChain::default(),
    )
}

fn found_realm(mut commands: Commands) {
    commands.spawn((
        noble("King", 100),
        related!(Vassals[
            (
                noble("Duke", 40),
                related!(Vassals[
                    (noble("Baron", 20), related!(Vassals[noble("Knight", 11)])),
                ]),
            ),
            noble("Duchess", 30),
        ]),
    ));
}

fn record_liege_chains(
    mut chains: Query<(Entity, &mut LiegeChain)>,
    lieges: Query<&SwornTo>,
    names: Query<&Name>,
) {
    for (noble, mut chain) in &mut chains {
        chain.0 = lieges
            .iter_ancestors(noble)
            .filter_map(|liege| names.get(liege).ok())
            .map(|name| name.to_string())
            .collect();
    }
}

fn collect_taxes(
    mut ledgers: Query<(&Harvest, &mut Treasury)>,
    sovereigns: Query<Entity, (With<Vassals>, Without<SwornTo>)>,
    vassals: Query<&Vassals>,
    lieges: Query<&SwornTo>,
) {
    for (harvest, mut treasury) in &mut ledgers {
        treasury.0 = harvest.0;
    }

    for sovereign in &sovereigns {
        // Lieges come before their vassals in this list, so walking it backwards
        // guarantees that everyone has been paid before they have to pay.
        let nobles: Vec<Entity> = vassals.iter_descendants(sovereign).collect();
        for &noble in nobles.iter().rev() {
            let Some(liege) = lieges.related::<SwornTo>(noble) else {
                continue;
            };
            let mut tribute = 0;
            if let Ok((_, mut treasury)) = ledgers.get_mut(noble) {
                tribute = treasury.0 / 2;
                treasury.0 -= tribute;
            }
            if let Ok((_, mut treasury)) = ledgers.get_mut(liege) {
                treasury.0 += tribute;
            }
        }
    }
}

fn report(nobles: Query<(&Name, &Treasury, &LiegeChain)>) {
    for (name, treasury, chain) in &nobles {
        println!("{name:8} {:4} coins, serves {:?}", treasury.0, chain.0);
    }
}

fn main() {
    App::new()
        .add_systems(Startup, found_realm)
        .add_systems(Update, (record_liege_chains, collect_taxes, report).chain())
        .run();
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn tax_office() -> App {
        let mut app = App::new();
        app.add_systems(Update, (record_liege_chains, collect_taxes).chain());
        app
    }

    fn find(app: &mut App, name: &str) -> Entity {
        let world = app.world_mut();
        let mut query = world.query::<(Entity, &Name)>();
        let mut found = query.iter(world).filter(|(_, n)| n.as_str() == name);
        let (entity, _) = found.next().unwrap_or_else(|| panic!("the realm has no {name}"));
        entity
    }

    fn assert_chain(app: &App, noble: Entity, expected: &[&str]) {
        let name = app.world().get::<Name>(noble).unwrap();
        let chain = &app.world().get::<LiegeChain>(noble).unwrap().0;
        assert_eq!(chain, expected, "the liege chain of the {name}");
    }

    fn assert_treasury(app: &App, noble: Entity, expected: u32) {
        let name = app.world().get::<Name>(noble).unwrap();
        let treasury = app.world().get::<Treasury>(noble).unwrap().0;
        assert_eq!(treasury, expected, "the treasury of the {name}");
    }

    /// Every order in which three oaths can be sworn. It affects the order in which
    /// queries visit the nobles, and your systems must not depend on that.
    const OATH_ORDERS: [[usize; 3]; 6] =
        [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

    /// Returns [emperor, prince, count, reeve, hermit].
    fn foreign_realm(app: &mut App, oath_order: [usize; 3]) -> [Entity; 5] {
        let world = app.world_mut();
        let reeve = world.spawn(noble("Reeve", 9)).id();
        let count = world.spawn(noble("Count", 10)).id();
        let hermit = world.spawn(noble("Hermit", 3)).id();
        let prince = world.spawn(noble("Prince", 0)).id();
        let emperor = world.spawn(noble("Emperor", 1)).id();
        let oaths = [(prince, emperor), (count, prince), (reeve, count)];
        for index in oath_order {
            let (vassal, liege) = oaths[index];
            world.entity_mut(vassal).insert(SwornTo(liege));
        }
        [emperor, prince, count, reeve, hermit]
    }

    #[test]
    fn step_1_the_realm_is_founded() {
        let mut app = App::new();
        app.add_systems(Startup, found_realm);
        app.update();
        for (name, harvest, liege) in [
            ("King", 100, None),
            ("Duke", 40, Some("King")),
            ("Baron", 20, Some("Duke")),
            ("Knight", 11, Some("Baron")),
            ("Duchess", 30, Some("King")),
        ] {
            let entity = find(&mut app, name);
            let liege = liege.map(|liege| find(&mut app, liege));
            let world = app.world();
            let sworn_to = world.get::<SwornTo>(entity).map(|sworn_to| sworn_to.0);
            assert_eq!(sworn_to, liege, "the {name} is sworn to the wrong liege");
            assert_eq!(world.get::<Harvest>(entity).unwrap().0, harvest, "{name}'s harvest");
        }
    }

    #[test]
    fn step_2_everyone_knows_their_liege_chain() {
        let mut app = tax_office();
        let [emperor, prince, count, reeve, hermit] = foreign_realm(&mut app, [0, 1, 2]);
        app.update();
        app.update(); // a second year must not make the chains longer
        assert_chain(&app, reeve, &["Count", "Prince", "Emperor"]);
        assert_chain(&app, count, &["Prince", "Emperor"]);
        assert_chain(&app, prince, &["Emperor"]);
        assert_chain(&app, emperor, &[]);
        assert_chain(&app, hermit, &[]);
    }

    #[test]
    fn step_3_taxes_flow_up_to_the_sovereign() {
        for oath_order in OATH_ORDERS {
            let mut app = tax_office();
            let [emperor, prince, count, reeve, hermit] = foreign_realm(&mut app, oath_order);
            for _year in 0..2 {
                app.update();
                assert_treasury(&app, reeve, 5); // 9, sends 4
                assert_treasury(&app, count, 7); // 10 + 4, sends 7
                assert_treasury(&app, prince, 4); // 0 + 7, sends 3
                assert_treasury(&app, emperor, 4); // 1 + 3
                assert_treasury(&app, hermit, 3); // serves nobody, pays nobody
            }
        }
    }

    #[test]
    fn step_4_a_rebellion_splits_the_realm() {
        let mut app = tax_office();
        app.add_systems(Startup, found_realm);
        app.update();
        let [king, duke, baron, knight, duchess] =
            ["King", "Duke", "Baron", "Knight", "Duchess"].map(|name| find(&mut app, name));
        assert_treasury(&app, knight, 6);
        assert_treasury(&app, baron, 13);
        assert_treasury(&app, duke, 26);
        assert_treasury(&app, duchess, 15);
        assert_treasury(&app, king, 141);

        // The Duke breaks his oath and takes his vassals with him.
        app.world_mut().entity_mut(duke).remove::<SwornTo>();
        app.update();
        assert_chain(&app, knight, &["Baron", "Duke"]);
        assert_treasury(&app, duke, 52);
        assert_treasury(&app, king, 115);
    }
}
