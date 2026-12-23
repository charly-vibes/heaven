//! Matches a Bash call against the bound commands.
//!
//! Purpose: decide which observed transition, and which guards, a command
//! touches.
//! Responsibilities: `observed` (exact, for evidence) and `guarded` (loose,
//! for blocking), with the wrappers, assignments, and options that may sit
//! around a guard's words.
//! Rationale: a false match on evidence mints it and a missed match on a
//! guard lets an action through, so the two rules differ on purpose.

use super::shell;
use std::collections::BTreeMap;

/// Commands bound to each transition.
pub(super) type Commands = BTreeMap<String, Vec<String>>;

/// Shell words that can precede a command inside a segment.
const KEYWORDS: [&str; 10] = [
    "!", "{", "if", "then", "elif", "else", "while", "until", "do", "coproc",
];

/// Words that make a guard's command something else: its manual, or a preview.
const NOT_A_RUN: [&str; 3] = ["--help", "-h", "--dry-run"];

/// Options whose value is the following word (git's, before the subcommand).
const VALUED: [&str; 5] = ["-C", "-c", "--git-dir", "--work-tree", "--namespace"];

/// The transition whose declared command is the whole of `command`.
pub(super) fn observed<'a>(bound: &'a Commands, command: &str) -> Option<&'a str> {
    let given = normalize(command);
    bound
        .iter()
        .find(|(_, commands)| commands.iter().any(|c| normalize(c) == given))
        .map(|(name, _)| name.as_str())
}

/// Collapses blanks but keeps line breaks, which separate commands.
pub(super) fn normalize(command: &str) -> String {
    let lines: Vec<String> = command.trim().split('\n').map(collapse).collect();
    lines.join("\n")
}

fn collapse(line: &str) -> String {
    line.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The guard transitions `command` would fire, in segment order.
pub(super) fn guarded<'a>(bound: &'a Commands, command: &str) -> Vec<&'a str> {
    let script = shell::split(command);
    let matches = if script.clear { runs } else { mentions };
    script
        .segments
        .iter()
        .flat_map(|segment| {
            bound
                .iter()
                .filter(move |(_, guards)| guards.iter().any(|g| matches(g, segment)))
                .map(|(name, _)| name.as_str())
        })
        .collect()
}

fn runs(guard: &str, segment: &[String]) -> bool {
    starts_with(guard, invocation(segment))
}

/// The rule for unclear text: the guard may start at any word.
fn mentions(guard: &str, segment: &[String]) -> bool {
    (0..segment.len()).any(|i| starts_with(guard, &segment[i..]))
}

fn starts_with(guard: &str, words: &[String]) -> bool {
    let mut wanted = guard.split_whitespace();
    let (Some(head), Some((command, rest))) = (wanted.next(), words.split_first()) else {
        return false;
    };
    if basename(command) != basename(head) {
        return false;
    }
    let needle = Needle {
        git: basename(head) == "git",
        words: &wanted.collect::<Vec<_>>(),
    };
    needle.matches_rest(rest)
}

/// The guard's words, and whether its head is git (git's option grammar is
/// exact; other commands try both readings of an option's next word).
struct Needle<'a> {
    git: bool,
    words: &'a [&'a str],
}

impl Needle<'_> {
    /// Whether the guard's remaining words match `rest`, allowing options and
    /// their values in between.
    fn matches_rest(&self, words: &[String]) -> bool {
        self.step(words)
    }

    fn step(&self, words: &[String]) -> bool {
        let Some((word, rest)) = words.split_first() else {
            return self.words.is_empty();
        };
        let Some(next) = self.words.first() else {
            return !stops_the_run(self.git, words);
        };
        if word == next {
            return self.continue_with(&self.words[1..], rest);
        }
        // `cargo +nightly test`: the toolchain selection is never an operand.
        if word.starts_with('+') {
            return self.continue_with(self.words, rest);
        }
        if word.starts_with('-') {
            let valued = VALUED.contains(&word.as_str()) || (!self.git && !word.contains('='));
            let skipped = self.continue_with(self.words, rest);
            return skipped || (valued && self.after_value(rest));
        }
        false
    }

    fn continue_with(&self, words: &[&str], rest: &[String]) -> bool {
        Needle {
            git: self.git,
            words,
        }
        .matches_rest(rest)
    }

    /// The option's next word may be its value: matching succeeds when the
    /// value is the word the guard names, or when it is not and the guard
    /// continues after the value.
    fn after_value(&self, rest: &[String]) -> bool {
        let Some((value, after)) = rest.split_first() else {
            return false;
        };
        match self.words.split_first() {
            None => !stops_the_run(self.git, after),
            Some((next, tail)) if next == value => self.continue_with(tail, after),
            Some(_) => self.continue_with(self.words, after),
        }
    }
}

/// A guard that matched completely does not match a command that only reads.
fn stops_the_run(git: bool, words: &[String]) -> bool {
    git && words
        .first()
        .is_some_and(|word| NOT_A_RUN.contains(&word.as_str()))
}

fn basename(command: &str) -> &str {
    command.rsplit('/').next().unwrap_or(command)
}

/// A segment from its command word on.
fn invocation(segment: &[String]) -> &[String] {
    std::iter::successors(Some(segment), |words| {
        let (word, rest) = words.split_first()?;
        skip(word, rest)
    })
    .last()
    .unwrap_or_default()
}

/// What follows `word` when it only introduces the command.
fn skip<'a>(word: &str, rest: &'a [String]) -> Option<&'a [String]> {
    if KEYWORDS.contains(&word) || is_assignment(word) {
        return Some(rest);
    }
    wrapper_values(basename(word)).map(|valued| skip_options(valued, rest))
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        let name = name.strip_suffix('+').unwrap_or(name);
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// For a wrapper command, its options whose value is the following word.
fn wrapper_values(command: &str) -> Option<&'static [&'static str]> {
    match command {
        "exec" => Some(&[]),
        "nice" => Some(&["-n"]),
        "doas" => Some(&["-u"]),
        "ionice" => Some(&["-c", "-n", "-t"]),
        "sudo" => Some(&[
            "-u", "-g", "-h", "-p", "-C", "-D", "-R", "-T", "-U", "-r", "-t", "--user", "--group",
        ]),
        "env" => Some(&["-u", "-C", "--unset", "--chdir"]),
        "time" => Some(&["-f", "-o"]),
        "command" | "nohup" => Some(&[]),
        _ => None,
    }
}

fn skip_options<'a>(valued: &[&str], words: &'a [String]) -> &'a [String] {
    std::iter::successors(Some(words), |rest| {
        let option = rest.first().filter(|w| w.starts_with('-'))?;
        let taken = 1 + usize::from(valued.contains(&option.as_str()));
        Some(rest.get(taken..).unwrap_or_default())
    })
    .last()
    .unwrap_or_default()
}
