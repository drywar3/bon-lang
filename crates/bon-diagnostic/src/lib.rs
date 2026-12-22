use bon_common::source_location::SourceLocation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity
{
    Error,
    Warning,
    Note,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum DiagnosticCode
{
    NoCode,
    UnmatchedDelimiter,
    InvalidToken,
    VarDeclWithNoInit,
    MissingName,
}

#[derive(Debug, Clone)]
pub enum Help
{
    Insert(/* text */ String, /* location */ SourceLocation),
    Remove(SourceLocation),
    Replace(/* text */ String, /* location */ SourceLocation),
    Note(String),
}

pub type Note = (String, Option<SourceLocation>);

#[allow(unused)]
#[derive(Debug, Clone)]
pub struct Diagnostic
{
    severity: Severity,
    code: DiagnosticCode,
    message: String,
    locus: SourceLocation,
    // Notes pointing at other source locations used to attach additional messages or hints
    // to other parts of source code.
    notes: Vec<Note>,
    help: Vec<Help>
}

#[allow(unused)]
#[derive(Debug, Clone)]
pub struct DiagnosticEngine
{
    buffer: Vec<Diagnostic>,
    errs: (/* max */ usize, /* count */ usize),
    warnings: (/* max */ usize, /* count */ usize),
}

impl Diagnostic
{
    pub fn new(
        severity: Severity,
        code: DiagnosticCode,
        message: String,
        locus: SourceLocation,
        notes: Vec<Note>,
        help: Vec<Help>
    ) -> Self {
        Self {
            severity,
            code,
            message,
            locus,
            notes,
            help,
        }
    }

    pub fn error(
        code: DiagnosticCode,
        message: String,
        locus: SourceLocation
    ) -> Self {
        Self::new(Severity::Error, code, message, locus, Vec::new(), Vec::new())
    }

    pub fn warning(
        code: DiagnosticCode,
        message: String,
        locus: SourceLocation
    ) -> Self {
        Self::new(Severity::Warning, code, message, locus, Vec::new(), Vec::new())
    }

    pub fn note(
        code: DiagnosticCode,
        message: String,
        locus: SourceLocation
    ) -> Self {
        Self::new(Severity::Note, code, message, locus, Vec::new(), Vec::new())
    }

    pub fn help(
        mut self,
        help: Help
    ) -> Self {
        self.help.push(help);
        self
    }

    pub fn add_note(mut self, note: Note) -> Self {
        self.notes.push(note);
        self
    }
}

impl DiagnosticEngine
{
    pub fn new(max_errs: usize, max_warns: usize) -> Self {
        Self {
            buffer: Vec::new(),
            errs: (0, max_errs),
            warnings: (0, max_warns),
        }
    }

    pub fn report(&mut self, diag: Diagnostic)
    {
        match diag.severity {
            Severity::Error    => {
                if self.errs.0 >= self.errs.1 { return; }
                self.errs.0 += 1;
            },
            Severity::Warning  => {
                if self.warnings.0 >= self.warnings.1 { return; }
                self.warnings.0 += 1;
            },
            _ => {},
        }

        self.buffer.push(diag);
    }
}
