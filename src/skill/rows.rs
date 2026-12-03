//! Row assembly: header-aligned cells → one typed row per table section.
//! Invariant-bearing columns (In/Out, Judges, Implements/Verifies) are
//! class-4 findings when unparseable — the row-shape invariant cannot be
//! proven (D12); typed non-invariant cells report under `row_shape` as well.

use std::collections::BTreeMap;

use super::cells::{
    Cell, comma_list, is_null, parse_evidence, parse_num, parse_resource_ref, ref_list,
};
use super::error::SkillError;
use super::{
    PlaceRow, PortRow, ReqRow, ResourceRow, ScenarioRow, Section, SkillDoc, TransitionRow,
};

/// A borrowed view of one raw table row: its section, header column map,
/// and normalized cells. Built by the scanner, consumed by [`build_row`].
pub(crate) struct Row<'a> {
    pub(crate) table: Section,
    pub(crate) col: &'a BTreeMap<String, usize>,
    pub(crate) cells: &'a [String],
}

impl<'a> Row<'a> {
    pub(crate) fn new(
        table: Section,
        col: &'a BTreeMap<String, usize>,
        cells: &'a [String],
    ) -> Self {
        Row { table, col, cells }
    }

    /// The trimmed cell under a column of the row's own header.
    fn at(&self, name: &str) -> &str {
        self.cells[self.col[name]].trim()
    }

    /// A cell context for error reporting against row `id`.
    fn ctx<'b>(&'b self, id: &'b str, column: &'static str) -> Cell<'b> {
        Cell {
            table: self.table,
            row: id,
            column,
        }
    }
}

pub(crate) fn build_row(doc: &mut SkillDoc, row: &Row<'_>) -> Result<(), SkillError> {
    let id = row.at("ID").to_string();
    match row.table {
        Section::Requirements => doc.requirements.push(requirement_row(row)),
        Section::Places => doc.places.push(place_row(row, &id)?),
        Section::Transitions => doc.transitions.push(transition_row(row, &id)?),
        Section::Ports => doc.ports.push(port_row(row, &id)?),
        Section::Scenarios => doc.scenarios.push(scenario_row(row, &id)?),
        Section::Resources => doc.resources.push(resource_row(row)),
        Section::Unknown => {}
    }
    Ok(())
}

fn requirement_row(row: &Row<'_>) -> ReqRow {
    ReqRow {
        id: row.at("ID").to_string(),
        requirement: row.at("Requirement").to_string(),
        kind: row.at("Kind").to_string(),
    }
}

fn place_row(row: &Row<'_>, id: &str) -> Result<PlaceRow, SkillError> {
    let initial = parse_num(
        &row.ctx(id, "Initial"),
        row.at("Initial"),
        "a non-negative integer",
    )?
    .unwrap_or(0);
    let evidence = parse_evidence(&row.ctx(id, "Evidence"), row.at("Evidence"))?;
    Ok(PlaceRow {
        id: id.to_string(),
        token_type: row.at("Token type").to_string(),
        initial,
        evidence,
        description: row.at("Description").to_string(),
    })
}

fn port_row(row: &Row<'_>, id: &str) -> Result<PortRow, SkillError> {
    let capacity = parse_num(
        &row.ctx(id, "Capacity"),
        row.at("Capacity"),
        "a non-negative integer",
    )?;
    Ok(PortRow {
        id: id.to_string(),
        role: row.at("Role").to_string(),
        capacity,
        description: row.at("Description").to_string(),
    })
}

fn scenario_row(row: &Row<'_>, id: &str) -> Result<ScenarioRow, SkillError> {
    let verifies = ref_list(&row.ctx(id, "Verifies"), row.at("Verifies"))?;
    Ok(ScenarioRow {
        id: id.to_string(),
        given: row.at("Given").to_string(),
        when: row.at("When").to_string(),
        then: row.at("Then").to_string(),
        but: raw_opt(row, "But"),
        verifies,
    })
}

fn resource_row(row: &Row<'_>) -> ResourceRow {
    ResourceRow {
        id: row.at("ID").to_string(),
        role: row.at("Role").to_string(),
        reference: parse_resource_ref(row.at("Reference")),
        description: row.at("Description").to_string(),
    }
}

fn transition_row(row: &Row<'_>, id: &str) -> Result<TransitionRow, SkillError> {
    let input = comma_list(&row.ctx(id, "In"), row.at("In"))?;
    let output = comma_list(&row.ctx(id, "Out"), row.at("Out"))?;
    let (expect_exit, p) = transition_nums(row, id)?;
    let judges = comma_list(&row.ctx(id, "Judges"), row.at("Judges"))?;
    let implements = ref_list(&row.ctx(id, "Implements"), row.at("Implements"))?;
    Ok(TransitionRow {
        id: id.to_string(),
        kind: row.at("Kind").to_string(),
        input,
        output,
        expect_exit,
        p,
        judges,
        prose: super::RowProse {
            guard: raw_opt(row, "Guard"),
            step: raw_opt(row, "Step"),
        },
        implements,
    })
}

/// The `Expect exit` (i64) and `p` (f64) numeric cells.
fn transition_nums(row: &Row<'_>, id: &str) -> Result<(Option<i64>, Option<f64>), SkillError> {
    let expect_exit = parse_num(
        &row.ctx(id, "Expect exit"),
        row.at("Expect exit"),
        "an integer",
    )?;
    let p = parse_num(&row.ctx(id, "p"), row.at("p"), "a decimal")?;
    Ok((expect_exit, p))
}

/// An optional raw cell: `—` or empty means absent.
fn raw_opt(row: &Row<'_>, column: &'static str) -> Option<String> {
    let raw = row.at(column);
    (!is_null(raw)).then(|| raw.to_string())
}
