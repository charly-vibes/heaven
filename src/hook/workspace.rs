//! A fingerprint of the working tree.
//!
//! Purpose: tell whether any file changed since evidence was minted.
//! Responsibilities: hash tracked and untracked, not ignored, files with git,
//! leaving the repository's index and object store untouched.
//! Rationale: git already knows the ignore rules and caches file hashes in its
//! index, so staging everything into a private copy of that index is both
//! right and cheap.

use super::digest;
use crate::HeavenError;
use std::fs::{DirBuilder, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Variables that would point git at another repository, index, or store;
/// git sets some of them itself when it runs hooks.
const INHERITED: [&str; 6] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
];

/// Settings that would write into the repository, start a daemon, run a hook,
/// or reject a file.
const SETTINGS: [&str; 6] = [
    "core.splitIndex=false",
    "core.fsmonitor=false",
    "core.hooksPath=/dev/null",
    "core.safecrlf=false",
    // Loose objects land in a private store that is deleted afterwards.
    "core.looseCompression=0",
    // Stage lines quote exotic paths by default; read them verbatim instead.
    "core.quotePath=off",
];

/// A digest of everything in the worktree that holds `root`: the git tree id
/// of its tracked and untracked, not ignored, files, the recursive digest of
/// every nested repository, and whatever git refused to add.
pub(super) fn fingerprint(root: &Path) -> Result<String, HeavenError> {
    let git_dir = absolute_git_dir(root)?;
    let scratch = Scratch::create(&git_dir)?;
    copy_index(&git_path(root, "index")?, &scratch.index())?;
    let isolated = Isolated {
        root,
        objects: git_path(root, "objects")?,
        index: scratch.index(),
        objects_dir: scratch.objects(),
    };
    let staged = isolated.run(&["add", "--sparse", "--ignore-errors", "-A"])?;
    let tree = isolated.run(&["write-tree"])?.stdout;
    let nested = nested_repositories(&isolated)?;
    let combined = [tree, nested, digest::sha256(staged.stderr.as_bytes())].join(" ");
    Ok(digest::sha256(combined.as_bytes()))
}

/// One `git` invocation against the private index and object store.
struct Isolated<'a> {
    root: &'a Path,
    objects: PathBuf,
    index: PathBuf,
    objects_dir: PathBuf,
}

impl Isolated<'_> {
    fn run(&self, args: &[&str]) -> Result<Output, HeavenError> {
        let mut command = git(self.root);
        command
            .args(args)
            .env("GIT_INDEX_FILE", &self.index)
            .env("GIT_OBJECT_DIRECTORY", &self.objects_dir)
            .env("GIT_ALTERNATE_OBJECT_DIRECTORIES", quoted(&self.objects));
        let done = command.output()?;
        let ok = done.status.success() || done.status.code() == Some(1);
        if !ok {
            let stderr = String::from_utf8_lossy(&done.stderr);
            let text = format!("cannot fingerprint the working tree: {}", stderr.trim());
            return Err(io::Error::other(text).into());
        }
        Ok(Output {
            stdout: String::from_utf8_lossy(&done.stdout).trim().to_owned(),
            stderr: String::from_utf8_lossy(&done.stderr).into_owned(),
        })
    }

    /// The `mode 160000` entries of the staged index: nested repositories,
    /// each with the gitlink id recorded for it. A stage line reads
    /// `<mode> <object> <stage>␉<path>`; the path is everything after the
    /// stage, so a space inside it stays one name.
    fn nested(&self) -> Result<Vec<(String, String)>, HeavenError> {
        let staged = self.run(&["ls-files", "--stage"])?;
        Ok(staged
            .stdout
            .lines()
            .filter(|line| line.starts_with("160000 "))
            .filter_map(|line| {
                let (head, path) = line.split_once('\t')?;
                let recorded = head.split_whitespace().nth(1)?;
                Some((path.to_owned(), recorded.to_owned()))
            })
            .collect())
    }
}

