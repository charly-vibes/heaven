//! The markdown-native parser: pulldown-cmark block events → [`SkillDoc`].
//! A [`ScanState`] state machine accumulates prose and table cells; row
//! arity is checked against the RAW physical line (GFM normalization would
//! silently pad or drop cells — exit 2, never silently accepted).

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use super::cells::{bracket_id, cited_refs, html_anchor, raw_cell_count};
use super::error::SkillError;
use super::front::{parse_frontmatter, split_frontmatter};
use super::rows::Row;
use super::rows::build_row;
use super::table::{TableState, finish_head, is_table_end};
use super::table::{require_sections, row_arity_error};
use super::{Anchor, AnchorKind, CodeBlock, Section, SkillDoc};

/// Heading/bold/code-block prose state, kept out of the scanner proper so
/// no struct carries more than the field budget.
struct ProseScan {
    heading_level: u32,
    heading_text: String,
    strong_depth: usize,
    strong_text: String,
    code: Option<(String, String)>,
}

/// The whole parse: accumulated document plus scan positions.
struct ScanState<'a> {
    doc: SkillDoc,
    text: &'a str,
    body_start: usize,
    section: Option<Section>,
    seen: Vec<Section>,
    table: Option<TableState>,
    prose: ProseScan,
}

impl<'a> ScanState<'a> {
    fn new(doc: SkillDoc, text: &'a str, body_start: usize) -> Self {
        ScanState {
            doc,
            text,
            body_start,
            section: None,
            seen: Vec::new(),
            table: None,
            prose: ProseScan {
                heading_level: 0,
                heading_text: String::new(),
                strong_depth: 0,
                strong_text: String::new(),
                code: None,
            },
        }
    }

