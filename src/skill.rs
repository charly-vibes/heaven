//! Embedded markdown skill format (skill-format v1): model and parser.
//!
//! A skill is one markdown file — YAML frontmatter, prose with stable ID
//! anchors, and a fixed table set (Requirements, Places, Transitions, Ports,
//! Scenarios, Resources) that fully embeds the net. The parser here is
//! markdown-native (pulldown-cmark block events, not regex): it extracts the
//! frontmatter, the six tables, the anchor inventory, and the fenced
//! code-block inventory. Lint rules project onto this structure; the kernel
//! never sees a document this layer rejected.
//!
//! Error discipline (D12): unparseable *input* (broken table row, malformed
//! frontmatter YAML) is `SkillError::Usage` — exit 2, no rule runs on
//! unparseable structure. A well-formed file that violates the format's
//! shape (missing frontmatter field, non-EARS statement, unknown column,
//! unparseable cell) is `SkillError::Shape` carrying the lint rule name it
//! projects to — exit 4. Unknown table *sections* are ignored entirely
//! (forward compatibility); unknown *columns* in known tables are errors.

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};
use serde::Deserialize;
use std::collections::BTreeMap;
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

fn usage(line: usize, message: impl fmt::Display) -> SkillError {
    SkillError::Usage(format!("line {line}: {message}"))
}

fn shape(rule: &'static str, message: impl fmt::Display) -> SkillError {
    SkillError::Shape {
        rule,
        message: message.to_string(),
    }
}

