//! Building exercise bins with cargo and running the resulting executables.
//!
//! Building and running are separate steps so that a hanging exercise can be
//! killed reliably (we own the process, not cargo).

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde_json::Value;

use crate::project::{ExerciseRef, Mode};

/// How long an exercise binary may run before we call it stuck.
pub const RUN_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Default)]
pub struct Build {
    /// bin name -> executable, for every bin that compiled.
    pub executables: HashMap<String, PathBuf>,
    /// bin name -> rendered compiler errors.
    pub errors: HashMap<String, String>,
    /// cargo's own stderr (empty when it was streamed to the terminal).
    pub stderr: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct BuildOptions {
    pub color: bool,
    /// Let cargo's progress output go straight to our stderr.
    pub show_progress: bool,
    pub jobs: Option<usize>,
}

/// Bevy is built once as a shared library and every exercise links to it, so an
/// exercise is a few megabytes and not Bevy over again. That is the default on
/// Linux and macOS. `BEVY_RUSTLING_DYNAMIC=0` links Bevy into each exercise
/// instead, and `BEVY_RUSTLING_DYNAMIC=1` asks for the shared library on Windows,
/// where it is off by default.
fn dynamic_linking() -> bool {
    match std::env::var("BEVY_RUSTLING_DYNAMIC") {
        Ok(v) if !v.is_empty() => v != "0",
        _ => !cfg!(windows),
    }
}

/// Cargo sets up the dynamic library search path for `cargo run`; we launch the
/// executables ourselves, so we have to do the same.
fn add_library_path(cmd: &mut Command, exe: &Path) {
    let var = if cfg!(windows) {
        "PATH"
    } else if cfg!(target_os = "macos") {
        "DYLD_FALLBACK_LIBRARY_PATH"
    } else {
        "LD_LIBRARY_PATH"
    };
    // Where cargo said it put the shared libraries, first. The two guesses after
    // that are for a cargo that puts everything in `target/debug` and `deps`.
    let mut paths: Vec<PathBuf> = LIBRARY_DIRS.lock().map(|dirs| dirs.clone()).unwrap_or_default();
    if let Some(dir) = exe.parent() {
        paths.push(dir.to_path_buf());
        paths.push(dir.join("deps"));
    }
    static TARGET_LIBDIR: OnceLock<Option<PathBuf>> = OnceLock::new();
    paths.extend(TARGET_LIBDIR.get_or_init(|| {
        let out = Command::new("rustc").args(["--print", "target-libdir"]).output().ok()?;
        Some(String::from_utf8(out.stdout).ok()?.trim().into())
    }).clone());
    if let Some(old) = std::env::var_os(var) {
        paths.extend(std::env::split_paths(&old));
    }
    if let Ok(joined) = std::env::join_paths(paths) {
        cmd.env(var, joined);
    }
}

fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Build `bins` of one package; `tests` selects test-harness builds. One bin
/// failing to compile never hides the result of another.
pub fn build(root: &Path, package: &str, bins: &[String], tests: bool, opts: BuildOptions) -> Result<Build> {
    let mut build = run_cargo(root, package, bins, tests, opts)?;
    // `cargo test` has no `--keep-going`: after the first failure the remaining
    // bins may not have been attempted, so build those one at a time.
    if tests && bins.len() > 1 {
        for bin in bins {
            if !build.executables.contains_key(bin) && !build.errors.contains_key(bin) {
                let one = run_cargo(root, package, std::slice::from_ref(bin), tests, opts)?;
                build.executables.extend(one.executables);
                build.errors.extend(one.errors);
                build.stderr = one.stderr;
            }
        }
    }
    Ok(build)
}

fn run_cargo(root: &Path, package: &str, bins: &[String], tests: bool, opts: BuildOptions) -> Result<Build> {
    let mut cmd = cargo();
    cmd.current_dir(root);
    if tests {
        cmd.args(["test", "--no-run"]);
    } else {
        cmd.args(["build", "--keep-going"]);
    }
    cmd.args(["-p", package]);
    if dynamic_linking() {
        cmd.args(["--features", "bevy/dynamic_linking"]);
    }
    for bin in bins {
        cmd.args(["--bin", bin]);
    }
    if let Some(jobs) = opts.jobs {
        cmd.arg("--jobs").arg(jobs.to_string());
    }
    cmd.arg(if opts.color {
        "--message-format=json-diagnostic-rendered-ansi"
    } else {
        "--message-format=json"
    });
    cmd.args(["--color", if opts.color { "always" } else { "never" }]);
    cmd.stdin(Stdio::null());
    cmd.stderr(if opts.show_progress { Stdio::inherit() } else { Stdio::piped() });
    cmd.stdout(Stdio::piped());
    let output = cmd.output().context("failed to start cargo")?;

    let mut build = Build {
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        ..Build::default()
    };
    parse_messages(&String::from_utf8_lossy(&output.stdout), &mut build);
    Ok(build)
}

/// The directories of the shared libraries that cargo reported building. Cargo
/// has changed where it puts them, so the runner reads the places and does not
/// guess them.
static LIBRARY_DIRS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

fn note_shared_libraries(msg: &Value) {
    let Some(files) = msg["filenames"].as_array() else {
        return;
    };
    for file in files.iter().filter_map(Value::as_str).map(Path::new) {
        let shared = matches!(file.extension().and_then(|e| e.to_str()), Some("so" | "dylib" | "dll"));
        if let (true, Some(dir), Ok(mut dirs)) = (shared, file.parent(), LIBRARY_DIRS.lock())
            && !dirs.iter().any(|known| known == dir)
        {
            dirs.push(dir.to_path_buf());
        }
    }
}

fn parse_messages(stdout: &str, build: &mut Build) {
    let mut seen = HashSet::new();
    for line in stdout.lines() {
        let Ok(msg) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if msg["reason"] == "compiler-artifact" {
            note_shared_libraries(&msg);
        }
        let Some(target) = msg["target"]["name"].as_str() else {
            continue;
        };
        if msg["target"]["kind"][0] != "bin" {
            continue;
        }
        match msg["reason"].as_str() {
            Some("compiler-artifact") => {
                if let Some(exe) = msg["executable"].as_str() {
                    build.executables.insert(target.to_string(), exe.into());
                }
            }
            Some("compiler-message") if msg["message"]["level"] == "error" => {
                if let Some(rendered) = msg["message"]["rendered"].as_str()
                    && seen.insert((target.to_string(), rendered.to_string()))
                {
                    build.errors.entry(target.to_string()).or_default().push_str(rendered);
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug)]
pub struct RunResult {
    pub success: bool,
    pub timed_out: bool,
    /// stdout and stderr, interleaved.
    pub output: String,
}

/// Run a built executable with a timeout, from the chapter directory (as cargo would).
pub fn execute(exe: &Path, package_dir: &Path, test: bool, color: bool, timeout: Duration) -> Result<RunResult> {
    let (mut reader, writer) = std::io::pipe()?;
    let mut child = {
        let mut cmd = Command::new(exe);
        cmd.current_dir(package_dir)
            .env("CARGO_MANIFEST_DIR", package_dir)
            .stdin(Stdio::null())
            .stdout(writer.try_clone()?)
            .stderr(writer);
        if dynamic_linking() {
            add_library_path(&mut cmd, exe);
        }
        if test {
            cmd.args(["--color", if color { "always" } else { "never" }]);
        }
        if !color {
            cmd.env("NO_COLOR", "1");
        }
        // `cmd` is dropped at the end of this block, closing our write ends.
        cmd.spawn().with_context(|| format!("failed to start {}", exe.display()))?
    };
    let collector = std::thread::spawn(move || {
        const LIMIT: usize = 64 * 1024;
        let mut kept = Vec::new();
        let mut chunk = [0u8; 8192];
        let mut truncated = false;
        while let Ok(n @ 1..) = reader.read(&mut chunk) {
            // Keep the tail: that's where panics and test summaries are.
            kept.extend_from_slice(&chunk[..n]);
            if kept.len() > 2 * LIMIT {
                kept.drain(..kept.len() - LIMIT);
                truncated = true;
            }
        }
        let text = String::from_utf8_lossy(&kept).into_owned();
        if truncated { format!("[... earlier output cut ...]\n{text}") } else { text }
    });

    let start = Instant::now();
    let (status, timed_out) = loop {
        if let Some(status) = child.try_wait()? {
            break (Some(status), false);
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            break (None, true);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let mut output = collector.join().unwrap_or_default();
    if timed_out {
        output.push_str(&format!(
            "\nStopped after {}s: the program never finished. Is something looping forever, or is the app never told to exit?\n",
            timeout.as_secs()
        ));
    }
    Ok(RunResult { success: status.is_some_and(|s| s.success()), timed_out, output })
}

#[derive(Debug)]
pub struct Outcome {
    pub passed: bool,
    pub output: String,
}

/// Build and, depending on its mode, run a single exercise.
pub fn check_exercise(root: &Path, ex: ExerciseRef<'_>, opts: BuildOptions) -> Result<Outcome> {
    let name = ex.name().to_string();
    let package = ex.chapter.package();
    let tests = ex.meta.mode == Mode::Test;
    let build = build(root, &package, std::slice::from_ref(&name), tests, opts)?;
    let Some(exe) = build.executables.get(&name) else {
        let mut output = build.errors.get(&name).cloned().unwrap_or_default();
        output.push_str(&build.stderr);
        if output.is_empty() {
            output = "cargo could not build this exercise (see the messages above)\n".into();
        }
        return Ok(Outcome { passed: false, output });
    };
    if ex.meta.mode == Mode::Compile {
        return Ok(Outcome { passed: true, output: String::new() });
    }
    let package_dir = root.join("exercises").join(&ex.chapter.dir);
    let run = execute(exe, &package_dir, tests, opts.color, RUN_TIMEOUT)?;
    Ok(Outcome { passed: run.success, output: run.output })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_where_shared_libraries_are() {
        let stdout = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"bevy_dylib","kind":["dylib"]},"filenames":["/t/build/bevy_dylib/abc/out/libbevy_dylib.so"]}"#,
            "
",
            r#"{"reason":"compiler-artifact","target":{"name":"serde","kind":["lib"]},"filenames":["/t/elsewhere/libserde.rlib"]}"#,
            "
",
        );
        parse_messages(stdout, &mut Build::default());
        let dirs = LIBRARY_DIRS.lock().unwrap();
        assert!(dirs.contains(&PathBuf::from("/t/build/bevy_dylib/abc/out")));
        assert!(!dirs.contains(&PathBuf::from("/t/elsewhere")));
    }

    #[test]
    fn parses_artifacts_and_errors_per_bin() {
        let stdout = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"a","kind":["bin"]},"executable":"/t/a"}"#,
            "\n",
            r#"{"reason":"compiler-message","target":{"name":"b","kind":["bin"]},"message":{"level":"error","rendered":"boom\n"}}"#,
            "\n",
            r#"{"reason":"compiler-message","target":{"name":"a","kind":["bin"]},"message":{"level":"warning","rendered":"meh"}}"#,
            "\nnot json\n",
        );
        let mut build = Build::default();
        parse_messages(stdout, &mut build);
        assert_eq!(build.executables["a"], PathBuf::from("/t/a"));
        assert_eq!(build.errors["b"], "boom\n");
        assert!(!build.errors.contains_key("a"));
    }
}
