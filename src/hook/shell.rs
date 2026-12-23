//! Splits a bash command line into the simple commands it runs.
//!
//! Purpose: let a guard see `git commit` wherever a compound command puts it,
//! and nowhere else.
//! Responsibilities: quotes, escapes, separators, subshells, substitutions,
//! redirections, comments, and heredoc bodies; words come back unquoted.
//! Rationale: a recursive scan keeps `git -C "$(pwd)" commit` one command
//! while still listing `pwd`. Text it cannot balance is split on whitespace
//! and marked unclear, so the caller can match it more loosely.

/// Nesting allowed before the text is called unclear; bounds the recursion.
const MAX_DEPTH: usize = 64;

/// The words of one simple command.
pub(super) type Segment = Vec<String>;

/// A command line as segments, innermost substitutions first.
pub(super) struct Script {
    pub segments: Vec<Segment>,
    /// False when quoting or nesting did not balance.
    pub clear: bool,
}

pub(super) fn split(text: &str) -> Script {
    let mut scanner = Scanner {
        rest: text,
        depth: 0,
        found: Vec::new(),
    };
    match scanner.list(None) {
        Some(()) => Script {
            segments: scanner.found,
            clear: true,
        },
        None => Script {
            segments: super::rough::segments(text),
            clear: false,
        },
    }
}

/// What the next finished word is for.
#[derive(Default)]
enum Target {
    #[default]
    Word,
    File,
    Heredoc(Heredoc),
}

#[derive(Default)]
struct Heredoc {
    delimiter: String,
    /// `<<-`: the closing line may be indented with tabs.
    tabs: bool,
    /// A quoted delimiter makes the body inert.
    quoted: bool,
}

impl Heredoc {
    fn ends_at(&self, line: &str) -> bool {
        let line = line.strip_suffix('\n').unwrap_or(line);
        let indented = self.tabs && line.trim_start_matches('\t') == self.delimiter;
        indented || line == self.delimiter
    }
}

/// The simple command being read.
#[derive(Default)]
struct Draft {
    words: Segment,
    word: String,
    /// False before a word has begun: empty words like `git -C "" commit`
    /// are real words, a blank between them is not.
    started: bool,
    target: Target,
    heredocs: Vec<Heredoc>,
}

impl Draft {
    fn end_word(&mut self) {
        if !self.started {
            return;
        }
        self.started = false;
        let word = std::mem::take(&mut self.word);
        match std::mem::take(&mut self.target) {
            Target::Word => self.words.push(word),
            Target::File => {}
            Target::Heredoc(doc) => self.heredocs.push(Heredoc {
                delimiter: word,
                ..doc
            }),
        }
    }
}

/// Every method returns `None` when the text does not balance.
struct Scanner<'a> {
    rest: &'a str,
    depth: usize,
    found: Vec<Segment>,
}

impl<'a> Scanner<'a> {
    fn bump(&mut self) -> Option<char> {
        let c = self.rest.chars().next()?;
        self.take(c.len_utf8());
        Some(c)
    }

