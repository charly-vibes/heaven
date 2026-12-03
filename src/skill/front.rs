//! YAML frontmatter splitting and validation.

use serde::Deserialize;

use super::Frontmatter;
use super::ears::{EARS_SHAPES, ears_matches};
use super::error::{SkillError, shape};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFrontmatter {
    id: Option<String>,
    kind: Option<String>,
    version: Option<String>,
    statement: Option<String>,
}

/// Split the leading YAML frontmatter block. Returns the YAML text and the
/// byte offset of the body (everything after the closing `---` line).
pub(crate) fn split_frontmatter(text: &str) -> Result<(&str, usize), SkillError> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or_else(|| SkillError::Usage("no YAML frontmatter block at byte 0".to_string()))?;
    let mut pos = 4;
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if trimmed == "---" {
            return Ok((&text[4..pos], pos + line.len()));
        }
        pos += line.len();
    }
    Err(SkillError::Usage(
        "unterminated frontmatter block: no closing `---`".to_string(),
    ))
}

/// The four required fields, in declaration order.
fn required_fields(raw: RawFrontmatter) -> Result<Frontmatter, SkillError> {
    let missing = |field: &str| {
        shape(
            "frontmatter_valid",
            format!("missing frontmatter field `{field}`"),
        )
    };
    Ok(Frontmatter {
        id: raw.id.ok_or_else(|| missing("id"))?,
        kind: raw.kind.ok_or_else(|| missing("kind"))?,
        version: raw.version.ok_or_else(|| missing("version"))?,
        statement: raw.statement.ok_or_else(|| missing("statement"))?,
    })
}

/// `kind` is pinned to `skill`; `statement` must match exactly one of the
/// five EARS patterns (D10).
fn validate_kind_and_statement(fm: &Frontmatter) -> Result<(), SkillError> {
    if fm.kind != "skill" {
        return Err(shape(
            "frontmatter_valid",
            format!("frontmatter `kind` must be `skill`, got `{}`", fm.kind),
        ));
    }
    if !ears_matches(&fm.statement) {
        return Err(shape(
            "frontmatter_valid",
            format!(
                "frontmatter `statement` matches none of the five EARS patterns; {EARS_SHAPES}"
            ),
        ));
    }
    Ok(())
}

pub(crate) fn parse_frontmatter(yaml: &str) -> Result<Frontmatter, SkillError> {
    let raw: RawFrontmatter = serde_yaml::from_str(yaml).map_err(|e| {
        let line = e.location().map_or(1, |l| l.line() + 1);
        SkillError::Usage(format!("invalid frontmatter YAML at line {line}: {e}"))
    })?;
    let fm = required_fields(raw)?;
    validate_kind_and_statement(&fm)?;
    Ok(fm)
}