/// YAML frontmatter. `kind` is always `skill`; `statement` matches exactly
/// one of the five EARS patterns (D10).
#[derive(Debug, Clone, PartialEq)]
pub struct Frontmatter {
    pub id: String,
    pub kind: String,
    pub version: String,
    pub statement: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReqRow {
    pub id: String,
    pub requirement: String,
    pub kind: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    Yes,
    No,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaceRow {
    pub id: String,
    /// Authoring documentation at v1: never compiled, never linted.
    pub token_type: String,
    pub initial: u64,
    pub evidence: Evidence,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransitionRow {
    pub id: String,
    /// Raw kind text; closed-set membership is a lint (`vocab`) concern.
    pub kind: String,
    /// Places consumed (comma-separated In cell).
    pub input: Vec<String>,
    /// Places produced (comma-separated Out cell).
    pub output: Vec<String>,
    pub expect_exit: Option<i64>,
    pub p: Option<f64>,
    pub judges: Vec<String>,
    /// Raw Guard cell: prose or `[[REQ-id]]` citations.
    pub guard: Option<String>,
    /// Raw Step cell: `[[STEP-id]]` citing a prose anchor.
    pub step: Option<String>,
    /// Requirement IDs the transition enforces.
    pub implements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PortRow {
    /// Names its place: equals a declared Places row ID by design (D3).
    pub id: String,
    /// Raw role text; closed set is a lint concern.
    pub role: String,
    pub capacity: Option<u64>,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScenarioRow {
    pub id: String,
    pub given: String,
    pub when: String,
    pub then: String,
    pub but: Option<String>,
    /// Requirement IDs this scenario's Then asserts.
    pub verifies: Vec<String>,
}

/// A Resources row's Reference cell: `#anchor`, a path, or null (`—`).
#[derive(Debug, Clone, PartialEq)]
pub enum ResourceRef {
    None,
    Path(String),
    Anchor(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResourceRow {
    pub id: String,
    /// Raw role text; closed set is a lint concern.
    pub role: String,
    pub reference: ResourceRef,
    pub description: String,
}

/// How an anchor was written in the prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorKind {
    /// `### [STEP-002] Run preflight` — id inside heading text.
    Heading,
    /// `**[REQ-001]**` — id filling a bold span.
    Bold,
    /// `<a id="report-template"></a>`.
    Html,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Anchor {
    pub id: String,
    pub kind: AnchorKind,
}

/// A fenced code block with the `[[...]]` references cited in its body.
/// A block citing a declared Resources row is inventoried; one citing none
/// is anonymous (a `resource_roles` finding at lint time).
#[derive(Debug, Clone, PartialEq)]
pub struct CodeBlock {
    pub info: String,
    pub body: String,
    pub refs: Vec<String>,
}

/// Parsed skill document: frontmatter, the six v1 tables, the anchor
/// inventory, and the fenced code-block inventory.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillDoc {
    pub frontmatter: Frontmatter,
    pub requirements: Vec<ReqRow>,
    pub places: Vec<PlaceRow>,
    pub transitions: Vec<TransitionRow>,
    pub ports: Vec<PortRow>,
    pub scenarios: Vec<ScenarioRow>,
    pub resources: Vec<ResourceRow>,
    pub anchors: Vec<Anchor>,
    pub code_blocks: Vec<CodeBlock>,
}

/// The fixed v1 table names, in canonical order.
pub const TABLE_NAMES: [&str; 6] = [
    "Requirements",
    "Places",
    "Transitions",
    "Ports",
    "Scenarios",
    "Resources",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Section {
    Requirements,
    Places,
    Transitions,
    Ports,
    Scenarios,
    Resources,
    /// Heading outside the fixed set — the whole section is ignored.
    Unknown,
}

impl Section {
    fn of(name: &str) -> Section {
        match name {
            "Requirements" => Section::Requirements,
            "Places" => Section::Places,
            "Transitions" => Section::Transitions,
            "Ports" => Section::Ports,
            "Scenarios" => Section::Scenarios,
            "Resources" => Section::Resources,
            _ => Section::Unknown,
        }
    }

    fn name(self) -> &'static str {
        TABLE_NAMES[match self {
            Section::Requirements => 0,
            Section::Places => 1,
            Section::Transitions => 2,
            Section::Ports => 3,
            Section::Scenarios => 4,
            Section::Resources => 5,
            Section::Unknown => 0,
        }]
    }

    /// Column schema. Column *order* is not normative — membership is.
    fn schema(self) -> &'static [&'static str] {
        match self {
            Section::Requirements => &["ID", "Requirement", "Kind"],
            Section::Places => &["ID", "Token type", "Initial", "Evidence", "Description"],
            Section::Transitions => &[
                "ID",
                "Kind",
                "In",
                "Out",
                "Expect exit",
                "p",
                "Judges",
                "Guard",
                "Step",
                "Implements",
            ],
            Section::Ports => &["ID", "Role", "Capacity", "Description"],
            Section::Scenarios => &["ID", "Given", "When", "Then", "But", "Verifies"],
            Section::Resources => &["ID", "Role", "Reference", "Description"],
            Section::Unknown => &[],
        }
    }
}

/// The five EARS patterns (specodelic Revision 23), shape-only: keyword
/// sequence and non-empty slots; word choice inside slots is never judged.
///
/// Ubiquitous `THE <s> SHALL <r>`; Event-Driven `WHEN <t> THE <s> SHALL <r>`;
/// State-Driven `WHILE <st> THE <s> SHALL <r>`; Unwanted-Behavior
/// `IF <c> THEN THE <s> SHALL <r>` (also `WHEN <t> THEN <s> SHALL <r>`);
/// Optional-Feature `WHERE <f> IS INCLUDED THE <s> SHALL <r>`.
pub fn ears_matches(statement: &str) -> bool {
    let s = statement.trim();
    if !s.contains(" SHALL ") {
        return false;
    }
    /// Each keyword occurs, at a word boundary, after the previous one.
    /// Keywords may abut (`…IS INCLUDED THE…`), so matching is
    /// boundary-based rather than space-padded.
    fn ordered(s: &str, kws: &[&str]) -> bool {
        let mut pos = 0;
        for kw in kws {
            let kw = kw.trim();
            let rest = &s[pos..];
            let mut found = None;
            let mut from = 0;
            while let Some(i) = rest[from..].find(kw) {
                let abs = from + i;
                let before_ok = abs == 0 || rest[..abs].ends_with(char::is_whitespace);
                let after = abs + kw.len();
                let after_ok =
                    after == rest.len() || rest[after..].starts_with(char::is_whitespace);
                if before_ok && after_ok {
                    found = Some(after);
                    break;
                }
                from = after;
            }
            match found {
                Some(next) => pos += next,
                None => return false,
            }
        }
        true
    }
    if let Some(rest) = s.strip_prefix("WHERE ") {
        return ordered(rest, &[" IS INCLUDED ", " THE ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("WHEN ") {
        // Event-Driven (WHEN … THE … SHALL) or the Unwanted-Behavior alias
        // (WHEN … THEN … SHALL).
        return ordered(rest, &[" THE ", " SHALL "]) || ordered(rest, &[" THEN ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("WHILE ") {
        return ordered(rest, &[" THE ", " SHALL "]);
    }
    if let Some(rest) = s.strip_prefix("IF ") {
        return ordered(rest, &[" THEN ", " SHALL "]);
    }
    s.starts_with("THE ")
}

const EARS_SHAPES: &str = "accepted shapes: `THE <system> SHALL <response>`; \
`WHEN <trigger> THE <system> SHALL <response>`; \
`WHILE <state> THE <system> SHALL <response>`; \
`IF <condition> THEN THE <system> SHALL <response>` \
(or `WHEN <trigger> THEN <system> SHALL <response>`); \
`WHERE <feature> IS INCLUDED THE <system> SHALL <response>`";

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
fn split_frontmatter(text: &str) -> Result<(&str, usize), SkillError> {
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

fn parse_frontmatter(yaml: &str) -> Result<Frontmatter, SkillError> {
    let raw: RawFrontmatter = serde_yaml::from_str(yaml).map_err(|e| {
        let line = e.location().map_or(1, |l| l.line() + 1);
        SkillError::Usage(format!("invalid frontmatter YAML at line {line}: {e}"))
    })?;
    let missing = |field: &str| {
        shape(
            "frontmatter_valid",
            format!("missing frontmatter field `{field}`"),
        )
    };
    let id = raw.id.ok_or_else(|| missing("id"))?;
    let kind = raw.kind.ok_or_else(|| missing("kind"))?;
    let version = raw.version.ok_or_else(|| missing("version"))?;
    let statement = raw.statement.ok_or_else(|| missing("statement"))?;
    if kind != "skill" {
        return Err(shape(
            "frontmatter_valid",
            format!("frontmatter `kind` must be `skill`, got `{kind}`"),
        ));
    }
    if !ears_matches(&statement) {
        return Err(shape(
            "frontmatter_valid",
            format!(
                "frontmatter `statement` matches none of the five EARS patterns; {EARS_SHAPES}"
            ),
        ));
    }
    Ok(Frontmatter {
        id,
        kind,
        version,
        statement,
    })
}

/// `—` (em-dash) is the null marker in every optional cell; an empty cell is
/// treated the same.
fn is_null(cell: &str) -> bool {
    cell.is_empty() || cell == "—"
}

/// Split on commas into non-empty trimmed entries; an empty entry means the
/// cell cannot be parsed (pipe-escaping hazard — fail loud, D12).
fn comma_list(
    table: Section,
    row: &str,
    column: &str,
    cell: &str,
) -> Result<Vec<String>, SkillError> {
    if is_null(cell) {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for part in cell.split(',') {
        let entry = part.trim();
        if entry.is_empty() {
            return Err(shape(
                "row_shape",
                format!(
                    "table `{}`, row `{row}`: unparseable cell in column `{column}` (empty entry)",
                    table.name()
                ),
            ));
        }
        out.push(entry.to_string());
    }
    Ok(out)
}

/// Parse a `[[ID]]` reference set (`Implements`, `Verifies`). Every chunk of
/// the cell must be a well-formed reference or a separator.
fn ref_list(
    table: Section,
    row: &str,
    column: &str,
    cell: &str,
) -> Result<Vec<String>, SkillError> {
    if is_null(cell) {
        return Ok(Vec::new());
    }
    let unparseable = || {
        shape(
            "row_shape",
            format!(
                "table `{}`, row `{row}`: unparseable cell in column `{column}`: expected `[[ID]]` references",
                table.name()
            ),
        )
    };
    let mut out = Vec::new();
    let mut rest = cell;
    while !rest.is_empty() {
        let Some(i) = rest.find("[[") else {
            if !rest.trim().is_empty() {
                return Err(unparseable());
            }
            break;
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
        out.push(id.to_string());
        rest = &after[j + 2..];
    }
    Ok(out)
}

fn parse_uint(
    table: Section,
    row: &str,
    column: &str,
    cell: &str,
) -> Result<Option<u64>, SkillError> {
    if is_null(cell) {
        return Ok(None);
    }
    cell.parse::<u64>().map(Some).map_err(|_| {
        shape(
            "row_shape",
            format!(
                "table `{}`, row `{row}`: column `{column}` must be a non-negative integer, got `{cell}`",
                table.name()
            ),
        )
    })
}

fn parse_int(
    table: Section,
    row: &str,
    column: &str,
    cell: &str,
) -> Result<Option<i64>, SkillError> {
    if is_null(cell) {
        return Ok(None);
    }
    cell.parse::<i64>().map(Some).map_err(|_| {
        shape(
            "row_shape",
            format!(
                "table `{}`, row `{row}`: column `{column}` must be an integer, got `{cell}`",
                table.name()
            ),
        )
    })
}

fn parse_float(
    table: Section,
    row: &str,
    column: &str,
    cell: &str,
) -> Result<Option<f64>, SkillError> {
    if is_null(cell) {
        return Ok(None);
    }
    cell.parse::<f64>().map(Some).map_err(|_| {
        shape(
            "row_shape",
            format!(
                "table `{}`, row `{row}`: column `{column}` must be a decimal, got `{cell}`",
                table.name()
            ),
        )
    })
}

fn parse_evidence(table: Section, row: &str, cell: &str) -> Result<Evidence, SkillError> {
    match cell {
        "yes" => Ok(Evidence::Yes),
        "no" => Ok(Evidence::No),
        _ => Err(shape(
            "row_shape",
            format!(
                "table `{}`, row `{row}`: column `Evidence` must be `yes` or `no`, got `{cell}`",
                table.name()
            ),
        )),
    }
}

fn parse_resource_ref(cell: &str) -> ResourceRef {
    if is_null(cell) {
        ResourceRef::None
    } else if let Some(anchor) = cell.strip_prefix('#') {
        ResourceRef::Anchor(anchor.to_string())
    } else {
        ResourceRef::Path(cell.to_string())
    }
}

/// Extract a `[ID]` prefix from heading text: `### [STEP-002] Run preflight`.
fn bracket_id(text: &str) -> Option<&str> {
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
fn raw_cell_count(line: &str) -> usize {
    let trimmed = line.trim();
    let mut pipes = 0usize;
    let mut chars = trimmed.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '|' => pipes += 1,
            _ => {}
        }
    }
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
fn html_anchor(html: &str) -> Option<&str> {
    let start = html.find("<a id=\"")? + "<a id=\"".len();
    let rest = &html[start..];
    let end = rest.find('"')?;
    (!rest[..end].is_empty()).then_some(&rest[..end])
}

/// Collect the `[[ID]]` references cited anywhere in a fenced block body.
fn cited_refs(body: &str) -> Vec<String> {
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

struct TableState {
    section: Section,
    in_head: bool,
    header: Vec<String>,
    col: BTreeMap<String, usize>,
    cells: Vec<String>,
    cell: String,
}

impl TableState {
    fn new(section: Section) -> Self {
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

impl SkillDoc {
    /// Parse a SKILL.md: frontmatter, six tables, anchors, fenced blocks.
    pub fn parse(text: &str) -> Result<SkillDoc, SkillError> {
        let (yaml, body_start) = split_frontmatter(text)?;
        let frontmatter = parse_frontmatter(yaml)?;
        let body = &text[body_start..];
        let line_of = |offset: usize| 1 + text[..body_start + offset].matches('\n').count();

        let mut doc = SkillDoc {
            frontmatter,
            requirements: Vec::new(),
            places: Vec::new(),
            transitions: Vec::new(),
            ports: Vec::new(),
            scenarios: Vec::new(),
            resources: Vec::new(),
            anchors: Vec::new(),
            code_blocks: Vec::new(),
        };
        let mut section: Option<Section> = None;
        let mut seen_sections: Vec<Section> = Vec::new();
        let mut table: Option<TableState> = None;
        let mut heading_text = String::new();
        let mut heading_level = 0u32;
        let mut strong_text = String::new();
        let mut strong_depth = 0usize;
        let mut code: Option<(String, String)> = None;

        for (ev, range) in Parser::new_ext(body, Options::ENABLE_TABLES).into_offset_iter() {
            match ev {
                Event::Start(tag) => match tag {
                    Tag::Heading { level, .. } => {
                        heading_level = level as u32;
                        heading_text.clear();
                    }
                    Tag::Table(_) => {
                        let sec = section.unwrap_or(Section::Unknown);
                        if sec != Section::Unknown && !seen_sections.contains(&sec) {
                            seen_sections.push(sec);
                        }
                        table = Some(TableState::new(sec));
                    }
                    Tag::TableHead => {
                        if let Some(t) = table.as_mut() {
                            t.in_head = true;
                            t.cells.clear();
                        }
                    }
                    Tag::TableRow => {
                        if let Some(t) = table.as_mut() {
                            t.cells.clear();
                        }
                    }
                    Tag::TableCell => {
                        if let Some(t) = table.as_mut() {
                            t.cell.clear();
                        }
                    }
                    Tag::Strong => {
                        strong_depth += 1;
                        if strong_depth == 1 {
                            strong_text.clear();
                        }
                    }
                    Tag::CodeBlock(kind) => {
                        let info = match kind {
                            CodeBlockKind::Fenced(info) => info.to_string(),
                            CodeBlockKind::Indented => String::new(),
                        };
                        code = Some((info, String::new()));
                    }
                    _ => {}
                },
                Event::Text(t) | Event::Code(t) => {
                    // A text run belongs to exactly one innermost context;
                    // cells never overlap headings, but bold may sit inside
                    // a heading, so heading and strong accumulate together.
                    if let Some(state) = table.as_mut() {
                        state.cell.push_str(&t);
                    } else {
                        if heading_level > 0 {
                            heading_text.push_str(&t);
                        }
                        if strong_depth > 0 {
                            strong_text.push_str(&t);
                        }
                        if let Some((_, body_buf)) = code.as_mut() {
                            body_buf.push_str(&t);
                        }
                    }
                }
                Event::SoftBreak | Event::HardBreak => {
                    if let Some(state) = table.as_mut() {
                        state.cell.push(' ');
                    } else {
                        if heading_level > 0 {
                            heading_text.push(' ');
                        }
                        if strong_depth > 0 {
                            strong_text.push(' ');
                        }
                        if let Some((_, body_buf)) = code.as_mut() {
                            body_buf.push('\n');
                        }
                    }
                }
                Event::Html(html) | Event::InlineHtml(html) => {
                    if let Some(id) = html_anchor(&html) {
                        doc.anchors.push(Anchor {
                            id: id.to_string(),
                            kind: AnchorKind::Html,
                        });
                    }
                }
                Event::End(tag) => match tag {
                    TagEnd::Heading(_) => {
                        let txt = heading_text.trim();
                        if heading_level == 2 {
                            section = Some(Section::of(txt));
                        }
                        if let Some(id) = bracket_id(txt) {
                            doc.anchors.push(Anchor {
                                id: id.to_string(),
                                kind: AnchorKind::Heading,
                            });
                        }
                        heading_level = 0;
                    }
                    TagEnd::TableCell => {
                        if let Some(t) = table.as_mut() {
                            t.cells.push(std::mem::take(&mut t.cell));
                        }
                    }
                    TagEnd::TableHead => {
                        // pulldown 0.13 wraps the head row in TableHead (no
                        // nested TableRow): the header is final here.
                        if let Some(t) = table.as_mut() {
                            t.in_head = false;
                            t.header = std::mem::take(&mut t.cells);
                            let schema = t.section.schema();
                            if t.section != Section::Unknown {
                                for name in &t.header {
                                    if !schema.contains(&name.as_str()) {
                                        return Err(shape(
                                            "row_shape",
                                            format!(
                                                "table `{}`: unknown column `{name}`; expected one of {}",
                                                t.section.name(),
                                                schema.join(", ")
                                            ),
                                        ));
                                    }
                                }
                            }
                            t.col = t
                                .header
                                .iter()
                                .enumerate()
                                .map(|(i, n)| (n.clone(), i))
                                .collect();
                        }
                    }
                    TagEnd::TableRow => {
                        if let Some(t) = table.as_mut() {
                            if t.in_head {
                                // Head rows never reach here under 0.13; a
                                // stray row inside an unterminated head is
                                // dropped.
                                t.cells.clear();
                            } else if t.section == Section::Unknown {
                                // Ignored entirely — never validated, never built.
                            } else {
                                let line = line_of(range.start);
                                // GFM normalization would silently pad or
                                // drop cells; the raw line is authoritative
                                // for arity (exit 2 — unparseable row).
                                let abs = body_start + range.start;
                                let line_start = text[..abs].rfind('\n').map_or(0, |i| i + 1);
                                let line_end =
                                    text[abs..].find('\n').map_or(text.len(), |i| abs + i);
                                let raw = raw_cell_count(&text[line_start..line_end]);
                                if raw != t.header.len() {
                                    return Err(usage(
                                        line,
                                        format!(
                                            "table `{}`: broken row — {} cells, expected {}",
                                            t.section.name(),
                                            raw,
                                            t.header.len()
                                        ),
                                    ));
                                }
                                if t.cells.len() != t.header.len() {
                                    return Err(usage(
                                        line,
                                        format!(
                                            "table `{}`: row has {} cells, expected {}",
                                            t.section.name(),
                                            t.cells.len(),
                                            t.header.len()
                                        ),
                                    ));
                                }
                                build_row(&mut doc, t.section, &t.col, &t.cells)?;
                            }
                        }
                    }
                    TagEnd::Table => table = None,
                    TagEnd::Strong => {
                        strong_depth -= 1;
                        if strong_depth == 0 {
                            let txt = strong_text.trim();
                            // The bold span must be exactly the anchor.
                            if let Some(id) = bracket_id(txt)
                                && format!("[{id}]") == txt
                            {
                                doc.anchors.push(Anchor {
                                    id: id.to_string(),
                                    kind: AnchorKind::Bold,
                                });
                            }
                        }
                    }
                    TagEnd::CodeBlock => {
                        if let Some((info, body)) = code.take() {
                            doc.code_blocks.push(CodeBlock {
                                refs: cited_refs(&body),
                                info,
                                body,
                            });
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        for sec in [
            Section::Requirements,
            Section::Places,
            Section::Transitions,
            Section::Ports,
            Section::Scenarios,
            Section::Resources,
        ] {
            if !seen_sections.contains(&sec) {
                return Err(shape(
                    "row_shape",
                    format!("missing table section `{}`", sec.name()),
                ));
            }
        }
        Ok(doc)
    }

    /// Whether a declared anchor (heading, bold, or html) carries this id.
    pub fn anchor_exists(&self, id: &str) -> bool {
        self.anchors.iter().any(|a| a.id == id)
    }

    /// Resolve a Resources row's Reference: `#anchor` against the anchor
    /// inventory; a path or null resolves by declaration alone (external
    /// files and anchors are inventoried by their Reference alone).
    pub fn resolves_reference(&self, r: &ResourceRef) -> bool {
        match r {
            ResourceRef::Anchor(name) => self.anchor_exists(name),
            ResourceRef::None | ResourceRef::Path(_) => true,
        }
    }
}

/// Build one typed row from header-aligned cells. Invariant-bearing columns
/// (In/Out, Judges, Implements/Verifies) are class-4 findings when
/// unparseable — the row-shape invariant cannot be proven (D12); typed
/// non-invariant cells report under `row_shape` as well.
fn build_row(
    doc: &mut SkillDoc,
    section: Section,
    col: &BTreeMap<String, usize>,
    cells: &[String],
) -> Result<(), SkillError> {
    let at = |name: &str| cells[col[name]].trim();
    let id = at("ID").to_string();
    match section {
        Section::Requirements => doc.requirements.push(ReqRow {
            id,
            requirement: at("Requirement").to_string(),
            kind: at("Kind").to_string(),
        }),
        Section::Places => {
            let initial = parse_uint(section, &id, "Initial", at("Initial"))?.unwrap_or(0);
            let evidence = parse_evidence(section, &id, at("Evidence"))?;
            doc.places.push(PlaceRow {
                id,
                token_type: at("Token type").to_string(),
                initial,
                evidence,
                description: at("Description").to_string(),
            });
        }
        Section::Transitions => {
            let input = comma_list(section, &id, "In", at("In"))?;
            let output = comma_list(section, &id, "Out", at("Out"))?;
            let expect_exit = parse_int(section, &id, "Expect exit", at("Expect exit"))?;
            let p = parse_float(section, &id, "p", at("p"))?;
            let judges = comma_list(section, &id, "Judges", at("Judges"))?;
            let guard = (!is_null(at("Guard"))).then(|| at("Guard").to_string());
            let step = (!is_null(at("Step"))).then(|| at("Step").to_string());
            let implements = ref_list(section, &id, "Implements", at("Implements"))?;
            doc.transitions.push(TransitionRow {
                id,
                kind: at("Kind").to_string(),
                input,
                output,
                expect_exit,
                p,
                judges,
                guard,
                step,
                implements,
            });
        }
        Section::Ports => {
            let capacity = parse_uint(section, &id, "Capacity", at("Capacity"))?;
            doc.ports.push(PortRow {
                id,
                role: at("Role").to_string(),
                capacity,
                description: at("Description").to_string(),
            });
        }
        Section::Scenarios => {
            let verifies = ref_list(section, &id, "Verifies", at("Verifies"))?;
            let but = (!is_null(at("But"))).then(|| at("But").to_string());
            doc.scenarios.push(ScenarioRow {
                id,
                given: at("Given").to_string(),
                when: at("When").to_string(),
                then: at("Then").to_string(),
                but,
                verifies,
            });
        }
        Section::Resources => doc.resources.push(ResourceRow {
            id,
            role: at("Role").to_string(),
            reference: parse_resource_ref(at("Reference")),
            description: at("Description").to_string(),
        }),
        Section::Unknown => {}
    }
    Ok(())
}
