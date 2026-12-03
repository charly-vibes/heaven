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
//! frontmatter YAML) is [`SkillError::Usage`] — exit 2, no rule runs on
//! unparseable structure. A well-formed file that violates the format's
//! shape (missing frontmatter field, non-EARS statement, unknown column,
//! unparseable cell) is [`SkillError::Shape`] carrying the lint rule name it
//! projects to — exit 4. Unknown table *sections* are ignored entirely
//! (forward compatibility); unknown *columns* in known tables are errors.

mod cells;
mod ears;
mod error;
mod front;
mod parse;
mod rows;
mod table;

pub use ears::ears_matches;
pub use error::SkillError;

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

/// The two free-prose citation cells of a transition row: a Guard condition
/// and a Step pointer, each `—`/empty or raw prose with `[[...]]` citations.
#[derive(Debug, Clone, PartialEq)]
pub struct RowProse {
    /// Raw Guard cell: prose or `[[REQ-id]]` citations.
    pub guard: Option<String>,
    /// Raw Step cell: `[[STEP-id]]` citing a prose anchor.
    pub step: Option<String>,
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
    /// Free-prose citation cells (Guard, Step).
    pub prose: RowProse,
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
pub(crate) enum Section {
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

impl SkillDoc {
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
