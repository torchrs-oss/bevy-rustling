//! Project discovery, chapter metadata, learner state and static validation.
//! Nothing in here runs cargo, so all of it is unit-testable.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};

/// Everything from this line to the end of a file must be identical in an
/// exercise and its solution.
pub const MARKER: &str = "// ---- Do not edit below this line: the tests are the puzzle's lock ----";
/// The one crate besides `bevy` that a chapter may depend on (`support/`).
pub const SUPPORT_CRATE: &str = "bevy_rustling_support";
pub const STATE_FILE: &str = ".bevy-rustling-state.toml";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Must compile and `cargo test --bin` must pass.
    #[default]
    Test,
    /// Must compile and `cargo run --bin` must exit 0.
    Run,
    /// Must compile.
    Compile,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Test => "test",
            Mode::Run => "run",
            Mode::Compile => "compile",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExerciseMeta {
    pub name: String,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub hint: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterMeta {
    pub title: String,
    #[serde(default)]
    pub intro: String,
    #[serde(default, rename = "exercise")]
    pub exercises: Vec<ExerciseMeta>,
}

#[derive(Debug, Clone)]
pub struct Chapter {
    /// Directory name, e.g. `00_intro`.
    pub dir: String,
    pub meta: ChapterMeta,
}

impl Chapter {
    /// The cargo package name: `00_intro` -> `ch00_intro`.
    pub fn package(&self) -> String {
        package_name(&self.dir)
    }
}

pub fn package_name(dir: &str) -> String {
    format!("ch{dir}")
}

#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    /// Sorted by directory name.
    pub chapters: Vec<Chapter>,
    /// `(chapter dir, message)` for chapters whose metadata could not be loaded.
    pub broken: Vec<(String, String)>,
}

/// An exercise together with the chapter it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct ExerciseRef<'a> {
    pub chapter: &'a Chapter,
    pub meta: &'a ExerciseMeta,
}

impl ExerciseRef<'_> {
    pub fn name(&self) -> &str {
        &self.meta.name
    }
    /// Path relative to the repo root, with forward slashes.
    pub fn rel_path(&self) -> String {
        format!("exercises/{}/{}.rs", self.chapter.dir, self.meta.name)
    }
    pub fn solution_rel_path(&self) -> String {
        format!("solutions/{}/{}.rs", self.chapter.dir, self.meta.name)
    }
}

/// Walk up from `start` to the directory holding the bevy-rustling workspace `Cargo.toml`.
pub fn find_root(start: &Path) -> Result<PathBuf> {
    for dir in start.ancestors() {
        let Ok(text) = fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let is_workspace = toml::from_str::<toml::Table>(&text)
            .is_ok_and(|t| t.contains_key("workspace"));
        if is_workspace && dir.join("exercises").is_dir() {
            return Ok(dir.to_path_buf());
        }
    }
    bail!(
        "could not find the bevy-rustling workspace (a Cargo.toml with [workspace] next to exercises/) \
         in {} or any parent directory; run this from inside the course folder",
        start.display()
    )
}

impl Project {
    pub fn load(root: &Path) -> Result<Project> {
        let mut dirs: Vec<String> = fs::read_dir(root.join("exercises"))
            .context("reading exercises/")?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().join("chapter.toml").is_file())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        dirs.sort();

