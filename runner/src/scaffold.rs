//! `bevy-rustling dev new-chapter`: scaffold a chapter that already builds.

use std::fs;

use anyhow::{Context, Result, bail};

use crate::project::{MARKER, Project, package_name};

pub fn new_chapter(project: &Project, dir: &str, title: &str) -> Result<()> {
    let (number, slug) = dir.split_once('_').unwrap_or(("", ""));
    if number.len() != 2
        || !number.chars().all(|c| c.is_ascii_digit())
        || !slug.starts_with(|c: char| c.is_ascii_lowercase())
        || !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    {
        bail!("chapter directory must look like `07_observers` (two digits, underscore, lower-case name)");
    }
    let chapter_dir = project.root.join("exercises").join(dir);
    let solution_dir = project.root.join("solutions").join(dir);
    if chapter_dir.exists() || solution_dir.exists() {
        bail!("{dir} already exists");
    }
    let mut name = format!("{slug}1");
    if project.find(&name).is_ok() {
        name = format!("{slug}{number}_1");
    }
    let package = package_name(dir);

    let manifest = format!(
        r#"[package]
name = "{package}"
version = "0.1.0"
edition.workspace = true
publish = false
autobins = false

[dependencies]
bevy = {{ workspace = true }}

[lints.rust]
warnings = {{ level = "allow", priority = -1 }}

[[bin]]
name = "{name}"
path = "{name}.rs"

[[bin]]
name = "{name}_sol"
path = "../../solutions/{dir}/{name}.rs"
"#
    );
    let chapter_toml = format!(
        r#"title = {title}
intro = """
Describe what this chapter teaches, in a few short lines.
"""

[[exercise]]
name = "{name}"
mode = "test"
hint = """
Nudge the learner towards the idea without giving away the code.
"""
"#,
        title = toml::Value::String(title.to_string())
    );
    let source = |body: &str| {
        format!(
            r#"//! {name} -- "Title of the puzzle"
//!
//! Story, concept, and the learner's mission.

use bevy::prelude::*;

#[derive(Resource)]
struct Answer(u32);

fn setup(mut commands: Commands) {{
{body}
}}

fn main() {{
    App::new().add_systems(Startup, setup).run();
}}

{MARKER}
#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn answer_is_set() {{
        let mut app = App::new();
        app.add_systems(Startup, setup);
        app.update();
        assert_eq!(app.world().resource::<Answer>().0, 42);
    }}
}}
"#
        )
    };

    // Assemble outside exercises/ and rename into place: a half-written member
    // directory would break every cargo command in the workspace.
    let staging = project.root.join("target").join(format!("new-chapter-{dir}-{}", std::process::id()));
    fs::create_dir_all(&staging)?;
    fs::write(staging.join("Cargo.toml"), manifest)?;
    fs::write(staging.join("chapter.toml"), chapter_toml)?;
    fs::write(
        staging.join(format!("{name}.rs")),
        source("    // TODO: insert the `Answer` resource with the value 42.\n    let _ = &mut commands;"),
    )?;
    fs::create_dir_all(&solution_dir)?;
    fs::write(
        solution_dir.join(format!("{name}.rs")),
        source("    commands.insert_resource(Answer(42));"),
    )?;
    fs::rename(&staging, &chapter_dir).context("moving the new chapter into exercises/")?;

    println!("created exercises/{dir}/ and solutions/{dir}/ with placeholder exercise `{name}`");
    println!("next: edit them, then run `bevy-rustling dev check --chapter {dir}`");
    Ok(())
}
