//! scheduling7 -- "Dinner Is Served"
//!
//! The final service: a three-course dinner. Each course has a cooking system
//! that spawns a `Plate` with `Commands`, and a serving system that needs to
//! find that plate in the same frame.
//!
//! Sets and ordering work together: order the *sets* to order the courses, and
//! order the *systems* inside a course to get cooking before serving.
//!
//! Your mission, inside `kitchen`:
//! 1. Declare a `SystemSet` enum named `Course` with the variants `Starter`,
//!    `Main` and `Dessert`, and make the courses run in that order in `Update`.
//! 2. For each course, put its cook and serve systems in its set, cooking first.
//! 3. `set_table` happens once, at startup.
//! 4. `wash_up` happens every frame, after everything else (even jobs you don't
//!    know about that run after `Update`).
//!
//! Further reading: https://github.com/bevyengine/bevy/blob/v0.20.1/examples/ecs/ecs_guide.rs

use bevy::prelude::*;

#[derive(Resource, Default)]
struct Diary(Vec<&'static str>);

#[derive(Resource)]
struct Table;

#[derive(Component)]
struct Plate(&'static str);

fn set_table(mut commands: Commands, mut diary: ResMut<Diary>) {
    commands.insert_resource(Table);
    diary.0.push("set table");
}

fn cook_soup(mut commands: Commands, mut diary: ResMut<Diary>) {
    commands.spawn(Plate("soup"));
    diary.0.push("cook soup");
}

fn cook_roast(mut commands: Commands, mut diary: ResMut<Diary>) {
    commands.spawn(Plate("roast"));
    diary.0.push("cook roast");
}

fn cook_cake(mut commands: Commands, mut diary: ResMut<Diary>) {
    commands.spawn(Plate("cake"));
    diary.0.push("cook cake");
}

/// Serving needs a set table and the plate.
fn serve(dish: &'static str, plates: &Query<&Plate>, diary: &mut Diary, line: &'static str) {
    if plates.iter().any(|plate| plate.0 == dish) {
        diary.0.push(line);
    } else {
        diary.0.push("an empty plate!");
    }
}

fn serve_soup(_table: Res<Table>, plates: Query<&Plate>, mut diary: ResMut<Diary>) {
    serve("soup", &plates, &mut diary, "serve soup");
}

fn serve_roast(_table: Res<Table>, plates: Query<&Plate>, mut diary: ResMut<Diary>) {
    serve("roast", &plates, &mut diary, "serve roast");
}

fn serve_cake(_table: Res<Table>, plates: Query<&Plate>, mut diary: ResMut<Diary>) {
    serve("cake", &plates, &mut diary, "serve cake");
}

fn wash_up(mut commands: Commands, plates: Query<Entity, With<Plate>>, mut diary: ResMut<Diary>) {
    for plate in &plates {
        commands.entity(plate).despawn();
    }
    diary.0.push("wash up");
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
enum Course {
    Starter,
    Main,
    Dessert,
}

fn kitchen(app: &mut App) {
    app.init_resource::<Diary>();
    app.configure_sets(Update, (Course::Starter, Course::Main, Course::Dessert).chain());
    app.add_systems(Startup, set_table);
    app.add_systems(
        Update,
        (
            (cook_soup, serve_soup).chain().in_set(Course::Starter),
            (cook_roast, serve_roast).chain().in_set(Course::Main),
            (cook_cake, serve_cake).chain().in_set(Course::Dessert),
        ),
    );
    app.add_systems(Last, wash_up);
}

fn main() {
    let mut app = App::new();
    kitchen(&mut app);
    app.update();
    println!("{:#?}", app.world().resource::<Diary>().0);
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::schedule::{ScheduleBuildSettings, SingleThreadedExecutor};

    /// Builds the kitchen, then shuffles every order in `Update` that you did
    /// not declare. The same seed always gives the same shuffle.
    fn shuffled_kitchen(seed: u64) -> App {
        let mut app = App::new();
        kitchen(&mut app);
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
            schedule.set_build_settings(ScheduleBuildSettings {
                shuffle_seed: Some(seed),
                ..default()
            });
        });
        app
    }

    const DINNER: [&str; 6] = [
        "cook soup",
        "serve soup",
        "cook roast",
        "serve roast",
        "cook cake",
        "serve cake",
    ];

    #[test]
    fn two_dinners_in_perfect_order() {
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.update();
            app.update();
            let mut expected = vec!["set table"];
            for _ in 0..2 {
                expected.extend(DINNER);
                expected.push("wash up");
            }
            assert_eq!(
                app.world().resource::<Diary>().0,
                expected,
                "shuffle {seed}: dinner went wrong"
            );
            let plates = app.world_mut().query::<&Plate>().iter(app.world()).count();
            assert_eq!(plates, 0, "there are dirty plates left over");

            // All three courses happen within `Update` itself.
            let mut app = shuffled_kitchen(seed);
            app.insert_resource(Table);
            app.world_mut().run_schedule(Update);
            assert_eq!(
                app.world().resource::<Diary>().0,
                DINNER,
                "shuffle {seed}: every course must be cooked and served in `Update`"
            );
        }
    }

    fn toast(mut diary: ResMut<Diary>) {
        diary.0.push("toast");
    }
    fn coffee(mut diary: ResMut<Diary>) {
        diary.0.push("coffee");
    }
    fn photo(mut diary: ResMut<Diary>) {
        diary.0.push("photo");
    }

    #[test]
    fn surprise_guests_fit_into_the_plan() {
        for seed in 0..64 {
            let mut app = shuffled_kitchen(seed);
            app.add_systems(
                Update,
                (coffee.in_set(Course::Dessert), toast.in_set(Course::Starter)),
            );
            app.add_systems(PostUpdate, photo);
            app.update();
            let diary = &app.world().resource::<Diary>().0;
            let at = |what| {
                diary
                    .iter()
                    .position(|line| *line == what)
                    .unwrap_or_else(|| panic!("nobody did `{what}`: {diary:?}"))
            };
            assert!(
                at("toast") < at("cook roast"),
                "shuffle {seed}: a starter job ran late: {diary:?}"
            );
            assert!(
                at("coffee") > at("serve roast"),
                "shuffle {seed}: a dessert job ran early: {diary:?}"
            );
            assert!(
                at("wash up") > at("photo"),
                "shuffle {seed}: the washing up started before the party was over: {diary:?}"
            );
        }
    }
}
