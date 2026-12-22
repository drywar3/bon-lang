mod token_stream;
mod lexer;
mod token;

use token::Token;
use token_stream::TokenStream;
use lexer::Lexer;

use bon_diagnostic::DiagnosticEngine;
use bon_common::source::SourceId;
use bon_ast::{nodes, program::{NodeId, Program}};

#[derive(Debug)]
pub struct Parser<'a, 'source>
{
    content: &'source str,
    current: Token,
    previous: Token,
    tokens: TokenStream<'a, 'source>,
    program: &'a mut Program,
}

impl<'a, 'source> Parser<'a, 'source>
{
    pub fn new(content: &'source str, id: SourceId, program: &'a mut Program, diagnostics: &'a mut DiagnosticEngine) -> Self {
        let mut parser = Self {
            content,
            program,
            tokens: TokenStream::new(Lexer::new(id, content), diagnostics),
            current: Token::null(),
            previous: Token::null(),
        };
        parser.tokens.prepare(10);
        parser.peek();
        parser
    }

    fn next(&mut self) -> Token
    {
        self.previous = self.current.clone();
        self.current = self.peek();
        self.previous.clone()
    }

    fn peek(&mut self) -> Token
    {
        self.tokens.peek(0)
    }

    fn is_done(&self) -> bool
    {
        self.tokens.is_truly_done() || self.current.is_eof() || self.previous.is_eof()
    }

    pub fn parse(&mut self) -> Option<()>
    {
        while !self.is_done() {
            let Some(stmt) = self.parse_statement() else {
                todo!();
            };
            self.program.add_node(stmt);
        }

        Some(())
    }

    fn parse_statement(&mut self) -> Option<NodeId>
    {
        todo!();
    }
}
