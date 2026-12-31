//! system_params2 -- "A Place for Everything"
//!
//! Pip's knives need honing. A query like `Query<(&mut Edge, &Limit, Option<&Oil>)>`
//! works, but every system must repeat the tuple and remember what `.0` and `.2`
//! were. With `#[derive(QueryData)]` the pieces get names:
//!
//! ```ignore
//! #[derive(QueryData)]
//! #[query_data(mutable)]              // needed as soon as a field is `&mut`
//! struct Snack {
//!     bites: &'static mut Bites,
//!     sauce: Option<&'static Sauce>,  // optional, as in any query
//! }
//!
//! fn eat(mut snacks: Query<Snack>) {
//!     for mut snack in &mut snacks { snack.bites.0 -= 1; }
//! }
//! ```
//!
//! The loop variable is not a `Snack`. The derive generates a type for it, named
//! `SnackItem<'w, 's>`, where `bites` is a `Mut<Bites>`. You can write methods on
//! it. A `mutable` struct also gets a `SnackReadOnlyItem`: that is what you see when
//! you loop over `&snacks`, and there all fields are read-only.
//!
//! Your mission: complete `KnifeView` so that `hone` can do its job. The rules:
//! * honing adds 1 to the edge, or 3 if the knife is oiled;
//! * the edge never goes above the knife's `Limit`.
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/custom_query_param.rs

use bevy::ecs::query::QueryData;
use bevy::prelude::*;

/// How sharp the knife is.
#[derive(Component)]
struct Edge(u32);

/// The sharpest that this knife can ever be.
#[derive(Component)]
struct Limit(u32);

#[derive(Component)]
struct Oil;

#[derive(Resource, Default)]
struct RazorSharp(usize);

// TODO: `edge` must be writable, and we also need to know whether there is `Oil`.
// Call the new field `oil`. A knife without oil must still match the query!
#[derive(QueryData)]
struct KnifeView {
    edge: &'static Edge,
    limit: &'static Limit,
}

impl KnifeViewItem<'_, '_> {
    fn hone(&mut self) {
        // TODO: follow the honing rules.
    }
}

fn hone_knives(mut knives: Query<KnifeView>) {
    for mut knife in &mut knives {
        knife.hone();
    }
}

// The same struct also serves a system that only looks.
fn count_razor_sharp(knives: Query<KnifeView>, mut count: ResMut<RazorSharp>) {
    count.0 = knives.iter().filter(|k| k.edge.0 >= k.limit.0).count();
}

fn main() {
    let mut app = App::new();
    app.init_resource::<RazorSharp>()
        .add_systems(Update, (hone_knives, count_razor_sharp).chain());
    app.world_mut().spawn((Edge(1), Limit(9)));
    app.world_mut().spawn((Edge(6), Limit(8), Oil));
    app.update();
    println!("razor-sharp knives: {}", app.world().resource::<RazorSharp>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn kitchen() -> App {
        let mut app = App::new();
        app.init_resource::<RazorSharp>()
            .add_systems(Update, (hone_knives, count_razor_sharp).chain());
        app
    }

    #[test]
    fn oil_makes_honing_faster() {
        let mut app = kitchen();
        let dry = app.world_mut().spawn((Edge(1), Limit(50))).id();
        let oiled = app.world_mut().spawn((Edge(1), Limit(50), Oil)).id();
        app.update();
        app.update();

        let edge = |e| app.world().get::<Edge>(e).unwrap().0;
        assert_eq!(edge(dry), 3, "a dry knife gains 1 per frame");
        assert_eq!(edge(oiled), 7, "an oiled knife gains 3 per frame");
    }

    #[test]
    fn no_knife_gets_sharper_than_its_limit() {
        let mut app = kitchen();
        let knife = app.world_mut().spawn((Edge(6), Limit(8), Oil)).id();
        let cleaver = app.world_mut().spawn((Edge(11), Limit(12), Oil)).id();
        app.world_mut().spawn((Edge(1), Limit(8)));
        app.update();

        let edge = |e| app.world().get::<Edge>(e).unwrap().0;
        assert_eq!(edge(knife), 8, "this knife's own `Limit` is 8");
        assert_eq!(edge(cleaver), 12, "this knife's own `Limit` is 12");
        assert_eq!(app.world().resource::<RazorSharp>().0, 2, "two knives are at their limit");
    }

    #[test]
    fn the_view_does_the_honing() {
        let mut world = World::new();
        let knife = world.spawn((Edge(1), Limit(5), Oil)).id();
        let mut views = world.query::<KnifeView>();
        views.get_mut(&mut world, knife).unwrap().hone();
        assert_eq!(world.get::<Edge>(knife).unwrap().0, 4, "`hone` should follow the rules");
    }
}
