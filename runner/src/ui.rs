//! Terminal output shared by the commands.

use std::io::IsTerminal;

use crate::project::{ExerciseRef, Project, State};

#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub color: bool,
}

impl Style {
    pub fn detect() -> Style {
        let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
        Style { color }
    }
    fn paint(self, code: &str, s: &str) -> String {
        if self.color { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    pub fn bold(self, s: &str) -> String {
        self.paint("1", s)
    }
    pub fn dim(self, s: &str) -> String {
        self.paint("2", s)
    }
    pub fn green(self, s: &str) -> String {
        self.paint("1;32", s)
    }
    pub fn red(self, s: &str) -> String {
        self.paint("1;31", s)
    }
    pub fn yellow(self, s: &str) -> String {
        self.paint("33", s)
    }
    pub fn bold_cyan(self, s: &str) -> String {
        self.paint("1;36", s)
    }
}

pub fn progress_bar(style: Style, done: usize, total: usize) -> String {
    const WIDTH: usize = 30;
    let filled = (done * WIDTH).checked_div(total).unwrap_or(0).min(WIDTH);
    format!("[{}{}] {done}/{total}", style.green(&"#".repeat(filled)), "-".repeat(WIDTH - filled))
}

pub fn verdict(style: Style, ex: ExerciseRef<'_>, passed: bool) {
    if passed {
        println!("\n{}", style.green(&format!("PASSED: {} is done. Nicely played!", ex.name())));
    } else {
        println!(
            "\n{}",
            style.red(&format!("NOT YET: {} ({} mode). Edit {}", ex.name(), ex.meta.mode.as_str(), ex.rel_path()))
        );
    }
}

pub fn all_done(style: Style, total: usize) {
    println!("{}", progress_bar(style, total, total));
    println!("{}", style.green("Every exercise is done. You are officially an ECS wrangler!"));
}

pub fn list(style: Style, project: &Project, state: &State) {
    println!("{:<20} {:<24} {:<8} {:<8} path", "chapter", "name", "mode", "status");
    for ex in project.exercises() {
        let done = state.done.contains(ex.name());
        // Pad before colouring so escape codes don't break the columns.
        let status = format!("{:<8}", if done { "done" } else { "pending" });
        let status = if done { style.green(&status) } else { style.yellow(&status) };
        println!(
            "{:<20} {:<24} {:<8} {status} {}",
            ex.chapter.dir,
            ex.name(),
            ex.meta.mode.as_str(),
            ex.rel_path()
        );
    }
    let total = project.exercises().count();
    let done = project.exercises().filter(|e| state.done.contains(e.name())).count();
    println!("{}", progress_bar(style, done, total));
}
