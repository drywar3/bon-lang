use bon_common::source::SourceId;
use bon_common::source_location::SourceLocation;
use bon_diagnostic::{DiagnosticCode, Diagnostic};
use crate::token::{Token, TokenData, TokenKind, Delimiter};

#[derive(Debug, Clone)]
pub struct Lexer<'source>
{
    pub(crate) id: SourceId,
    // Content of the source file being lex'ed
    pub(crate) content: &'source str,
    // Absolute offset in the file (default = 0)
    pub(crate) offset: usize,
    // A save point offset. before lexing a token (default = 0)
    pub(crate) poffset: usize,
    // Relative offset (to the beginning of the current line) 1-based
    pub(crate) col: usize,
    // A save point offset. before lexing a token. 1-based
    pub(crate) pcol: usize,
    // Current line of code being lex'ed. 1-based
    pub(crate) line: usize,
}

pub type Result = std::result::Result<Token, Diagnostic>;

static KEYWORD: &[(&'static str, TokenKind)] = &[
    ("return", TokenKind::KwReturn), ("if", TokenKind::KwIf),
    ("else", TokenKind::KwElse),     ("for", TokenKind::KwFor),
    ("while", TokenKind::KwWhile),   ("for", TokenKind::KwWhile),
    ("struct", TokenKind::KwStruct), ("enum", TokenKind::KwEnum),
    ("break", TokenKind::KwBreak),   ("continue", TokenKind::KwContinue),
    ("union", TokenKind::KwUnion),   ("defer", TokenKind::KwDefer),
    ("fn", TokenKind::KwFn),         ("let", TokenKind::KwLet),
    ("const", TokenKind::KwConst),   ("comptime", TokenKind::KwComptime),
    ("mut", TokenKind::KwMut)
];

static SYMBOLS: &[(&'static str, TokenKind)] = &[
    ("...", TokenKind::SepVararg),   ("<<=", TokenKind::OpShlEqual),
    (">>=", TokenKind::OpShrEqual),

    ("<=", TokenKind::OpLessEqual),  (">=", TokenKind::OpGreaterEqual),
    ("&&", TokenKind::OpLogAnd),     ("||", TokenKind::OpLogOr),
    ("==", TokenKind::OpEquals),     ("!=", TokenKind::OpNotEquals),

    ("+", TokenKind::OpAdd),         ("-", TokenKind::OpSub),
    ("*", TokenKind::OpStar),        ("/", TokenKind::OpSlash),
    ("=", TokenKind::OpAssign),      (";", TokenKind::SepSemicolon),
    (":", TokenKind::SepColon),      (",", TokenKind::SepComma),
    (".", TokenKind::OpDot),         ("^", TokenKind::OpCaret),
];

impl<'source> Lexer<'source>
{
    pub fn new(id: SourceId, content: &'source str) -> Self {
        Self {
            id,
            content,
            offset: 0,
            poffset: 0,
            col: 1,
            pcol: 1,
            line: 1,
        }
    }

    pub fn is_done(&self) -> bool
    {
        self.offset >= self.content.len() - 1
    }

    fn locus(&self) -> SourceLocation
    {
        SourceLocation::new(self.id, self.line, self.pcol, self.col, self.poffset, self.offset)
    }

    fn token(&self, data: TokenData) -> Token
    {
        return Token{
            data,
            locus: self.locus(),
            base: 0,
        };
    }

    fn token_with_base(&self, data: TokenData, base: i8) -> Token
    {
        return Token{
            data,
            locus: self.locus(),
            base,
        };
    }

    fn peek(&self) -> char
    {
        self.content[self.offset..].chars().nth(0).expect("end of content")
    }

    fn next(&mut self) -> char
    {
        let ch = self.peek();
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        self.offset += ch.len_utf8();
        ch
    }

    fn is_prefix(&self, p: &str) -> bool
    {
        if self.is_done() { return false; }
        if p.len() >= self.content.len() - self.offset { return false; }
        &self.content[self.offset..self.offset+p.len()] == p
    }

    fn eat_prefix(&mut self, p: &str) -> bool
    {
        if !self.is_prefix(p) { return false; }
        for _ in p.chars() { self.next(); }
        true
    }

    fn eat_one_prefix(&mut self, p: &[&str]) -> bool
    {
        for prefix in p {
            if !self.eat_prefix(prefix) { return true; }
        }
        false
    }

    fn eat_while<F: Fn(&mut Self)->bool>(&mut self, pred: F)
    {
        while !self.is_done() && pred(self) {
            self.next();
        }
    }

    fn lex_whitespaces(&mut self)
    {
        loop {
            if "\n\t\r  ".contains(self.peek()) {
                self.next();
                continue;
            }

            if self.eat_prefix("//") {
                self.eat_while(|l| l.peek() != '\n');
                self.next();
            }

            break;
        }
    }

    pub fn next_token(&mut self) -> Result
    {
        if self.is_done() { return Ok(self.token(TokenData::Single(TokenKind::EndOfFile))) }
        self.lex_whitespaces();
        if self.is_done() { return Ok(self.token(TokenData::Single(TokenKind::EndOfFile))) }

        self.poffset = self.offset;
        self.pcol    = self.col;

        if self.eat_prefix("c\"") {
            while !self.is_done() && self.peek() != '"' {
                self.next();
            }
            self.next();
            return Ok(self.token(TokenData::Single(TokenKind::LitCString)));
        }

        if self.peek().is_alphabetic() || self.peek() == '_' {
            self.eat_while(|l| l.peek().is_alphanumeric() || l.peek() == '_');
            let word = &self.content[self.poffset..self.offset];
            for (s, kind) in KEYWORD {
                if s == &word { return Ok(self.token(TokenData::Single(*kind))); }
            }
            return Ok(self.token(TokenData::Single(TokenKind::Identifier)));
        }

        if self.peek().is_digit(10) {
            let mut base = 10i8;
            if      self.eat_one_prefix(&["0x", "0X"]) { base = 16; }
            if      self.eat_one_prefix(&["0o", "0O"]) { base = 8; }
            else if self.eat_one_prefix(&["0b", "0b"]) { base = 2;  }
            self.eat_while(|l| l.peek().is_digit(base as u32));

            if self.peek() == '.' { // Float literal
                todo!("Parse float literals");
            }

            return Ok(self.token_with_base(TokenData::Single(TokenKind::LitInteger), base));
        }

        if "([{".contains(self.peek()) {
            let delim = Delimiter::from_char(self.next()).expect("Unknown delimiter");
            return self.parse_group(delim);
        }

        for (s, kind) in SYMBOLS {
            if self.eat_prefix(s) { return Ok(self.token(TokenData::Single(*kind))); }
        }

        todo!("{}", self.peek());

    }

    fn parse_group(&mut self, delim: Delimiter) -> Result
    {
        let closing_delim = delim.get_closing_delim();
        let begin = self.locus();
        let mut tokens = Vec::new();
        while !self.is_done() && self.peek() != closing_delim {
            self.lex_whitespaces();
            let token = self.next_token()?;
            self.lex_whitespaces();
            tokens.push(token);
        }

        if self.is_done() {
            return Err(Diagnostic::error(
                DiagnosticCode::UnmatchedDelimiter,
                format!("Expected closing delimiter `{closing_delim}`"),
                self.locus(),
            ).add_note(("To close this delimiter".to_string(), Some(begin))));
        }

        self.next();
        return Ok(self.token(TokenData::Group { delimiter: delim, tokens }));
    }
}