        let mut chapters = Vec::new();
        let mut broken = Vec::new();
        for dir in dirs {
            let path = root.join("exercises").join(&dir).join("chapter.toml");
            match fs::read_to_string(&path)
                .map_err(anyhow::Error::from)
                .and_then(|s| Ok(toml::from_str::<ChapterMeta>(&s)?))
            {
                Ok(meta) => chapters.push(Chapter { dir, meta }),
                Err(e) => broken.push((dir, format!("{}: {e}", path.display()))),
            }
        }
        Ok(Project { root: root.to_path_buf(), chapters, broken })
    }

    /// Fail if any chapter could not be loaded (learner-facing commands).
    pub fn ensure_ok(&self) -> Result<()> {
        match self.broken.first() {
            Some((_, msg)) => Err(anyhow!("broken chapter metadata: {msg}")),
            None => Ok(()),
        }
    }

    pub fn exercises(&self) -> impl Iterator<Item = ExerciseRef<'_>> {
        self.chapters
            .iter()
            .flat_map(|chapter| chapter.meta.exercises.iter().map(move |meta| ExerciseRef { chapter, meta }))
    }

    pub fn find(&self, name: &str) -> Result<ExerciseRef<'_>> {
        self.exercises()
            .find(|e| e.name() == name)
            .ok_or_else(|| anyhow!("no exercise called `{name}` (see `bevy-rustling list`)"))
    }
}

#[derive(Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct State {
    #[serde(default)]
    pub current: Option<String>,
    #[serde(default)]
    pub done: BTreeSet<String>,
}

