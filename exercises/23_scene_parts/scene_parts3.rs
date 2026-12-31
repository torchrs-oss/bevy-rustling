//! scene_parts3 -- "Curtain!"
//!
//! The curtain should hide the whole act, and bring it back exactly as it was. The
//! stagehand flips every prop by hand: he forgets the cast and reveals the trapdoor.
//!
//! Visibility flows down the hierarchy, just like transforms do. You set
//! `Visibility`, and Bevy computes `InheritedVisibility` from it in `PostUpdate`:
//!
//! * `Visibility::Inherited` (the default): do as my parent does; a root is visible
//! * `Visibility::Hidden`:  hidden, whatever the parent does
//! * `Visibility::Visible`: visible, EVEN IF the parent is hidden
//!
//! So hiding a group takes one change, at the top. Everyone below keeps their own
//! setting for when the group comes back.
//!
//! The chain must not have gaps: below an entity without any `Visibility`, children
//! behave like roots. Things that can be drawn (`Sprite`, `Mesh3d`, ..) bring the
//! component along, but to a plain grouping entity you must add it.
//!
//! Your mission: work the curtain with one change, and make the script come true:
//!
//!   1. Curtain closed: everything in the act is hidden, however deep it is nested.
//!   2. ... except the ghost, who glows right through the curtain.
//!   3. Curtain open: every prop is back to its own setting. The trapdoor is secret.
//!
//! Further reading: https://docs.rs/bevy/0.20.1/bevy/camera/visibility/enum.Visibility.html

use bevy::prelude::*;

/// Marks the root entity of an act.
#[derive(Component)]
struct Act;

#[derive(Resource)]
struct Curtain { open: bool }

fn build_act(mut commands: Commands) {
    // TODO: compare the props with the script.
    commands.spawn((
        Name::new("act"),
        Act,
        Visibility::default(),
        children![
            (Name::new("castle"), Visibility::default(), children![
                (Name::new("window"), Visibility::default()),
            ]),
            (Name::new("trapdoor"), Visibility::Hidden),
            (Name::new("cast"), children![
                (Name::new("king"), Visibility::default()),
                (Name::new("ghost"), Visibility::default()),
            ]),
        ],
    ));
}

// TODO: one change should be enough, however many props there are.
fn work_the_curtain(
    curtain: Res<Curtain>,
    acts: Query<&Children, With<Act>>,
    mut props: Query<&mut Visibility>,
) {
    for children in &acts {
        for &prop in children {
            let Ok(mut visibility) = props.get_mut(prop) else { continue };
            *visibility = if curtain.open { Visibility::Visible } else { Visibility::Hidden };
        }
    }
}

fn stage(app: &mut App) {
    app.insert_resource(Curtain { open: true })
        .add_systems(Startup, build_act)
        .add_systems(Update, work_the_curtain);
}

/// What Bevy needs in order to compute visibility without a renderer.
fn headless_visibility(app: &mut App) {
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        AssetPlugin::default(),
        bevy::mesh::MeshPlugin,
        bevy::camera::visibility::VisibilityPlugin,
    ));
}

fn main() {
    let mut app = App::new();
    app.add_plugins((headless_visibility, stage));
    app.world_mut().resource_mut::<Curtain>().open = false;
    app.update();
    let mut props = app.world_mut().query::<(&Name, &InheritedVisibility)>();
    for (name, visible) in props.iter(app.world()) {
        println!("curtain closed, {name} visible: {}", visible.get());
    }
}

// ---- Do not edit below this line: the tests are the puzzle's lock ----
#[cfg(test)]
mod tests {
    use super::*;

    fn theatre() -> App {
        let mut app = App::new();
        app.add_plugins((headless_visibility, stage)).update();
        app
    }

    fn set_curtain(app: &mut App, open: bool) {
        app.world_mut().resource_mut::<Curtain>().open = open;
        app.update();
    }

    fn find(app: &mut App, name: &str) -> Entity {
        let mut names = app.world_mut().query::<(Entity, &Name)>();
        let found = names.iter(app.world()).find(|(_, n)| n.as_str() == name);
        found.unwrap_or_else(|| panic!("nothing is called `{name}` any more")).0
    }

    #[track_caller]
    fn check(app: &mut App, name: &str, visible: bool, why: &str) {
        let entity = find(app, name);
        let seen = app.world().get::<InheritedVisibility>(entity);
        let seen = seen.unwrap_or_else(|| panic!("the {name} has no `Visibility` at all")).get();
        assert_eq!(seen, visible, "is the {name} visible? {why}");
    }

    #[test]
    fn the_closed_curtain_hides_all_but_the_ghost() {
        let mut app = theatre();
        set_curtain(&mut app, false);
        for name in ["castle", "window", "trapdoor", "king", "cast"] {
            check(&mut app, name, false, "The curtain is closed, so it should be hidden");
        }
        check(&mut app, "ghost", true, "The ghost should show even when the curtain is closed");
    }

    #[test]
    fn the_open_curtain_shows_all_but_the_trapdoor() {
        let mut app = theatre();
        for _ in 0..2 {
            for name in ["castle", "window", "king", "ghost"] {
                check(&mut app, name, true, "The curtain is open, so it should be on show");
            }
            check(&mut app, "trapdoor", false, "The trapdoor is a secret, curtain or not");
            set_curtain(&mut app, false);
            set_curtain(&mut app, true);
        }
    }

    #[test]
    fn a_change_made_behind_the_curtain_is_kept() {
        let mut app = theatre();
        set_curtain(&mut app, false);
        let (window, trapdoor) = (find(&mut app, "window"), find(&mut app, "trapdoor"));
        app.world_mut().entity_mut(window).insert(Visibility::Hidden);
        app.world_mut().entity_mut(trapdoor).insert(Visibility::Inherited);
        app.update();
        check(&mut app, "trapdoor", false, "It was opened, but behind a closed curtain");
        set_curtain(&mut app, true);
        check(&mut app, "trapdoor", true, "It was opened while the curtain was closed");
        check(&mut app, "window", false, "It was shuttered while the curtain was closed");
    }
}
