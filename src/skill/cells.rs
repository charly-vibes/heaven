//! Typed cell parsers for table columns. Every parser takes a [`Cell`]
//! context (table, row, column) and the raw cell text, and reports
//! `row_shape` violations naming all three — the same message text the
//! monolithic parser produced.

use super::error::{SkillError, shape};
use super::{Evidence, ResourceRef, Section};

/// `—` (em-dash) is the null marker in every optional cell; an empty cell is
/// treated the same.
pub(crate) fn is_null(cell: &str) -> bool {
    cell.is_empty() || cell == "—"
}

/// Where a cell lives: its table, its row's ID, and its column name. Kept
/// small so parsers stay at ≤2 non-cell params.
pub(crate) struct Cell<'a> {
    pub(crate) table: Section,
    pub(crate) row: &'a str,
    pub(crate) column: &'a str,
}

impl Cell<'_> {
    /// The `table \`X\`, row \`Y\`: ` prefix every cell error opens with.
    fn prefix(&self) -> String {
        format!("table `{}`, row `{}`: ", self.table.name(), self.row)
    }

    fn row_shape(&self, body: impl std::fmt::Display) -> SkillError {
        shape("row_shape", format!("{}{body}", self.prefix()))
    }
}

/// Split on commas into non-empty trimmed entries; an empty entry means the
/// cell cannot be parsed (pipe-escaping hazard — fail loud, D12).
pub(crate) fn comma_list(ctx: &Cell<'_>, cell: &str) -> Result<Vec<String>, SkillError> {
    if is_null(cell) {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for part in cell.split(',') {
        let entry = part.trim();
        if entry.is_empty() {
            return Err(ctx.row_shape(format!(
                "unparseable cell in column `{}` (empty entry)",
                ctx.column
            )));
        }
        out.push(entry.to_string());
    }
    Ok(out)
}

/// Parse a `[[ID]]` reference set (`Implements`, `Verifies`). Every chunk of
/// the cell must be a well-formed reference or a separator.
pub(crate) fn ref_list(ctx: &Cell<'_>, cell: &str) -> Result<Vec<String>, SkillError> {
    if is_null(cell) {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    let mut rest = cell;
    while !rest.is_empty() {
        match next_ref(ctx, rest)? {
            Some((id, tail)) => {
                out.push(id);
                rest = tail;
            }
            // Only whitespace between references — a clean end.
            None => break,
        }
    }
    Ok(out)
}

/// The row-shape error for a malformed `[[ID]]` reference cell.
fn ref_error(ctx: &Cell<'_>) -> SkillError {
    ctx.row_shape(format!(
        "unparseable cell in column `{}`: expected `[[ID]]` references",
        ctx.column
    ))
}

/// Consume one `[[ID]]` plus trailing separator from `rest`. `Ok(None)` when
/// only whitespace remains; `Err` on a malformed chunk.
fn next_ref<'a>(ctx: &Cell<'_>, rest: &'a str) -> Result<Option<(String, &'a str)>, SkillError> {
    let unparseable = || ref_error(ctx);
    let Some(i) = rest.find("[[") else {
        return if rest.trim().is_empty() {
            Ok(None)
        } else {
            Err(unparseable())
        };
    };
    if rest[..i].trim().chars().any(|c| c != ',') {
        return Err(unparseable());
    }
    let after = &rest[i + 2..];
    let Some(j) = after.find("]]") else {
        return Err(unparseable());
    };
    let id = after[..j].trim();
    if id.is_empty() || id.contains('[') || id.contains(']') {
        return Err(unparseable());
    }
    Ok(Some((id.to_string(), &after[j + 2..])))
}

/// Numeric cells: three column vocabularies over one parse discipline.
/// `phrase` completes the message as "column `X` must be {phrase}, got `Y`".
pub(crate) fn parse_num<T: std::str::FromStr>(
    ctx: &Cell<'_>,
    cell: &str,
    phrase: &str,
) -> Result<Option<T>, SkillError> {
    if is_null(cell) {
        return Ok(None);
    }
    cell.parse::<T>().map(Some).map_err(|_| {
        ctx.row_shape(format!(
            "column `{}` must be {phrase}, got `{cell}`",
            ctx.column
        ))
    })
}

pub(crate) fn parse_evidence(ctx: &Cell<'_>, cell: &str) -> Result<Evidence, SkillError> {
    match cell {
        "yes" => Ok(Evidence::Yes),
        "no" => Ok(Evidence::No),
        _ => Err(ctx.row_shape(format!(
            "column `{}` must be `yes` or `no`, got `{cell}`",
            ctx.column
        ))),
    }
}

pub(crate) fn parse_resource_ref(cell: &str) -> ResourceRef {
    if is_null(cell) {
        ResourceRef::None
    } else if let Some(anchor) = cell.strip_prefix('#') {
        ResourceRef::Anchor(anchor.to_string())
    } else {
        ResourceRef::Path(cell.to_string())
    }
}

/// Extract a `[ID]` prefix from heading text: `### [STEP-002] Run preflight`.
pub(crate) fn bracket_id(text: &str) -> Option<&str> {
    let rest = text.strip_prefix('[')?;
    let i = rest.find(']')?;
    let id = &rest[..i];
    (!id.is_empty() && !id.chars().any(char::is_whitespace)).then_some(id)
}

/// Count raw GFM cells on one physical table-row line: unescaped `|`
/// delimit cells, `\|` is a literal pipe. pulldown-cmark normalizes body
/// rows to the header's arity (dropping excess, auto-filling missing
/// cells), so misalignment is only visible in the raw line — a broken row
/// is parse-failure material (exit 2), never silently normalized.
pub(crate) fn raw_cell_count(line: &str) -> usize {
    let trimmed = line.trim();
    let pipes = trimmed
        .chars()
        .scan(false, |escaped, c| {
            let count = (c == '|' && !*escaped) as usize;
            *escaped = c == '\\' && !*escaped;
            Some(count)
        })
        .sum::<usize>();
    let mut cells = pipes + 1;
    if trimmed.starts_with('|') {
        cells -= 1;
    }
    if trimmed.ends_with('|') {
        cells -= 1;
    }
    cells.max(1)
}

/// Extract the id from `<a id="report-template"></a>` html.
pub(crate) fn html_anchor(html: &str) -> Option<&str> {
    let start = html.find("<a id=\"")? + "<a id=\"".len();
    let rest = &html[start..];
    let end = rest.find('"')?;
    (!rest[..end].is_empty()).then_some(&rest[..end])
}

/// Collect the `[[ID]]` references cited anywhere in a fenced block body.
pub(crate) fn cited_refs(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(i) = rest.find("[[") {
        let after = &rest[i + 2..];
        match after.find("]]") {
            Some(j) => {
                let id = after[..j].trim();
                if !id.is_empty() {
                    out.push(id.to_string());
                }
                rest = &after[j + 2..];
            }
            None => break,
        }
    }
    out
}