    fn on_start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.prose.heading_level = level as u32;
                self.prose.heading_text.clear();
            }
            Tag::Table(_) => {
                let sec = self.section.unwrap_or(Section::Unknown);
                if sec != Section::Unknown && !self.seen.contains(&sec) {
                    self.seen.push(sec);
                }
                self.table = Some(TableState::new(sec));
            }
            Tag::TableHead | Tag::TableRow | Tag::TableCell => {
                if let Some(t) = self.table.as_mut() {
                    begin_cell_scope(t, tag);
                }
            }
            Tag::Strong => self.prose.strong_depth += 1,
            Tag::CodeBlock(kind) => self.prose.code = Some(self.code_buf(kind)),
            _ => {}
        }
    }

    /// The (info, body) buffer a fenced code block starts with.
    fn code_buf(&self, kind: CodeBlockKind<'_>) -> (String, String) {
        match kind {
            CodeBlockKind::Fenced(info) => (info.to_string(), String::new()),
            CodeBlockKind::Indented => (String::new(), String::new()),
        }
    }

    /// A text run belongs to exactly one innermost context; cells never
    /// overlap headings, but bold may sit inside a heading, so heading and
    /// strong accumulate together.
    fn on_text(&mut self, t: &str) {
        if let Some(state) = self.table.as_mut() {
            state.cell.push_str(t);
            return;
        }
        if self.prose.heading_level > 0 {
            self.prose.heading_text.push_str(t);
        }
        if self.prose.strong_depth > 0 {
            self.prose.strong_text.push_str(t);
        }
        if let Some((_, body_buf)) = self.prose.code.as_mut() {
            body_buf.push_str(t);
        }
    }

    /// Breaks separate inline runs: cells and prose slots join with a
    /// space; fenced code bodies keep their newlines.
    fn on_break(&mut self) {
        if let Some(state) = self.table.as_mut() {
            state.cell.push(' ');
            return;
        }
        if self.prose.heading_level > 0 {
            self.prose.heading_text.push(' ');
        }
        if self.prose.strong_depth > 0 {
            self.prose.strong_text.push(' ');
        }
        if let Some((_, body_buf)) = self.prose.code.as_mut() {
            body_buf.push('\n');
        }
    }

    /// The html anchor a `<a id="...">` run declares.
    fn html_anchor_of(&self, html: &str) -> Option<Anchor> {
        html_anchor(html).map(|id| Anchor {
            id: id.to_string(),
            kind: AnchorKind::Html,
        })
    }

    fn on_end(&mut self, tag: TagEnd, offset: usize) -> Result<(), SkillError> {
        match tag {
            t if is_table_end(t) => self.on_table_end(t, offset)?,
            TagEnd::Heading(_) => {
                let (sec, anchor) = self.take_heading();
                self.section = sec;
                self.doc.anchors.extend(anchor);
            }
            TagEnd::Strong => {
                if let Some(a) = self.bold_anchor() {
                    self.doc.anchors.push(a);
                }
            }
            TagEnd::CodeBlock => {
                if let Some(b) = self.take_code() {
                    self.doc.code_blocks.push(b);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn on_table_end(&mut self, tag: TagEnd, offset: usize) -> Result<(), SkillError> {
        match tag {
            TagEnd::TableHead => {
                if let Some(t) = self.table.as_mut() {
                    finish_head(t)?;
                }
            }
            TagEnd::TableRow => self.finish_row(offset)?,
            TagEnd::TableCell => {
                if let Some(t) = self.table.as_mut() {
                    t.cells.push(std::mem::take(&mut t.cell));
                }
            }
            _ => self.table = None,
        }
        Ok(())
    }

    /// Close a heading: its section (H2 only) and its bracket anchor.
    fn take_heading(&mut self) -> (Option<Section>, Option<Anchor>) {
        let txt = self.prose.heading_text.trim().to_string();
        let sec = (self.prose.heading_level == 2).then(|| Section::of(&txt));
        self.prose.heading_level = 0;
        let anchor = bracket_id(&txt).map(|id| Anchor {
            id: id.to_string(),
            kind: AnchorKind::Heading,
        });
        (sec, anchor)
    }

    /// Close a bold span: an anchor only when the span is exactly `[ID]`.
    fn bold_anchor(&mut self) -> Option<Anchor> {
        if self.prose.strong_depth > 0 {
            self.prose.strong_depth -= 1;
        }
        if self.prose.strong_depth != 0 {
            return None;
        }
        let txt = self.prose.strong_text.trim().to_string();
        // The bold span must be exactly the anchor.
        bracket_id(&txt)
            .filter(|id| format!("[{id}]") == txt)
            .map(|id| Anchor {
                id: id.to_string(),
                kind: AnchorKind::Bold,
            })
    }

    /// Close a fenced block, collecting its `[[ID]]` citations.
    fn take_code(&mut self) -> Option<CodeBlock> {
        self.prose.code.take().map(|(info, body)| CodeBlock {
            refs: cited_refs(&body),
            info,
            body,
        })
    }

    /// The 1-based line number and raw GFM cell count of the physical row
    /// line at byte `offset` (relative to the document body).
    fn raw_row_line(&self, offset: usize) -> (usize, usize) {
        let abs = self.body_start + offset;
        let line = 1 + self.text[..abs].matches('\n').count();
        let line_start = self.text[..abs].rfind('\n').map_or(0, |i| i + 1);
        let line_end = self.text[abs..]
            .find('\n')
            .map_or(self.text.len(), |i| abs + i);
        (line, raw_cell_count(&self.text[line_start..line_end]))
    }

    fn finish_row(&mut self, offset: usize) -> Result<(), SkillError> {
        let (line, raw) = self.raw_row_line(offset);
        let Some(t) = self.table.as_mut() else {
            return Ok(());
        };
        if t.in_head {
            // Head rows never reach here under 0.13; a stray row inside an
            // unterminated head is dropped.
            t.cells.clear();
            return Ok(());
        }
        if t.section == Section::Unknown {
            // Ignored entirely — never validated, never built.
            return Ok(());
        }
        if let Some(e) = row_arity_error(t, line, raw) {
            return Err(e);
        }
        build_row(&mut self.doc, &Row::new(t.section, &t.col, &t.cells))
    }
}

/// Clear the cell scope a new head/row/cell opens.
fn begin_cell_scope(t: &mut super::table::TableState, tag: Tag) {
    match tag {
        Tag::TableHead => {
            t.in_head = true;
            t.cells.clear();
        }
        Tag::TableRow => t.cells.clear(),
        _ => t.cell.clear(),
    }
}

/// A document with no rows yet: frontmatter plus six empty tables.
fn empty_doc(frontmatter: super::Frontmatter) -> SkillDoc {
    SkillDoc {
        frontmatter,
        requirements: Vec::new(),
        places: Vec::new(),
        transitions: Vec::new(),
        ports: Vec::new(),
        scenarios: Vec::new(),
        resources: Vec::new(),
        anchors: Vec::new(),
        code_blocks: Vec::new(),
    }
}

impl SkillDoc {
    /// Parse a SKILL.md: frontmatter, six tables, anchors, fenced blocks.
    pub fn parse(text: &str) -> Result<SkillDoc, SkillError> {
        let (yaml, body_start) = split_frontmatter(text)?;
        let frontmatter = parse_frontmatter(yaml)?;
        let mut scan = ScanState::new(empty_doc(frontmatter), text, body_start);
        for (ev, range) in
            Parser::new_ext(&text[body_start..], Options::ENABLE_TABLES).into_offset_iter()
        {
            match ev {
                Event::Start(tag) => scan.on_start(tag),
                Event::End(tag) => scan.on_end(tag, range.start)?,
                Event::Text(t) | Event::Code(t) => scan.on_text(t.as_ref()),
                Event::SoftBreak | Event::HardBreak => scan.on_break(),
                Event::Html(html) | Event::InlineHtml(html) => {
                    if let Some(a) = scan.html_anchor_of(html.as_ref()) {
                        scan.doc.anchors.push(a);
                    }
                }
                _ => {}
            }
        }
        require_sections(&scan.seen)?;
        Ok(scan.doc)
    }
}