impl State {
    pub fn load(root: &Path) -> Result<State> {
        let path = root.join(STATE_FILE);
        match fs::read_to_string(&path) {
            Ok(s) => toml::from_str(&s)
                .with_context(|| format!("{} is corrupt; delete it to start over", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(State::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
        }
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        let tmp = root.join(format!("{STATE_FILE}.tmp{}", std::process::id()));
        fs::write(&tmp, toml::to_string(self)?)?;
        fs::rename(&tmp, root.join(STATE_FILE))?;
        Ok(())
    }

    /// Read-modify-write, so two terminals don't clobber each other's progress.
    pub fn update(root: &Path, f: impl FnOnce(&mut State)) -> Result<State> {
        let mut state = State::load(root)?;
        f(&mut state);
        state.save(root)?;
        Ok(state)
    }

    pub fn set_done(&mut self, name: &str, done: bool) {
        if done {
            self.done.insert(name.to_string());
        } else {
            self.done.remove(name);
        }
    }
}

/// The part of a source file from the marker line to the end, if the marker exists.
pub fn locked_section(source: &str) -> Option<&str> {
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        if line.trim_end() == MARKER {
            return Some(&source[offset..]);
        }
        offset += line.len();
    }
    None
}

#[derive(Debug, Deserialize)]
struct Manifest {
    package: ManifestPackage,
    #[serde(default)]
    bin: Vec<ManifestBin>,
    #[serde(default)]
    dependencies: toml::Table,
}

#[derive(Debug, Deserialize)]
struct ManifestPackage {
    name: String,
    autobins: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct ManifestBin {
    name: String,
    path: Option<String>,
}

fn check_manifest(root: &Path, chapter: &Chapter) -> Vec<String> {
    let rel = format!("exercises/{}/Cargo.toml", chapter.dir);
    let manifest: Manifest = match fs::read_to_string(root.join(&rel))
        .map_err(anyhow::Error::from)
        .and_then(|s| Ok(toml::from_str(&s)?))
    {
        Ok(m) => m,
        Err(e) => return vec![format!("{rel}: {e}")],
    };
    let mut errors = Vec::new();
    if manifest.package.name != chapter.package() {
        errors.push(format!("{rel}: package name must be `{}`", chapter.package()));
    }
    if manifest.package.autobins != Some(false) {
        errors.push(format!("{rel}: [package] needs `autobins = false`"));
    }
    let allowed = |k: &String| k == "bevy" || k == SUPPORT_CRATE;
    if !manifest.dependencies.keys().all(allowed) || !manifest.dependencies.contains_key("bevy") {
        errors.push(format!(
            "{rel}: the only dependency must be `bevy = {{ workspace = true }}` \
             (plus `{SUPPORT_CRATE} = {{ workspace = true }}`, if the chapter needs it)"
        ));
    }
    if let Some(support) = manifest.dependencies.get(SUPPORT_CRATE)
        && support.get("workspace").and_then(toml::Value::as_bool) != Some(true)
    {
        errors.push(format!("{rel}: write `{SUPPORT_CRATE} = {{ workspace = true }}`"));
    }

    let mut expected: HashMap<String, String> = HashMap::new();
    for ex in &chapter.meta.exercises {
        expected.insert(ex.name.clone(), format!("{}.rs", ex.name));
        expected.insert(
            format!("{}_sol", ex.name),
            format!("../../solutions/{}/{}.rs", chapter.dir, ex.name),
        );
    }
    let mut seen = BTreeSet::new();
    for bin in &manifest.bin {
        if !seen.insert(bin.name.clone()) {
            errors.push(format!("{rel}: [[bin]] `{}` is declared twice", bin.name));
        }
        match expected.get(&bin.name) {
            None => errors.push(format!("{rel}: [[bin]] `{}` has no [[exercise]] in chapter.toml", bin.name)),
            Some(path) if bin.path.as_deref() != Some(path) => {
                errors.push(format!("{rel}: [[bin]] `{}` must have path = \"{path}\"", bin.name))
            }
            Some(_) => {}
        }
    }
    let mut missing: Vec<_> = expected.keys().filter(|k| !seen.contains(*k)).collect();
    missing.sort();
    for name in missing {
        errors.push(format!("{rel}: missing [[bin]] `{name}`"));
    }
    errors
}

/// Static checks for one chapter. Returns `(exercise name or None, message)`.
/// Global name uniqueness is checked against every loaded chapter.
pub fn validate_chapter(project: &Project, chapter: &Chapter) -> Vec<(Option<String>, String)> {
    let root = &project.root;
    let mut errors: Vec<(Option<String>, String)> = Vec::new();
    errors.extend(check_manifest(root, chapter).into_iter().map(|e| (None, e)));
    if chapter.meta.title.trim().is_empty() {
        errors.push((None, "chapter.toml: title is empty".into()));
    }
    if chapter.meta.intro.trim().is_empty() {
        errors.push((None, "chapter.toml: intro is empty".into()));
    }
    if chapter.meta.exercises.is_empty() {
        errors.push((None, "chapter.toml: no [[exercise]] entries".into()));
    }

    for dir in ["exercises", "solutions"] {
        let Ok(entries) = fs::read_dir(root.join(dir).join(&chapter.dir)) else {
            continue;
        };
        let mut stray: Vec<String> = entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|f| {
                f.strip_suffix(".rs")
                    .is_some_and(|stem| !chapter.meta.exercises.iter().any(|e| e.name == stem))
            })
            .collect();
        stray.sort();
        for f in stray {
            errors.push((None, format!("{dir}/{}/{f} is not listed in chapter.toml", chapter.dir)));
        }
    }

    for meta in &chapter.meta.exercises {
        let ex = ExerciseRef { chapter, meta };
        let mut err = |msg: String| errors.push((Some(meta.name.clone()), msg));

        let valid_name = meta.name.starts_with(|c: char| c.is_ascii_lowercase())
            && meta.name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
            && !meta.name.ends_with("_sol");
        if !valid_name {
            err("name must be [a-z][a-z0-9_]* and must not end in `_sol`".into());
        }
        let uses = project.exercises().filter(|e| e.name() == meta.name).count();
        if uses > 1 {
            let owners: BTreeSet<&str> = project
                .exercises()
                .filter(|e| e.name() == meta.name)
                .map(|e| e.chapter.dir.as_str())
                .collect();
            err(format!("name is not globally unique (used in {owners:?})"));
        }
        if meta.hint.trim().is_empty() {
            err("hint is empty".into());
        }

        let exercise = fs::read_to_string(root.join(ex.rel_path()));
        let solution = fs::read_to_string(root.join(ex.solution_rel_path()));
        if exercise.is_err() {
            err(format!("missing file {}", ex.rel_path()));
        }
        if solution.is_err() {
            err(format!("missing file {}", ex.solution_rel_path()));
        }
        let (Ok(exercise), Ok(solution)) = (exercise, solution) else {
            continue;
        };
        if !exercise.contains("TODO") {
            err("exercise file has no `TODO`".into());
        }
        match (locked_section(&exercise), locked_section(&solution)) {
            (Some(a), Some(b)) => {
                if a != b {
                    err("the section below the marker differs between exercise and solution".into());
                }
                if meta.mode == Mode::Test && !a.contains("#[test]") {
                    err("mode=test but there is no #[test] below the marker".into());
                }
            }
            (None, None) => {
                if meta.mode == Mode::Test {
                    err(format!("mode=test needs the marker line `{MARKER}`"));
                }
            }
            (Some(_), None) => err("the solution is missing the marker line".into()),
            (None, Some(_)) => err("the exercise is missing the marker line".into()),
        }
    }
    errors
}

#[cfg(test)]
pub mod tests {
    use super::*;

    fn write(root: &Path, rel: &str, content: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, content).unwrap();
    }

    fn manifest(dir: &str, names: &[&str]) -> String {
        let mut s = format!(
            "[package]\nname = \"ch{dir}\"\nautobins = false\n[dependencies]\nbevy = {{ workspace = true }}\n"
        );
        for n in names {
            s += &format!("[[bin]]\nname = \"{n}\"\npath = \"{n}.rs\"\n");
            s += &format!("[[bin]]\nname = \"{n}_sol\"\npath = \"../../solutions/{dir}/{n}.rs\"\n");
        }
        s
    }

    fn source(body: &str) -> String {
        format!("// TODO\n{body}\n{MARKER}\n#[cfg(test)]\nmod tests {{ #[test] fn t() {{}} }}\n")
    }

    fn add_chapter(root: &Path, dir: &str, name: &str) {
        write(root, &format!("exercises/{dir}/Cargo.toml"), &manifest(dir, &[name]));
        write(
            root,
            &format!("exercises/{dir}/chapter.toml"),
            &format!("title = \"T\"\nintro = \"I\"\n[[exercise]]\nname = \"{name}\"\nhint = \"h\"\n"),
        );
        write(root, &format!("exercises/{dir}/{name}.rs"), &source("fn main() {}"));
        write(root, &format!("solutions/{dir}/{name}.rs"), &source("fn main() { }"));
    }

    fn fixture() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        write(tmp.path(), "Cargo.toml", "[workspace]\nmembers = []\n");
        add_chapter(tmp.path(), "01_b", "b1");
        add_chapter(tmp.path(), "00_a", "a1");
        tmp
    }

