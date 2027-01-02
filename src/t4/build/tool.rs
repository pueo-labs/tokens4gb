//! Runs the RGBDS programs. A source file decides what they do, so each has to
//! end in time and may not write more than a person reads.

use super::super::shelf::paths::Scratch;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const TIME: Duration = Duration::from_secs(30);
/// Bytes a program may say.
const WORDS: u64 = 1 << 20;

pub enum Failure {
    Missing(String),
    /// It did not end by itself.
    Stuck(String),
    Broken(String),
}

pub struct Said {
    pub good: bool,
    /// What the source asked to print.
    pub out: String,
    /// Errors and warnings.
    pub problems: String,
}

/// Run `name` in `folder`. What it says goes through files in `scratch`.
pub fn run(name: &str, args: &[&str], folder: &Path, scratch: &Scratch) -> Result<Said, Failure> {
    run_for(name, args, folder, scratch, TIME)
}

fn run_for(
    name: &str,
    args: &[&str],
    folder: &Path,
    scratch: &Scratch,
    time: Duration,
) -> Result<Said, Failure> {
    let broken = |e: std::io::Error| Failure::Broken(format!("cannot run {name}: {e}"));
    let paths = ["out", "problems"].map(|end| scratch.path().join(format!("{name}-{end}.txt")));
    let [out, problems] = [0, 1].map(|i| File::create(&paths[i]));
    let mut child = Command::new(name)
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::null())
        .stdout(out.map_err(broken)?)
        .stderr(problems.map_err(broken)?)
        .spawn()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => Failure::Missing(name.into()),
            _ => broken(e),
        })?;
    let start = Instant::now();
    let mut nap = Duration::from_millis(1);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(broken)? {
            break status;
        }
        let long = |path| std::fs::metadata(path).is_ok_and(|m| m.len() > WORDS);
        if start.elapsed() > time || paths.iter().any(long) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(Failure::Stuck(format!(
                "{name} did not come to an end. A REPT or a macro that repeats itself for ever can do that, or an INCBIN of something that is not a plain file"
            )));
        }
        std::thread::sleep(nap);
        nap = (nap * 2).min(Duration::from_millis(50));
    };
    let words = |path: &Path| {
        let mut bytes = Vec::new();
        let _ = File::open(path).and_then(|file| file.take(WORDS).read_to_end(&mut bytes));
        let text = String::from_utf8_lossy(&bytes);
        text.replace(|c: char| c.is_control() && c != '\n', " ")
    };
    Ok(Said {
        good: status.success(),
        out: words(&paths[0]),
        problems: words(&paths[1]),
    })
}

/// What `name --version` answers, or nothing if it is not installed.
pub fn version(name: &str) -> Option<String> {
    let scratch = Scratch::new().ok()?;
    let said = run(name, &["--version"], scratch.path(), &scratch).ok()?;
    let all = [said.out, said.problems].concat();
    let first = all.lines().next().filter(|_| said.good)?;
    Some(first.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_is_not_there_is_missing() {
        let scratch = Scratch::new().unwrap();
        let said = run("t4-no-such-program", &[], scratch.path(), &scratch);
        assert!(matches!(said, Err(Failure::Missing(name)) if name == "t4-no-such-program"));
        assert_eq!(version("t4-no-such-program"), None);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_never_ends_is_stopped() {
        let scratch = Scratch::new().unwrap();
        let time = Duration::from_millis(50);
        let said = run_for("sleep", &["20"], scratch.path(), &scratch, time);
        assert!(matches!(said, Err(Failure::Stuck(_))));
        let said = run_for("yes", &[], scratch.path(), &scratch, TIME);
        assert!(matches!(said, Err(Failure::Stuck(_))));
    }
}
