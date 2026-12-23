//! A session's log and decision trace on disk.
//!
//! Purpose: keep the harness's own record of what was observed.
//! Responsibilities: find the state directory, serialize writers with a file
//! lock, load the log, and append events and decisions as JSON lines.
//! Rationale: the lock is held for the life of a `Session`, because a decision
//! is only valid against the log it was made on. Nothing is created until a
//! bound command needs it.

use crate::HeavenError;
use crate::gate::{Phase, Verdict};
use crate::replay::ReplayEvent;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

/// One line of the log; replay reads the first three fields.
#[derive(Serialize, Deserialize)]
pub(super) struct Entry {
    pub transition: String,
    pub exit: Option<i64>,
    pub actor: Option<String>,
    pub command: Option<String>,
    pub tree: Option<String>,
}

impl Entry {
    fn into_event(self) -> ReplayEvent {
        ReplayEvent {
            transition: self.transition,
            exit: self.exit,
            actor: self.actor,
        }
    }
}

/// One line of the decision trace.
#[derive(Serialize)]
pub(super) struct Trace<'a> {
    pub phase: Phase,
    pub command: &'a str,
    pub transition: &'a str,
    pub decision: Verdict,
    pub reason: Option<&'a str>,
    pub tree: &'a str,
}

/// An open session; other hooks of the same session wait until it is dropped.
pub(super) struct Session {
    pub log_path: PathBuf,
    pub events: Vec<ReplayEvent>,
    /// The fingerprint stored with the last event.
    pub last_tree: Option<String>,
    trace_path: PathBuf,
    /// The log's kept last line awaits its newline; one goes before the next
    /// entry.
    torn_tail: bool,
    _lock: File,
}

impl Session {
    pub fn open(dir: &Path, id: &str, net_digest: &str) -> Result<Self, HeavenError> {
        std::fs::create_dir_all(dir)?;
        let lock = File::options()
            .create(true)
            .append(true)
            .open(dir.join(format!("{id}.lock")))?;
        lock.lock()?;
        rotate(dir, id, net_digest)?;
        let log_path = dir.join(format!("{id}.jsonl"));
        let (entries, torn_tail) = read_log(&log_path)?;
        Ok(Session {
            last_tree: entries.last().and_then(|e| e.tree.clone()),
            events: entries.into_iter().map(Entry::into_event).collect(),
            trace_path: dir.join(format!("{id}.decisions.jsonl")),
            log_path,
            torn_tail,
            _lock: lock,
        })
    }

    /// Writes all entries at once: a part of them would record the new
    /// fingerprint beside evidence that was not withdrawn yet.
    pub fn append(&mut self, entries: Vec<Entry>) -> Result<(), HeavenError> {
        let Some(last) = entries.last() else {
            return Ok(());
        };
        if self.torn_tail {
            append_text(&self.log_path, "\n")?;
            self.torn_tail = false;
        }
        let lines: String = entries.iter().map(json_line).collect::<Result<_, _>>()?;
        append_text(&self.log_path, &lines)?;
        self.last_tree = last.tree.clone();
        self.events
            .extend(entries.into_iter().map(Entry::into_event));
        Ok(())
    }

    pub fn trace(&self, trace: &Trace<'_>) -> Result<(), HeavenError> {
        append_text(&self.trace_path, &json_line(trace)?)
    }
}

/// The events, and whether the file's last line still awaits its newline. A
/// torn last line is a half-written entry: it is dropped, and the tree
/// fingerprint already covers the files it would have spoken about.
fn read_log(path: &Path) -> Result<(Vec<Entry>, bool), HeavenError> {
    let text = match std::fs::read_to_string(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((Vec::new(), false)),
        read => read?,
    };
    let torn_tail = !text.is_empty() && !text.ends_with('\n');
    let lines: Vec<&str> = text.lines().collect();
    let (entries, needs_newline) = parse_all(path, &lines, torn_tail)?;
    drop_torn_garbage(path, &text, torn_tail && !needs_newline)?;
    Ok((entries, needs_newline))
}