    /// Consumes and returns the next `len` bytes.
    fn take(&mut self, len: usize) -> &'a str {
        let (taken, rest) = self.rest.split_at(len);
        self.rest = rest;
        taken
    }

    /// Reads commands up to `close`; `None` stands for the end of the text.
    fn list(&mut self, close: Option<char>) -> Option<()> {
        self.depth += 1;
        let mut draft = Draft::default();
        while self.depth <= MAX_DEPTH {
            let c = self.bump();
            if c == close {
                self.finish(&mut draft);
                self.depth -= 1;
                return Some(());
            }
            self.step(c?, &mut draft)?;
        }
        None
    }

    fn step(&mut self, c: char, draft: &mut Draft) -> Option<()> {
        if c == '\\' && self.rest.starts_with('\n') {
            // A line continuation joins the words around it.
            self.take(1);
            draft.end_word();
            return Some(());
        }
        match c {
            ' ' | '\t' => draft.end_word(),
            '\n' => return self.newline(draft),
            ';' | '|' | '&' | ')' => self.separator(c, draft),
            '(' => return self.subshell(draft),
            '<' | '>' => self.redirect(c, draft),
            '#' => self.hash(draft),
            _ => {
                draft.started = true;
                return self.quotable(c, &mut draft.word);
            }
        }
        Some(())
    }

    fn finish(&mut self, draft: &mut Draft) {
        draft.end_word();
        draft.target = Target::Word;
        if !draft.words.is_empty() {
            self.found.push(std::mem::take(&mut draft.words));
        }
    }

    /// The `&` of `&>` belongs to the redirection that follows it.
    fn separator(&mut self, c: char, draft: &mut Draft) {
        if c != '&' || !self.rest.starts_with('>') {
            self.finish(draft);
        }
    }

    fn subshell(&mut self, draft: &mut Draft) -> Option<()> {
        self.finish(draft);
        self.list(Some(')'))
    }

    fn hash(&mut self, draft: &mut Draft) {
        if draft.started {
            draft.word.push('#');
        } else {
            self.take(self.rest.find('\n').unwrap_or(self.rest.len()));
        }
    }

    fn redirect(&mut self, c: char, draft: &mut Draft) {
        if draft.word.bytes().all(|b| b.is_ascii_digit()) {
            draft.word.clear();
            draft.started = false;
        }
        draft.end_word();
        let after = self.rest.trim_start_matches(['<', '>', '&', '|']);
        let operator = self.take(self.rest.len() - after.len());
        draft.target = match (c, operator) {
            ('<', "<") => Target::Heredoc(self.heredoc_start()),
            _ => Target::File,
        };
    }

    fn heredoc_start(&mut self) -> Heredoc {
        let tabs = self.rest.starts_with('-');
        self.take(usize::from(tabs));
        let word = self.rest.trim_start_matches([' ', '\t']);
        Heredoc {
            delimiter: String::new(),
            tabs,
            quoted: word.starts_with(['\'', '"', '\\']),
        }
    }

    fn newline(&mut self, draft: &mut Draft) -> Option<()> {
        self.finish(draft);
        let heredocs = std::mem::take(&mut draft.heredocs);
        heredocs.iter().try_for_each(|doc| self.heredoc(doc))
    }

    /// Skips a body, but reads the substitutions an unquoted one runs.
    fn heredoc(&mut self, doc: &Heredoc) -> Option<()> {
        let text = self.rest;
        let mut start = 0;
        let closing = text.split_inclusive('\n').find(|line| {
            start += line.len();
            doc.ends_at(line)
        })?;
        if !doc.quoted {
            self.rest = &text[..start - closing.len()];
            self.live_body()?;
        }
        self.rest = &text[start..];
        Some(())
    }

    fn live_body(&mut self) -> Option<()> {
        let mut ignored = String::new();
        while let Some(c) = self.bump() {
            self.expand(c, &mut ignored)?;
        }
        Some(())
    }

    fn quotable(&mut self, c: char, word: &mut String) -> Option<()> {
        match c {
            '\'' => self.single(word),
            '"' => self.double(word),
            '$' if self.rest.starts_with('\'') => self.ansi(word),
            _ => self.expand(c, word),
        }
    }

    fn single(&mut self, word: &mut String) -> Option<()> {
        let (quoted, rest) = self.rest.split_once('\'')?;
        word.push_str(quoted);
        self.rest = rest;
        Some(())
    }

    fn double(&mut self, word: &mut String) -> Option<()> {
        loop {
            match self.bump()? {
                '"' => return Some(()),
                c => self.expand(c, word)?,
            }
        }
    }

    /// `$'…'`, where a backslash can escape the closing quote.
    fn ansi(&mut self, word: &mut String) -> Option<()> {
        self.bump();
        loop {
            match self.bump()? {
                '\'' => return Some(()),
                '\\' => word.push(self.bump()?),
                c => word.push(c),
            }
        }
    }

    /// Characters that stay special inside double quotes.
    fn expand(&mut self, c: char, word: &mut String) -> Option<()> {
        match c {
            '\\' => word.extend(self.bump().filter(|c| *c != '\n')),
            '`' => return self.substitution('`', word),
            '$' if self.rest.starts_with('(') => {
                self.bump();
                return self.substitution(')', word);
            }
            _ => word.push(c),
        }
        Some(())
    }

    /// The outer word keeps a placeholder, so it still counts as a word.
    fn substitution(&mut self, close: char, word: &mut String) -> Option<()> {
        word.push_str("$()");
        self.list(Some(close))
    }
}
