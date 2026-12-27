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
/// inside an emoji arrives as one, and serde_json rejects it. A high escape
/// followed by its low one is a valid pair and stays as written.
fn repair(input: &str) -> String {
    let mut fixed = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(at) = rest.find("\\u") {
        let escape = &rest[at..];
        match surrogate(escape) {
            Some(true) => {
                fixed.push_str(&rest[..at + 12]);
                rest = &escape[12..];
            }
            Some(false) => {
                fixed.push_str(&rest[..at]);
                fixed.push('\u{FFFD}');
                rest = &escape[6..];
            }
            None => {
                fixed.push_str(&rest[..at + 2]);
                rest = &escape[2..];
            }
        }
    }
    fixed.push_str(rest);
    fixed
}

/// The escape at the head of `text` (`\uXXXX…`): `Some(true)` when it is a
/// high surrogate directly followed by its low one, `Some(false)` when it is
/// any other surrogate escape — a lone one, or a high whose continuation is
/// missing or not low — and `None` when the four hex digits are missing, not
/// hex, or no surrogate class at all.
fn surrogate(text: &str) -> Option<bool> {
    let code = u32::from_str_radix(text.get(2..6)?, 16).ok()?;
    match code {
        0xD800..=0xDBFF => Some(matches!(
            text.get(8..12)
                .and_then(|hex| u32::from_str_radix(hex, 16).ok()),
            Some(0xDC00..=0xDFFF)
        )),
        0xDC00..=0xDFFF => Some(false),
        _ => None,
    }
}

fn missing(field: &str) -> HeavenError {
    invalid(format!("hook payload: `{field}` is missing"))
}

fn invalid(text: String) -> HeavenError {
    HeavenError::Parse(text)
}
#[cfg(test)]
mod tests {
    use super::*;

    /// A PreToolUse payload running `command`.
    fn bash(command: &str) -> String {
        format!(
            r#"{{"hook_event_name":"PreToolUse","tool_name":"Bash","session_id":"s-1","cwd":"/tmp/w","tool_input":{{"command":"{command}"}}}}"#
        )
    }

    /// The call `payload` describes, which must be a Bash call.
    fn call(payload: &str) -> Call {
        parse(payload).expect("parses").expect("a Bash call")
    }

    #[test]
    fn a_lone_high_surrogate_parses_as_replacement() {
        let call = call(&bash(r#"grep \"\ud83d\" notes"#));
        assert_eq!(call.command, "grep \"\u{FFFD}\" notes");
    }

    #[test]
    fn a_lone_low_surrogate_parses_as_replacement() {
        let call = call(&bash(r#"grep \"\udc83\" notes"#));
        assert_eq!(call.command, "grep \"\u{FFFD}\" notes");
    }

    #[test]
    fn a_valid_surrogate_pair_keeps_the_emoji() {
        let call = call(&bash(r#"echo \"\ud83d\ude00\""#));
        assert_eq!(call.command, "echo \"\u{1F600}\"");
    }

    #[test]
    fn two_lone_surrogates_parse() {
        let call = call(&bash(r#"grep \"\ud83d\ud83d\" f"#));
        assert_eq!(call.command, "grep \"\u{FFFD}\u{FFFD}\" f");
    }

    #[test]
    fn a_high_before_a_non_surrogate_escape_parses() {
        let call = call(&bash(r#"echo \"\ud83d\u0041\""#));
        assert_eq!(call.command, "echo \"\u{FFFD}A\"");
    }

    #[test]
    fn a_cut_emoji_in_captured_output_parses() {
        let payload = r#"{"hook_event_name":"PostToolUse","tool_name":"Bash","session_id":"s-1","cwd":"/tmp/w","tool_input":{"command":"cat f"},"tool_response":{"stdout":"cut \ud83d here"}}"#;
        let call = call(payload);
        assert_eq!(call.command, "cat f");
        assert!(matches!(call.moment, Moment::After(0)));
    }
}
