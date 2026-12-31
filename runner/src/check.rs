//! `bevy-rustling dev check`: the authoring gate.

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Result, bail};

use crate::cargo::{self, Build, BuildOptions, RUN_TIMEOUT};
use crate::project::{Chapter, ExerciseRef, Mode, Project, validate_chapter};

#[derive(Debug, Clone, PartialEq)]
enum Verdict {
    Passed,
    CompileError(String),
    Failed(String),
    Hung(String),
    /// The build itself could not happen (manifest error, etc).
    NoBuild(String),
}

impl Verdict {
    fn label(&self) -> &'static str {
        match self {
            Verdict::Passed => "passes",
            Verdict::CompileError(_) => "compile error",
            Verdict::Failed(_) => "fails",
            Verdict::Hung(_) => "HANGS",
            Verdict::NoBuild(_) => "no build",
        }
    }
    fn output(&self) -> &str {
        match self {
            Verdict::Passed => "",
            Verdict::CompileError(s) | Verdict::Failed(s) | Verdict::Hung(s) | Verdict::NoBuild(s) => s,
        }
    }
}

struct Job {
    bin: String,
    mode: Mode,
    chapter_dir: String,
}

fn select<'a>(project: &'a Project, filter: Option<&str>) -> Result<Vec<&'a Chapter>> {
    let Some(filter) = filter else {
        return Ok(project.chapters.iter().collect());
    };
    let name = filter.trim_end_matches('/').rsplit('/').next().unwrap_or(filter);
    if let Some((_, msg)) = project.broken.iter().find(|(d, _)| d == name) {
        bail!("{msg}");
    }
    match project.chapters.iter().find(|c| c.dir == name || c.package() == name) {
        Some(c) => Ok(vec![c]),
        None => bail!("no chapter `{filter}` (is there an exercises/{name}/chapter.toml?)"),
    }
}

pub fn dev_check(project: &Project, filter: Option<&str>, jobs: Option<usize>, verbose: bool, color: bool) -> Result<bool> {
    let chapters = select(project, filter)?;
    if chapters.is_empty() {
        bail!("no chapters found under exercises/");
    }
    let mut violations: Vec<String> = Vec::new();
    for (dir, msg) in &project.broken {
        // With --chapter, someone else's half-written chapter is not our failure.
        if filter.is_none() {
            violations.push(format!("{dir}: {msg}"));
        } else {
            eprintln!("warning: ignoring broken chapter {dir}: {msg}");
        }
    }

    let mut static_bad: BTreeSet<String> = BTreeSet::new();
    let mut builds: HashMap<(String, bool), Build> = HashMap::new();
    let mut queue: Vec<Job> = Vec::new();
    let opts = BuildOptions { color, show_progress: false, jobs };

    for chapter in &chapters {
        for (ex, msg) in validate_chapter(project, chapter) {
            let who = ex.clone().unwrap_or_else(|| chapter.dir.clone());
            violations.push(format!("{who}: {msg}"));
            static_bad.extend(ex);
        }
        for tests in [true, false] {
            let bins: Vec<(String, Mode)> = chapter
                .meta
                .exercises
                .iter()
                .filter(|e| (e.mode == Mode::Test) == tests)
                .flat_map(|e| [(e.name.clone(), e.mode), (format!("{}_sol", e.name), e.mode)])
                .collect();
            if bins.is_empty() {
                continue;
            }
            eprintln!("building {} ({} {} bins)...", chapter.package(), bins.len(), if tests { "test" } else { "run/compile" });
            let names: Vec<String> = bins.iter().map(|b| b.0.clone()).collect();
            let build = cargo::build(&project.root, &chapter.package(), &names, tests, opts)?;
            builds.insert((chapter.dir.clone(), tests), build);
            queue.extend(bins.into_iter().map(|(bin, mode)| Job { bin, mode, chapter_dir: chapter.dir.clone() }));
        }
    }

    let results: Mutex<HashMap<String, Verdict>> = Mutex::new(HashMap::new());
    let next = AtomicUsize::new(0);
    let workers = jobs.unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get().min(8))).max(1);
    std::thread::scope(|scope| {
        for _ in 0..workers.min(queue.len()) {
            scope.spawn(|| {
                while let Some(job) = queue.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let build = &builds[&(job.chapter_dir.clone(), job.mode == Mode::Test)];
                    let verdict = judge(project, job, build, color);
                    results.lock().unwrap().insert(job.bin.clone(), verdict);
                }
            });
        }
    });
    let results = results.into_inner().unwrap();

    println!("\n{:<24} {:<8} {:<14} {:<14} result", "exercise", "mode", "solution", "unsolved");
    let mut total = 0;
    let mut bad = 0;
    let mut details = String::new();
    for chapter in &chapters {
        for meta in &chapter.meta.exercises {
            total += 1;
            let ex = ExerciseRef { chapter, meta };
            let missing = Verdict::NoBuild("not built".into());
            let sol = results.get(&format!("{}_sol", meta.name)).unwrap_or(&missing);
            let unsolved = results.get(&meta.name).unwrap_or(&missing);
            let mut ok = !static_bad.contains(&meta.name);
            if *sol != Verdict::Passed {
                ok = false;
                violations.push(format!("{}: solution must pass but {}", meta.name, sol.label()));
                details += &format!("\n=== {} (solution: {}) ===\n{}", meta.name, ex.solution_rel_path(), sol.output());
            }
            let unsolved_problem = match unsolved {
                Verdict::Passed => Some("unsolved exercise must FAIL but it passes"),
                Verdict::Hung(_) => Some("unsolved exercise hangs; it must fail by itself"),
                Verdict::NoBuild(_) => Some("unsolved exercise could not be checked"),
                Verdict::CompileError(_) | Verdict::Failed(_) => None,
            };
            if let Some(problem) = unsolved_problem {
                ok = false;
                violations.push(format!("{}: {problem}", meta.name));
            }
            if verbose || unsolved_problem.is_some() {
                details += &format!("\n=== {} (unsolved: {}) ===\n{}", meta.name, ex.rel_path(), unsolved.output());
            }
            if !ok {
                bad += 1;
            }
            println!(
                "{:<24} {:<8} {:<14} {:<14} {}",
                meta.name,
                meta.mode.as_str(),
                sol.label(),
                unsolved.label(),
                if ok { "ok" } else { "FAIL" }
            );
        }
    }
    if !details.is_empty() {
        println!("{details}");
    }
    if violations.is_empty() {
        println!("\nall {total} exercises OK ({} chapter(s))", chapters.len());
        Ok(true)
    } else {
        println!("\n{} violation(s), {bad} of {total} exercises failing:", violations.len());
        for v in &violations {
            println!("  - {v}");
        }
        Ok(false)
    }
}

fn judge(project: &Project, job: &Job, build: &Build, color: bool) -> Verdict {
    let Some(exe) = build.executables.get(&job.bin) else {
        return match build.errors.get(&job.bin) {
            Some(e) => Verdict::CompileError(e.clone()),
            None => Verdict::NoBuild(build.stderr.clone()),
        };
    };
    if job.mode == Mode::Compile {
        return Verdict::Passed;
    }
    let dir = project.root.join("exercises").join(&job.chapter_dir);
    match cargo::execute(exe, &dir, job.mode == Mode::Test, color, RUN_TIMEOUT) {
        Ok(r) if r.success => Verdict::Passed,
        Ok(r) if r.timed_out => Verdict::Hung(r.output),
        Ok(r) => Verdict::Failed(r.output),
        Err(e) => Verdict::NoBuild(format!("{e:#}\n")),
    }
}
