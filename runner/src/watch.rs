//! The interactive watch mode (and its non-TTY fallback).

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode};

use crate::cargo::{self, BuildOptions};
use crate::project::{ExerciseRef, Project, State};
use crate::ui::{self, Style};

const DEBOUNCE: Duration = Duration::from_millis(200);

fn modified(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Index of the first not-done exercise at or after `from`, wrapping around.
fn next_pending(all: &[ExerciseRef<'_>], state: &State, from: usize) -> Option<usize> {
    (0..all.len())
        .map(|i| (from + i) % all.len())
        .find(|&i| !state.done.contains(all[i].name()))
}

struct Session<'a> {
    project: &'a Project,
    all: Vec<ExerciseRef<'a>>,
    index: usize,
    passed: bool,
    interactive: bool,
    style: Style,
    shown_chapter: Option<String>,
}

impl<'a> Session<'a> {
    fn current(&self) -> ExerciseRef<'a> {
        self.all[self.index]
    }

    fn header(&mut self, state: &State) {
        let ex = self.current();
        let s = self.style;
        if self.shown_chapter.as_deref() != Some(&ex.chapter.dir) {
            println!("\n{}", s.bold_cyan(&format!("=== {} ===", ex.chapter.meta.title)));
            println!("{}\n", ex.chapter.meta.intro.trim_end());
        }
        let done = self.all.iter().filter(|e| state.done.contains(e.name())).count();
        println!("{}  {}", ui::progress_bar(s, done, self.all.len()), ex.chapter.meta.title);
        println!("{} {}  ({})\n", s.bold("Exercise:"), ex.name(), ex.rel_path());
    }

    fn check(&mut self) -> Result<()> {
        let ex = self.current();
        if self.interactive {
            print!("{}{}", Clear(ClearType::All), crossterm::cursor::MoveTo(0, 0));
        }
        State::update(&self.project.root, |s| s.current = Some(ex.name().to_string()))?;
        let state = State::load(&self.project.root)?;
        self.header(&state);
        // In interactive mode the intro stays on screen for the first check of a
        // chapter only; `l` and the header keep the learner oriented afterwards.
        self.shown_chapter = Some(ex.chapter.dir.clone());
        println!("{}", self.style.dim("checking... (the very first build takes a few minutes)"));
        std::io::stdout().flush()?;

        let opts = BuildOptions { color: self.style.color, show_progress: self.interactive, jobs: None };
        let outcome = cargo::check_exercise(&self.project.root, ex, opts)?;
        self.passed = outcome.passed;
        State::update(&self.project.root, |s| s.set_done(ex.name(), outcome.passed))?;
        print!("{}", outcome.output);
        ui::verdict(self.style, ex, outcome.passed);
        Ok(())
    }

    fn menu(&self) {
        let s = self.style;
        let next = if self.passed { format!("{}:next  ", s.bold("n")) } else { String::new() };
        println!(
            "\n{next}{}:hint  {}:list  {}:reset  {}:re-check  {}:quit   {}",
            s.bold("h"),
            s.bold("l"),
            s.bold("r"),
            s.bold("c"),
            s.bold("q"),
            s.dim("(saving the file re-checks)")
        );
    }
}

fn read_key() -> Result<Option<(KeyCode, KeyModifiers)>> {
    if event::poll(Duration::from_millis(100))?
        && let Event::Key(key) = event::read()?
        && key.kind == KeyEventKind::Press
    {
        return Ok(Some((key.code, key.modifiers)));
    }
    Ok(None)
}

/// Raw mode is only on while waiting for a key, so all printing happens cooked.
fn wait_for_key() -> Result<Option<(KeyCode, KeyModifiers)>> {
    enable_raw_mode()?;
    let key = read_key();
    disable_raw_mode()?;
    key
}

/// Returns the process exit code.
pub fn watch(project: &Project) -> Result<u8> {
    let all: Vec<_> = project.exercises().collect();
    let style = Style::detect();
    if all.is_empty() {
        println!("There are no exercises yet.");
        return Ok(1);
    }
    let state = State::load(&project.root)?;
    let Some(index) = next_pending(&all, &state, 0) else {
        ui::all_done(style, all.len());
        return Ok(0);
    };
    let interactive = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
    let mut session =
        Session { project, all, index, passed: false, interactive, style, shown_chapter: None };

    if !interactive {
        session.check()?;
        println!("\n(not a terminal: checked once, not watching)");
        return Ok(if session.passed { 0 } else { 1 });
    }

    'exercise: loop {
        let path = project.root.join(session.current().rel_path());
        let mut seen = modified(&path);
        session.check()?;
        session.menu();
        loop {
            // Re-check on save, once the file has been quiet for a moment.
            let now = modified(&path);
            if now.is_some() && now != seen {
                let (mut last, mut since) = (now, Instant::now());
                while since.elapsed() < DEBOUNCE {
                    std::thread::sleep(Duration::from_millis(30));
                    let m = modified(&path);
                    if m != last {
                        (last, since) = (m, Instant::now());
                    }
                }
                seen = last;
                session.check()?;
                session.menu();
            }

            let Some((code, mods)) = wait_for_key()? else { continue };
            let ex = session.current();
            match code {
                KeyCode::Char('c') if mods.contains(KeyModifiers::CONTROL) => return Ok(0),
                KeyCode::Char('q') | KeyCode::Esc => return Ok(0),
                KeyCode::Char('h') => println!("\n{} {}", style.bold("Hint:"), ex.meta.hint.trim_end()),
                KeyCode::Char('l') => {
                    println!();
                    ui::list(style, project, &State::load(&project.root)?);
                    session.menu();
                }
                KeyCode::Char('c') => {
                    seen = modified(&path);
                    session.check()?;
                    session.menu();
                }
                KeyCode::Char('n') => {
                    if !session.passed {
                        println!("Not yet! Make this one pass first (h for a hint).");
                        continue;
                    }
                    let state = State::load(&project.root)?;
                    match next_pending(&session.all, &state, session.index + 1) {
                        Some(i) => {
                            session.index = i;
                            session.passed = false;
                            continue 'exercise;
                        }
                        None => {
                            ui::all_done(style, session.all.len());
                            return Ok(0);
                        }
                    }
                }
                KeyCode::Char('r') => {
                    println!("Reset {} and lose your changes? (y/N)", ex.rel_path());
                    let answer = loop {
                        if let Some((code, _)) = wait_for_key()? {
                            break code;
                        }
                    };
                    if answer == KeyCode::Char('y') {
                        match crate::reset(project, ex) {
                            Ok(()) => continue 'exercise,
                            Err(e) => println!("{e:#}"),
                        }
                    } else {
                        println!("Kept your changes.");
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::{Chapter, ChapterMeta, ExerciseMeta, Mode};

    #[test]
    fn next_pending_skips_done_and_wraps() {
        let meta = |n: &str| ExerciseMeta { name: n.into(), mode: Mode::Test, hint: String::new() };
        let chapter = Chapter {
            dir: "00_a".into(),
            meta: ChapterMeta {
                title: "t".into(),
                intro: String::new(),
                exercises: vec![meta("a"), meta("b"), meta("c")],
            },
        };
        let all: Vec<_> =
            chapter.meta.exercises.iter().map(|meta| ExerciseRef { chapter: &chapter, meta }).collect();
        let mut state = State::default();
        state.set_done("b", true);
        assert_eq!(next_pending(&all, &state, 1), Some(2));
        assert_eq!(next_pending(&all, &state, 3), Some(0));
        state.set_done("a", true);
        state.set_done("c", true);
        assert_eq!(next_pending(&all, &state, 0), None);
    }
}
