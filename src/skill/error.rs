//! Skill-document error discipline (design D12): unparseable *input* is
//! `Usage` (exit 2, no rule runs); a well-formed file violating the format's
//! shape is `Shape` carrying the lint rule name it projects to (exit 4).

use std::fmt;

/// Parse failure vs format-shape violation (design D12).
#[derive(Debug, Clone, PartialEq)]
pub enum SkillError {
    /// Unparseable input — exit 2 (usage/parse failure). No rule runs.
    Usage(String),
    /// Format-shape violation — exit 4. `rule` names the lint rule the
    /// error projects to (`frontmatter_valid`, `row_shape`).
    Shape { rule: &'static str, message: String },
}

impl SkillError {
    /// Exit code per the v0.1 discipline: 2 usage, 4 malformed shape.
    pub fn exit_code(&self) -> i32 {
        match self {
            SkillError::Usage(_) => 2,
            SkillError::Shape { .. } => 4,
        }
    }

    /// The lint rule name a shape violation projects to.
    pub fn rule(&self) -> Option<&'static str> {
        match self {
            SkillError::Usage(_) => None,
            SkillError::Shape { rule, .. } => Some(rule),
        }
    }
}

impl fmt::Display for SkillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkillError::Usage(m) => write!(f, "parse error: {m}"),
            SkillError::Shape { rule, message } => write!(f, "{rule}: {message}"),
        }
    }
}

impl std::error::Error for SkillError {}

pub(crate) fn usage(line: usize, message: impl fmt::Display) -> SkillError {
    SkillError::Usage(format!("line {line}: {message}"))
}

pub(crate) fn shape(rule: &'static str, message: impl fmt::Display) -> SkillError {
    SkillError::Shape {
        rule,
        message: message.to_string(),
    }
}
