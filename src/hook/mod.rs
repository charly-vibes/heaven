//! Claude Code hook: gates Bash calls with a net.
//!
//! Purpose: deny a guarded command until the evidence it needs was observed,
//! and mint that evidence only from exit codes the harness reported.
//! Responsibilities: `run` ties payload, bindings, session log, and working
//! tree fingerprint together and words the answers; the parts live in the
//! submodules and the decisions in [`crate::gate`].
//! Rationale: the hook never answers `allow`, since that would skip the user's
//! own permission rules, and every failure is an error the caller must turn
//! into a block.

use crate::HeavenError;
use crate::gate::{self, Decision, Phase, Request, Verdict};
use crate::replay::ReplayEvent;
use bindings::Bindings;
use payload::{Call, Moment};
use serde_json::{Value, json};
use session::{Entry, Session, Trace};
use std::path::{Path, PathBuf};
use std::process::Command;

mod answers;
mod bindings;
mod command;
mod digest;
mod payload;
mod rough;
mod session;
mod shell;
mod stale;
mod valid;
mod workspace;

pub struct HookArgs<'a> {
    pub bind: &'a Path,
    pub state_dir: Option<&'a Path>,
    /// Record decisions but never block.
    pub audit: bool,
}

/// Handles one hook payload; `Ok(Some(json))` must be printed to stdout,
/// `Ok(None)` means print nothing.
pub fn run(args: &HookArgs<'_>, input: &str) -> Result<Option<Value>, HeavenError> {
    let Some(call) = payload::parse(input)? else {
        return Ok(None);
    };
    let bindings = Bindings::load(args.bind)?;
    let root = project_root(&call.cwd);
    let hits = Hits::find(&bindings, &call, &root);
    if hits.observed.is_none() && hits.guards.is_empty() {
        return Ok(None);
    }
    let judged = Judged {
        bindings: &bindings,
        args,
        root: &root,
        hits: &hits,
    };
    judged.desk(&call)
}

/// Everything one call is judged against, bundled for its helpers.
struct Judged<'a> {
    bindings: &'a Bindings,
    args: &'a HookArgs<'a>,
    root: &'a Path,
    hits: &'a Hits<'a>,
}

impl Judged<'_> {
    /// Open the session, note file changes, decide.
    fn desk(&self, call: &Call) -> Result<Option<Value>, HeavenError> {
        let state = session::state_dir(self.args.state_dir)?;
        outside_worktree(self.root, &state)?;
        let mut desk = Desk {
            bindings: self.bindings,
            command: &call.command,
            audit: self.args.audit,
            // Opened before the fingerprint: it holds the lock.
            session: Session::open(&state, &call.session, &self.bindings.net_digest)?,
            tree: workspace::fingerprint(self.root)?,
        };
        desk.note_change()?;
        match call.moment {
            Moment::Before => desk.before(&self.hits.guards),
            Moment::After(exit) => desk.after(Some(exit), self.hits),
            Moment::Unobserved => desk.after(None, self.hits),
        }
    }
}

/// The tree the call happens in: the toplevel of the working directory when
/// it is inside a repository, else the project directory Claude Code runs in.
fn project_root(cwd: &Path) -> PathBuf {
    if let Some(toplevel) = git_toplevel(cwd) {
        return toplevel;
    }
    std::env::var_os("CLAUDE_PROJECT_DIR")
        .filter(|dir| !dir.is_empty())
        .map_or_else(|| cwd.to_path_buf(), PathBuf::from)
}

fn git_toplevel(cwd: &Path) -> Option<PathBuf> {
    let done = Command::new("git")
        .arg("-C")
        .arg(cwd)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;
    done.status
        .success()
        .then(|| PathBuf::from(String::from_utf8_lossy(&done.stdout).trim()))
        .filter(|path| !path.as_os_str().is_empty())
}

/// A session log inside the worktree would change the fingerprint it stores.
fn outside_worktree(root: &Path, state: &Path) -> Result<(), HeavenError> {
    let real = |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let (root, state) = (real(root), real(state));
    if state.starts_with(&root) {
        Err(crate::HeavenError::Parse(format!(
            "--state-dir {} is inside the worktree; its files would make evidence stale",
            state.display()
        )))
    } else {
        Ok(())
    }
}

/// The run happened inside the repository it counts for: same directory or a
/// subdirectory of it.
fn within(dir: &Path, root: &Path) -> bool {
    match (std::fs::canonicalize(dir), std::fs::canonicalize(root)) {
        (Ok(dir), Ok(root)) => dir == root || dir.starts_with(&root),
        _ => false,
    }
}

/// The bound transitions a call touches.
struct Hits<'a> {
    observed: Option<&'a str>,
    guards: Vec<&'a str>,
}