    fn errors(root: &Path, dir: &str) -> Vec<String> {
        let p = Project::load(root).unwrap();
        let ch = p.chapters.iter().find(|c| c.dir == dir).unwrap();
        validate_chapter(&p, ch).into_iter().map(|(_, m)| m).collect()
    }

    #[test]
    fn finds_root_from_a_subdirectory() {
        let tmp = fixture();
        let found = find_root(&tmp.path().join("exercises/00_a")).unwrap();
        assert_eq!(found, tmp.path());
    }

    #[test]
    fn discovers_chapters_in_sorted_order_with_default_mode() {
        let tmp = fixture();
        let p = Project::load(tmp.path()).unwrap();
        let names: Vec<_> = p.exercises().map(|e| e.name().to_string()).collect();
        assert_eq!(names, ["a1", "b1"]);
        assert_eq!(p.find("a1").unwrap().meta.mode, Mode::Test);
        assert_eq!(p.find("a1").unwrap().chapter.package(), "ch00_a");
        assert!(p.find("zzz").is_err());
    }

    #[test]
    fn broken_chapter_does_not_hide_the_others() {
        let tmp = fixture();
        write(tmp.path(), "exercises/02_c/chapter.toml", "title = ");
        let p = Project::load(tmp.path()).unwrap();
        assert_eq!(p.chapters.len(), 2);
        assert_eq!(p.broken.len(), 1);
        assert!(p.ensure_ok().is_err());
    }

