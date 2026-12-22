use crate::lexer::Lexer;
use crate::token::Token;

use bon_diagnostic::DiagnosticEngine;

#[derive(Debug)]
pub struct TokenStream<'a, 'source>
{
    lexer: Lexer<'source>,
    cursor: usize,
    tokens: Vec<Token>,
    pub diagnostics: &'a mut DiagnosticEngine,
}

impl<'a, 'source> TokenStream<'a, 'source>
{
    pub(crate) fn new(lexer: Lexer<'source>, diagnostics: &'a mut DiagnosticEngine) -> Self
    {
        Self {
            lexer,
            cursor: 0,
            tokens: Vec::new(),
            diagnostics,
        }
    }

    pub(crate) fn prepare(&mut self, window: usize)
    {
        if self.lexer.is_done() { return; }
        if self.cursor + window >= self.tokens.len() {
            let needed = (self.cursor + window) * 2;
            for n in 0..needed {
                match self.lexer.next_token() {
                    Ok(token) => self.tokens.push(token),
                    Err(diag) => self.diagnostics.report(diag),
                }
            }
        }
    }

    pub(crate) fn peek(&mut self, n: i32) -> Token
    {
        if self.is_truly_done() { return self.tokens.last().expect("End of file token").clone(); }
        if self.cursor as i32 + n >= self.tokens.len() as i32 { self.prepare(n as usize); }
        self.tokens.get(n as usize).expect("Token at `n`").clone()
    }

    pub(crate) fn is_truly_done(&self) -> bool
    {
        self.lexer.is_done() && self.cursor >= self.tokens.len()
    }
}