impl<'a> Hits<'a> {
    /// Only a known exit code can be evidence, but a guarded command may have
    /// run whatever the call reported.
    fn find(bindings: &'a Bindings, call: &Call, root: &Path) -> Self {
        let observed = match call.moment {
            Moment::Before | Moment::Unobserved => None,
            Moment::After(_) => command::observed(&bindings.observe, &call.command),
        };
        Hits {
            observed: observed.filter(|_| within(&call.cwd, root)),
            guards: command::guarded(&bindings.guard, &call.command),
        }
    }
}

/// One call being judged against its session.
struct Desk<'a> {
    bindings: &'a Bindings,
    command: &'a str,
    audit: bool,
    session: Session,
    tree: String,
}

impl Desk<'_> {
    fn before(&self, guards: &[&str]) -> Result<Option<Value>, HeavenError> {
        let mut log = self.session.events.clone();
        for guard in guards {
            let event = self.bindings.completed(guard);
            let request = Request {
                phase: Phase::Pre,
                event: &event,
            };
            let decision = self.judge(&log, &request)?;
            if decision.decision == Verdict::Allow {
                log.push(event);
            } else if !self.audit {
                let reason = format!("heaven: {}", self.refusal(&request, &decision));
                return Ok(Some(denial(&reason)));
            }
        }
        Ok(None)
    }

    /// `exit` is `None` when the call ended without a known exit code.
    fn after(&mut self, exit: Option<i64>, hits: &Hits<'_>) -> Result<Option<Value>, HeavenError> {
        if let (Some(name), Some(exit)) = (hits.observed, exit) {
            self.observe(name, exit)?;
        }
        for guard in &hits.guards {
            if let Some(reason) = self.settle(guard, exit)? {
                return Ok(Some(json!({ "decision": "block", "reason": reason })));
            }
        }
        Ok(None)
    }

    /// A failed run contradicts the evidence, so it withdraws it.
    fn observe(&mut self, name: &str, exit: i64) -> Result<(), HeavenError> {
        if self.bindings.expect_exit(name) != Some(exit) {
            return self.withdraw();
        }
        self.record(&self.bindings.completed(name)).map(drop)
    }

    /// The reason when the net refuses a guarded command that ran. It is logged
    /// only when its exit is the expected one: the exit is that of the whole
    /// call, so in `git commit; grep x` it says nothing about the commit.
    fn settle(&mut self, name: &str, exit: Option<i64>) -> Result<Option<String>, HeavenError> {
        let certain = exit.is_some() && exit == self.bindings.expect_exit(name);
        let event = self.bindings.completed(name);
        let request = Request {
            phase: Phase::Post,
            event: &event,
        };
        let decision = if certain {
            self.record(&event)?
        } else {
            self.judge(&self.session.events, &request)?
        };
        let refused = decision.decision != Verdict::Allow && !self.audit;
        Ok(refused.then(|| {
            let intro = answers::aftermath(certain, decision.decision);
            format!("heaven: {intro}; {}", self.refusal(&request, &decision))
        }))
    }

    fn record(&mut self, event: &ReplayEvent) -> Result<Decision, HeavenError> {
        let request = Request {
            phase: Phase::Post,
            event,
        };
        let decision = self.judge(&self.session.events, &request)?;
        if decision.decision == Verdict::Allow {
            self.append(vec![event.clone()])?;
        }
        Ok(decision)
    }

    /// Withdraws evidence when files differ from those of the last event.
    fn note_change(&mut self) -> Result<(), HeavenError> {
        match &self.session.last_tree {
            Some(tree) if *tree != self.tree => self.withdraw(),
            _ => Ok(()),
        }
    }

    fn withdraw(&mut self) -> Result<(), HeavenError> {
        self.append(stale::withdrawal(self.bindings, &self.session.events)?)
    }

    fn append(&mut self, events: Vec<ReplayEvent>) -> Result<(), HeavenError> {
        let entries = events.into_iter().map(|event| Entry {
            transition: event.transition,
            exit: event.exit,
            actor: event.actor,
            command: Some(self.command.to_owned()),
            tree: Some(self.tree.clone()),
        });
        self.session.append(entries.collect())
    }

    /// Decides and traces.
    fn judge(&self, log: &[ReplayEvent], request: &Request) -> Result<Decision, HeavenError> {
        let decision = gate::decide(&self.bindings.net, log, request);
        self.session.trace(&Trace {
            phase: request.phase,
            command: self.command,
            transition: &request.event.transition,
            decision: decision.decision,
            reason: decision.reason.as_deref(),
            tree: &self.tree,
        })?;
        Ok(decision)
    }
}

fn denial(reason: &str) -> Value {
    json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    })
}