    #[test]
    fn valid_fixture_has_no_errors() {
        let tmp = fixture();
        assert_eq!(errors(tmp.path(), "00_a"), Vec::<String>::new());
    }

    #[test]
    fn detects_weakened_tests_missing_todo_and_empty_hint() {
        let tmp = fixture();
        write(tmp.path(), "solutions/00_a/a1.rs", &source("").replace("fn t() {}", "fn t() { }"));
        write(tmp.path(), "exercises/00_a/a1.rs", &source("").replace("// TODO", ""));
        write(
            tmp.path(),
            "exercises/00_a/chapter.toml",
            "title = \"T\"\nintro = \"I\"\n[[exercise]]\nname = \"a1\"\n",
        );
        let e = errors(tmp.path(), "00_a").join("\n");
        assert!(e.contains("differs"), "{e}");
        assert!(e.contains("no `TODO`"), "{e}");
        assert!(e.contains("hint is empty"), "{e}");
    }

    #[test]
    fn detects_manifest_mismatch_stray_files_and_duplicate_names() {
        let tmp = fixture();
        write(tmp.path(), "exercises/00_a/Cargo.toml", &manifest("00_a", &["other"]));
        write(tmp.path(), "exercises/00_a/stray.rs", "");
        add_chapter(tmp.path(), "02_c", "a1");
        let e = errors(tmp.path(), "00_a").join("\n");
        assert!(e.contains("missing [[bin]] `a1`"), "{e}");
        assert!(e.contains("missing [[bin]] `a1_sol`"), "{e}");
        assert!(e.contains("`other` has no [[exercise]]"), "{e}");
        assert!(e.contains("stray.rs is not listed"), "{e}");
        assert!(e.contains("not globally unique"), "{e}");
    }

    #[test]
    fn only_bevy_and_the_support_crate_are_allowed_as_dependencies() {
        let tmp = fixture();
        let bevy = "bevy = { workspace = true }\n";
        let check = |dependencies: &str| {
            let text = manifest("00_a", &["a1"]).replace(bevy, dependencies);
            write(tmp.path(), "exercises/00_a/Cargo.toml", &text);
            errors(tmp.path(), "00_a").join("\n")
        };
        let support = format!("{SUPPORT_CRATE} = {{ workspace = true }}\n");
        assert_eq!(check(&format!("{bevy}{support}")), "");
        for bad in [
            support.clone(),
            format!("{bevy}rand = \"0.9\"\n"),
            format!("{bevy}{support}rand = \"0.9\"\n"),
        ] {
            let e = check(&bad);
            assert!(e.contains("the only dependency must be"), "{bad}: {e}");
        }
        let e = check(&format!("{bevy}{SUPPORT_CRATE} = \"1\"\n"));
        assert!(e.contains("write `bevy_rustling_support"), "{e}");
    }

    #[test]
    fn marker_must_be_a_whole_line() {
        assert_eq!(locked_section("a\nb\n"), None);
        assert_eq!(locked_section(&format!("x = \"{MARKER}\";\n")), None);
        let s = format!("code\n{MARKER}\ntests\n");
        assert_eq!(locked_section(&s), Some(format!("{MARKER}\ntests\n").as_str()));
    }

    #[test]
    fn state_round_trips() {
        let tmp = fixture();
        assert_eq!(State::load(tmp.path()).unwrap(), State::default());
        State::update(tmp.path(), |s| s.set_done("a1", true)).unwrap();
        let s = State::update(tmp.path(), |s| s.current = Some("b1".into())).unwrap();
        assert!(s.done.contains("a1"));
        assert_eq!(State::load(tmp.path()).unwrap(), s);
    }
}
