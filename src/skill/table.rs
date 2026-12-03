//! Table-scan machinery: the per-table state, header finalization, raw
//! arity errors, and the six-section completeness requirement.

use std::collections::BTreeMap;

use super::error::{SkillError, shape, usage};
use pulldown_cmark::TagEnd;

use super::Section;

/// One table being scanned: its section, header, and the cell under
/// assembly.
pub(crate) struct TableState {
    pub(crate) section: Section,
    pub(crate) in_head: bool,
    pub(crate) header: Vec<String>,
    pub(crate) col: BTreeMap<String, usize>,
    pub(crate) cells: Vec<String>,
    pub(crate) cell: String,
}

impl TableState {
    pub(crate) fn new(section: Section) -> Self {
        TableState {
            section,
            in_head: false,
            header: Vec::new(),
            col: BTreeMap::new(),
            cells: Vec::new(),
            cell: String::new(),
        }
    }
}

pub(crate) fn is_table_end(tag: TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::Table | TagEnd::TableHead | TagEnd::TableRow | TagEnd::TableCell
    )
}

/// Validate the assembled header against the section's column schema and
/// build the name → index map. Column *order* is not normative —
/// membership is (unknown columns in known tables are errors).
pub(crate) fn finish_head(t: &mut TableState) -> Result<(), SkillError> {
    t.in_head = false;
    t.header = std::mem::take(&mut t.cells);
    validate_header(t.section, &t.header)?;
    t.col = t
        .header
        .iter()
        .enumerate()
        .map(|(i, n)| (n.clone(), i))
        .collect();
    Ok(())
}

/// Column *order* is not normative — membership is: every header name must
/// be in the section's schema (unknown columns in known tables are errors).
fn validate_header(section: Section, header: &[String]) -> Result<(), SkillError> {
    let schema = section.schema();
    if section == Section::Unknown {
        return Ok(());
    }
    for name in header {
        if !schema.contains(&name.as_str()) {
            return Err(shape(
                "row_shape",
                format!(
                    "table `{}`: unknown column `{name}`; expected one of {}",
                    section.name(),
                    schema.join(", ")
                ),
            ));
        }
    }
    Ok(())
}

/// The row-arity violation at `line`, if any: raw cell count first (the
/// physical line is authoritative), then the normalized count.
pub(crate) fn row_arity_error(t: &TableState, line: usize, raw: usize) -> Option<SkillError> {
    let expected = t.header.len();
    if raw != expected {
        return Some(usage(
            line,
            format!(
                "table `{}`: broken row — {raw} cells, expected {expected}",
                t.section.name()
            ),
        ));
    }
    if t.cells.len() != expected {
        return Some(usage(
            line,
            format!(
                "table `{}`: row has {} cells, expected {expected}",
                t.section.name(),
                t.cells.len()
            ),
        ));
    }
    None
}

/// Every one of the six v1 sections must be present (forward-compatible
/// sections outside the set are ignored; missing ones are shape errors).
pub(crate) fn require_sections(seen: &[Section]) -> Result<(), SkillError> {
    const ALL_SECTIONS: [Section; 6] = [
        Section::Requirements,
        Section::Places,
        Section::Transitions,
        Section::Ports,
        Section::Scenarios,
        Section::Resources,
    ];
    for sec in ALL_SECTIONS {
        if !seen.contains(&sec) {
            return Err(shape(
                "row_shape",
                format!("missing table section `{}`", sec.name()),
            ));
        }
    }
    Ok(())
}
