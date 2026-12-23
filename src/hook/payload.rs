//! Claude Code's hook payload, reduced to what the gate needs.
//!
//! Purpose: turn hook JSON into a `Call`, or nothing when it is not a Bash
//! tool event.
//! Responsibilities: pick the fields used, check the session id, and derive
//! the exit code that was actually observed.
//! Rationale: a success event does not prove exit 0 (background launches and
//! interruptions arrive as one too), so an exit is reported only when nothing
//! contradicts it. Other tools' inputs are never interpreted.

use crate::HeavenError;
use serde::Deserialize;
use serde_json::Value;
use std::path::PathBuf;

/// Response fields whose presence means exit 0 was not observed: the command
/// is still running, or ended with a nonzero exit that is not an error (`diff`).
const DISQUALIFYING: [&str; 2] = ["backgroundTaskId", "returnCodeInterpretation"];

#[derive(Deserialize)]
struct Payload {
    hook_event_name: String,
    tool_name: Option<String>,
    session_id: Option<String>,
    cwd: Option<PathBuf>,
    #[serde(default)]
    tool_input: Value,
    #[serde(default)]
    tool_response: Value,
    #[serde(default)]
    error: Value,
    #[serde(default)]
    is_interrupt: Value,
}

pub(super) enum Moment {
    Before,
    /// The command finished with this exit code.
    After(i64),
    /// The command ended, or was launched, without a known exit code.
    Unobserved,
}

/// One Bash tool call.
pub(super) struct Call {
    pub moment: Moment,
    pub command: String,
    pub session: String,
    pub cwd: PathBuf,
}

/// Reads a payload; `None` when the event is not about a Bash call.
pub(super) fn parse(input: &str) -> Result<Option<Call>, HeavenError> {
    let payload: Payload =
        serde_json::from_str(&repair(input)).map_err(|e| invalid(format!("hook payload: {e}")))?;
    let Some(moment) = moment(&payload) else {
        return Ok(None);
    };
    let command = payload.tool_input.get("command").and_then(Value::as_str);
    Ok(Some(Call {
        moment,
        command: command.ok_or_else(|| missing("tool_input.command"))?.into(),
        session: plain_name(payload.session_id)?,
        cwd: payload.cwd.ok_or_else(|| missing("cwd"))?,
    }))
}

fn moment(payload: &Payload) -> Option<Moment> {
    if payload.tool_name.as_deref() != Some("Bash") {
        return None;
    }
    let exit = match payload.hook_event_name.as_str() {
        "PreToolUse" => return Some(Moment::Before),
        "PostToolUse" => success_exit(payload),
        "PostToolUseFailure" => failure_exit(payload),
        _ => return None,
    };
    Some(exit.map_or(Moment::Unobserved, Moment::After))
}

fn success_exit(payload: &Payload) -> Option<i64> {
    let response = payload.tool_response.as_object()?;
    let disqualified = DISQUALIFYING
        .iter()
        .any(|field| response.get(*field).is_some_and(|v| !v.is_null()));
    let stopped = is_true(response.get("interrupted"));
    let background = is_true(payload.tool_input.get("run_in_background"));
    (!(disqualified || stopped || background)).then_some(0)
}

fn failure_exit(payload: &Payload) -> Option<i64> {
    if is_true(Some(&payload.is_interrupt)) {
        return None;
    }
    let first = payload.error.as_str()?.lines().next()?;
    first.strip_prefix("Exit code ")?.trim().parse().ok()
}

fn is_true(value: Option<&Value>) -> bool {
    value.and_then(Value::as_bool) == Some(true)
}

/// The id names files, so it may not hold separators or dots.
fn plain_name(id: Option<String>) -> Result<String, HeavenError> {
    let id = id.ok_or_else(|| missing("session_id"))?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    if id.is_empty() || !id.bytes().all(plain) {
        return Err(invalid(format!(
            "hook payload: session_id {id:?} is not a plain name"
        )));
    }
    Ok(id)
}

/// Replaces a lone UTF-16 surrogate escape with U+FFFD: a stdout string cut
/// inside an emoji arrives as one, and serde_json rejects it.
fn repair(input: &str) -> String {
    let escapes: Vec<(usize, u32)> = input
        .match_indices("\\u")
        .filter_map(|(at, _)| surrogate(input, at))
        .collect();
    if escapes.is_empty() {
        return input.to_owned();
    }
    let mut fixed = String::with_capacity(input.len());
    let mut rest = input;
    for (at, high) in escapes {
        let (before, after) = rest.split_at(at);
        fixed.push_str(before);
        fixed.push_str(&pair(after, high));
        rest = &after[6..];
    }
    fixed.push_str(rest);
    fixed
}

/// The surrogate class of the `\u` escape at `at`, if it is one.
fn surrogate(input: &str, at: usize) -> Option<(usize, u32)> {
    let hex = input.get(at + 2..at + 6)?;
    let code = u32::from_str_radix(hex, 16).ok()?;
    if (0xD800..=0xDFFF).contains(&code) {
        Some((at, code))
    } else {
        None
    }
}

/// One escape rewritten: a high surrogate followed by its low one keeps the
/// pair, anything else becomes U+FFFD.
fn pair(escape: &str, high: u32) -> String {
    let alone = !(0xD800..=0xDBFF).contains(&high);
    let joined = escape.get(6..12).and_then(|low| {
        let low = u32::from_str_radix(low.strip_prefix("\\u")?, 16).ok()?;
        char::from_u32(0x1_0000 + ((high - 0xD800) << 10) + (low - 0xDC00))
    });
    if alone || joined.is_none() {
        return "\u{FFFD}".to_owned();
    }
    escape.get(..12).expect("two escapes").to_owned()
}

fn missing(field: &str) -> HeavenError {
    invalid(format!("hook payload: `{field}` is missing"))
}

fn invalid(text: String) -> HeavenError {
    HeavenError::Parse(text)
}
