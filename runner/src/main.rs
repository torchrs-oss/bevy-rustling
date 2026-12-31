//! `bevy-rustling`: learn Bevy by fixing small broken programs.

mod cargo;
mod check;
mod project;
mod scaffold;
mod ui;
mod watch;

use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

use crate::project::{ExerciseRef, Project, State};
use crate::ui::Style;

#[derive(Parser)]
#[command(name = "bevy-rustling", version, about = "Learn Bevy by fixing small broken programs")]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Work through the exercises, re-checking on every save (the default).
    Watch,
    /// Show every exercise and whether it is done.
    List,
    /// Check one exercise.
    Run { name: String },
    /// Show the hint for an exercise.
    Hint { name: String },
    /// Restore an exercise file to its committed (unsolved) state.
    Reset { name: String },
    /// Print the path of the reference solution.
    Solution {
        name: String,
        /// Show it even if you haven't solved the exercise yet.
        #[arg(long)]
        force: bool,
    },
    /// Tools for exercise authors.
    #[command(subcommand)]
    Dev(Dev),
}

#[derive(Subcommand)]
enum Dev {
    /// Verify that solutions pass, unsolved exercises fail and metadata is consistent.
    Check {
        /// Only this chapter, e.g. `00_intro`.
        #[arg(long)]
        chapter: Option<String>,
        /// Parallelism for cargo and for running the exercises.
        #[arg(long, short)]
        jobs: Option<usize>,
        /// Also print why each unsolved exercise fails.
        #[arg(long, short)]
        verbose: bool,
    },
    /// Scaffold a new chapter, e.g. `new-chapter 07_observers --title "Observers"`.
    NewChapter {
        dir: String,
        #[arg(long)]
        title: String,
    },
}

/// Restore an exercise from the version committed in git.
pub(crate) fn reset(project: &Project, ex: ExerciseRef<'_>) -> Result<()> {
    let rel = ex.rel_path();
    let out = Command::new("git")
        .arg("-C")
        .arg(&project.root)
        .args(["show", &format!("HEAD:./{rel}")])
        .output()
        .context("could not run git (it is needed to restore exercises)")?;
    if !out.status.success() {
        bail!(
            "cannot reset {rel}: there is no committed copy of it in git ({})",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    std::fs::write(project.root.join(&rel), out.stdout).with_context(|| format!("writing {rel}"))?;
    State::update(&project.root, |s| s.set_done(ex.name(), false))?;
    Ok(())
}

fn run() -> Result<u8> {
    let cli = Cli::parse();
    let root = project::find_root(&std::env::current_dir()?)?;
    let project = Project::load(&root)?;
    let style = Style::detect();
    let command = cli.command.unwrap_or(Cmd::Watch);
    if !matches!(command, Cmd::Dev(_)) {
        project.ensure_ok()?;
    }
    match command {
        Cmd::Watch => return watch::watch(&project),
        Cmd::List => ui::list(style, &project, &State::load(&root)?),
        Cmd::Run { name } => {
            let ex = project.find(&name)?;
            let opts = cargo::BuildOptions { color: style.color, show_progress: true, jobs: None };
            let outcome = cargo::check_exercise(&root, ex, opts)?;
            State::update(&root, |s| s.set_done(ex.name(), outcome.passed))?;
            print!("{}", outcome.output);
            ui::verdict(style, ex, outcome.passed);
            return Ok(if outcome.passed { 0 } else { 1 });
        }
        Cmd::Hint { name } => println!("{}", project.find(&name)?.meta.hint.trim_end()),
        Cmd::Reset { name } => {
            let ex = project.find(&name)?;
            reset(&project, ex)?;
            println!("restored {}", ex.rel_path());
        }
        Cmd::Solution { name, force } => {
            let ex = project.find(&name)?;
            if !force && !State::load(&root)?.done.contains(ex.name()) {
                bail!("solve `{name}` first, or pass --force to peek");
            }
            println!("{}", root.join(ex.solution_rel_path()).display());
        }
        Cmd::Dev(Dev::Check { chapter, jobs, verbose }) => {
            let ok = check::dev_check(&project, chapter.as_deref(), jobs, verbose, style.color)?;
            return Ok(if ok { 0 } else { 1 });
        }
        Cmd::Dev(Dev::NewChapter { dir, title }) => scaffold::new_chapter(&project, &dir, &title)?,
    }
    Ok(0)
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::from(2)
        }
    }
}