/// A torn line that parses is kept (one newline before the next entry); one
/// that does not is cut from the file, so it cannot confuse later readers.
fn drop_torn_garbage(path: &Path, text: &str, garbage: bool) -> Result<(), HeavenError> {
    if !garbage {
        return Ok(());
    }
    let keep = text.rfind('\n').map_or(0, |at| at + 1);
    let file = File::options().write(true).open(path)?;
    file.set_len(keep as u64)?;
    Ok(())
}

/// Every nonblank line parsed; a torn tail drops its half-written entry and
/// `needs_newline` says a kept one still awaits its newline.
fn parse_all(
    path: &Path,
    lines: &[&str],
    torn_tail: bool,
) -> Result<(Vec<Entry>, bool), HeavenError> {
    let total = lines.len();
    let parsed = lines
        .iter()
        .enumerate()
        .map(|(number, line)| (number + 1, *line))
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(number, line)| Line {
            path,
            number,
            text: line,
            torn_tail,
            total,
        })
        .map(|line| line.entry())
        .collect::<Result<Vec<Option<Entry>>, HeavenError>>()?;
    let needs_newline = torn_tail && serde_json::from_str::<Entry>(lines[lines.len() - 1]).is_ok();
    Ok((parsed.into_iter().flatten().collect(), needs_newline))
}

/// One log line: `None` for a torn tail, an error anywhere else.
struct Line<'a> {
    path: &'a Path,
    number: usize,
    text: &'a str,
    torn_tail: bool,
    total: usize,
}

impl Line<'_> {
    /// Parsed, or `None` when this line is the torn tail.
    fn entry(&self) -> Result<Option<Entry>, HeavenError> {
        match serde_json::from_str::<Entry>(self.text) {
            Ok(entry) => Ok(Some(entry)),
            Err(_) if self.torn_tail && self.number == self.total => Ok(None),
            Err(e) => Err(HeavenError::Parse(format!(
                "{} line {}: {e}",
                self.path.display(),
                self.number
            ))),
        }
    }
}

/// Starts a fresh log when the net changed: the old one is kept as
/// `<id>.<n>.jsonl`, and the trace records the switch.
fn rotate(dir: &Path, id: &str, net_digest: &str) -> Result<(), HeavenError> {
    let marker = dir.join(format!("{id}.net"));
    if std::fs::read(&marker).is_ok_and(|stored| stored == net_digest.as_bytes()) {
        return Ok(());
    }
    let log = dir.join(format!("{id}.jsonl"));
    if log.exists() {
        let kept = (1..)
            .map(|n| dir.join(format!("{id}.{n}.jsonl")))
            .find(|kept| !kept.exists())
            .expect("some free name");
        std::fs::rename(&log, kept)?;
        let switched = json_line(&NetChanged { net_changed: true })?;
        append_text(&dir.join(format!("{id}.decisions.jsonl")), &switched)?;
    }
    std::fs::write(&marker, net_digest)?;
    Ok(())
}

/// The trace line for a net that no longer matches the session's log.
#[derive(Serialize)]
struct NetChanged {
    net_changed: bool,
}

fn json_line(record: &impl Serialize) -> Result<String, HeavenError> {
    serde_json::to_string(record)
        .map(|json| json + "\n")
        .map_err(|e| HeavenError::Serialize(e.to_string()))
}

fn append_text(path: &Path, text: &str) -> Result<(), HeavenError> {
    File::options()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(text.as_bytes())?;
    Ok(())
}

/// The explicit directory, else `heaven` under the user's state directory.
pub(super) fn state_dir(explicit: Option<&Path>) -> Result<PathBuf, HeavenError> {
    explicit
        .map(Path::to_path_buf)
        .or_else(|| Some(from_env("XDG_STATE_HOME")?.join("heaven")))
        .or_else(|| Some(from_env("HOME")?.join(".local/state/heaven")))
        .or_else(|| Some(from_env("LOCALAPPDATA")?.join("heaven")))
        .ok_or_else(|| {
            let text = "no state directory: pass --state-dir or set XDG_STATE_HOME or HOME";
            HeavenError::Parse(text.to_owned())
        })
}

fn from_env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}