struct Output {
    stdout: String,
    stderr: String,
}

/// The recursive fingerprint of every nested repository, sorted for stability.
fn nested_repositories(isolated: &Isolated<'_>) -> Result<String, HeavenError> {
    let mut ids = Vec::new();
    for (path, recorded) in isolated.nested()? {
        let inside = isolated.root.join(&path);
        // A gitlink with no checkout has no worktree to fingerprint: nothing
        // the superproject tracks can drift under it, so the recorded id IS
        // its state. Git leaves the path absent, or holding whatever was
        // there before the submodule was ever initialised.
        let id = if inside.join(".git").exists() {
            fingerprint(&inside).map_err(|e| nested_error(&inside, e.to_string()))?
        } else {
            recorded
        };
        ids.push(format!("{path}={id}"));
    }
    ids.sort();
    Ok(ids.join(" "))
}

fn nested_error(inside: &Path, error: String) -> HeavenError {
    crate::HeavenError::Parse(format!(
        "cannot fingerprint nested repository {inside:?}: {error}"
    ))
}

/// The absolute path of the git directory of `root`.
fn absolute_git_dir(root: &Path) -> Result<PathBuf, HeavenError> {
    let mut command = git(root);
    command.arg("rev-parse").arg("--absolute-git-dir");
    let text = output(command)?;
    Ok(PathBuf::from(text))
}

fn git(root: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(root);
    for setting in SETTINGS {
        command.args(["-c", setting]);
    }
    for variable in INHERITED {
        command.env_remove(variable);
    }
    command
}

fn output(mut command: Command) -> Result<String, HeavenError> {
    let done = command.output()?;
    if !done.status.success() {
        let stderr = String::from_utf8_lossy(&done.stderr);
        let text = format!("cannot fingerprint the working tree: {}", stderr.trim());
        return Err(io::Error::other(text).into());
    }
    let text = String::from_utf8(done.stdout).map_err(io::Error::other)?;
    Ok(text.trim_end_matches(['\r', '\n']).to_owned())
}

/// The absolute path of a file inside the git directory of `root`.
fn git_path(root: &Path, name: &str) -> Result<PathBuf, HeavenError> {
    let mut command = git(root);
    command.args(["rev-parse", "--git-path", name]);
    Ok(std::path::absolute(root.join(output(command)?))?)
}

/// Quoted as git reads it, so a path separator in the path stays literal.
fn quoted(path: &Path) -> String {
    let text = path.to_string_lossy();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Copies the index with its modification time: git compares that time with
/// each file's to notice an edit made in the second the index was written.
fn copy_index(from: &Path, to: &Path) -> io::Result<()> {
    let modified = match std::fs::metadata(from) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        found => found?.modified()?,
    };
    std::fs::copy(from, to)?;
    File::options().write(true).open(to)?.set_modified(modified)
}

/// A private temporary directory, removed on drop.
struct Scratch(PathBuf);

impl Scratch {
    /// Inside the git directory, so a scratch file never changes the tree.
    fn create(git_dir: &Path) -> io::Result<Self> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let nanos = now.map_err(io::Error::other)?.as_nanos();
        let dir = git_dir.join(format!("heaven-scratch-{}-{nanos}", std::process::id()));
        private_dir().create(&dir)?;
        let scratch = Scratch(dir);
        std::fs::create_dir(scratch.objects())?;
        Ok(scratch)
    }

    fn index(&self) -> PathBuf {
        self.0.join("index")
    }

    fn objects(&self) -> PathBuf {
        self.0.join("objects")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The directory receives copies of source files: owner access only.
#[cfg(unix)]
fn private_dir() -> DirBuilder {
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = DirBuilder::new();
    builder.mode(0o700);
    builder
}

#[cfg(not(unix))]
fn private_dir() -> DirBuilder {
    DirBuilder::new()
}
