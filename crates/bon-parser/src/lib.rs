mod lexer;
mod token;
mod token_stream;

use lexer::Lexer;
use token::{Delimiter, Token, TokenData, TokenKind as T};
use token_stream::TokenStream;

use bon_ast::{nodes::*, program::Program};
use bon_common::source::SourceId;
use bon_common::allocator::Allocator;
use bon_common::source_location::SourceLocation;
use bon_diagnostic::{Diagnostic, Diagnostic as Diag, DiagnosticCode as Code, DiagnosticEngine};

#[derive(Debug)]
pub struct Parser<'a, 'source> {
    content: &'source str,
    current: Token,
    previous: Token,
    tokens: TokenStream<'a, 'source>,
    program: &'a mut Program,
    nodes: &'a mut Allocator<Node<'source>>,
}

impl<'a, 'source> Parser<'a, 'source> {
    pub fn new(
        content: &'source str,
        id: SourceId,
        program: &'a mut Program,
        nodes: &'a mut Allocator<Node<'source>>,
        diagnostics: &'a mut DiagnosticEngine,
    ) -> Self {
        let mut parser = Self {
            content,
            program,
            tokens: TokenStream::new(Lexer::new(id, content), diagnostics),
            current: Token::null(),
            previous: Token::null(),
            nodes,
        };
        parser.tokens.prepare(10);
        parser.current = parser.peek();
        parser
    }

    fn node<R, F: Fn(&Node)->R>(&self, id: NodeId, f: F) -> Option<R>
    {
        self.nodes.value(id.0).map(|x| f(x))
    }

    fn report(&mut self, diag: Diagnostic) {
        self.tokens.diagnostics.report(diag);
    }

    fn next(&mut self) -> Token {
        self.previous = self.current.clone();
        self.current = self.peek();
        self.previous.clone()
    }

    fn peek(&mut self) -> Token {
        self.tokens.peek(0)
    }

    fn is_done(&self) -> bool {
        self.tokens.is_truly_done() || self.current.is_eof() || self.previous.is_eof()
    }

    fn get_locus_text(&self, locus: SourceLocation) -> &'source str {
        &self.content[locus.byte_begin..locus.byte_end]
    }

    fn equals(&self, kind: T) -> bool {
        match self.current.data {
            TokenData::Single(k) => k == kind,
            _ => false,
        }
    }

    fn equals_delimited_group(&self, delim: Delimiter) -> bool {
        match self.current.data {
            TokenData::Group {
                delimiter: delim_, ..
            } => delim_ == delim,
            _ => false,
        }
    }

    fn equals_empty_delimited_group(&self, delim: Delimiter) -> bool {
        match &self.current.data {
            TokenData::Group {
                delimiter: delim_,
                tokens,
            } => {
                if *delim_ != delim {
                    return false;
                }
                return tokens.is_empty();
            }
            _ => false,
        }
    }

    fn equals_sequence_in_delimited_group(&mut self, delim: Delimiter, kinds: &[T]) -> bool {
        match &self.current.data {
            TokenData::Group {
                delimiter: delim_,
                tokens,
            } => {
                if *delim_ != delim {
                    return false;
                }
                if tokens.len() < kinds.len() {
                    return false;
                }

                for i in 0..kinds.len() {
                    let TokenData::Single(current) = self.tokens.peek(i as i32).data else {
                        return false;
                    };
                    let expected = kinds[i];
                    if current != expected {
                        return false;
                    }
                }

                return true;
            }
            _ => false,
        }
    }

    fn equals_one_of(&self, kinds: &[T]) -> bool {
        for kind in kinds {
            if self.equals(*kind) { return true; }
        }
        return true;
    }

    fn equals_sequence(&mut self, kinds: &[T]) -> bool {
        for i in 0..kinds.len() {
            let TokenData::Single(current) = self.tokens.peek(i as i32).data else {
                return false;
            };
            let expected = kinds[i];
            if current != expected {
                return false;
            }
        }
        return true;
    }

    fn expect(&mut self, kind: T) -> Option<Token> {
        if !self.equals(kind) {
            let locus = self.current.locus;
            self.report(Diagnostic::error(
                Code::InvalidToken,
                format!("Unexpected token; expected `{}`", kind.to_string()),
                locus,
            ));
            return None;
        }
        Some(self.next())
    }

    fn expect_with_message(&mut self, kind: T, msg: String) -> Option<Token> {
        if !self.equals(kind) {
            let locus = self.current.locus;
            self.report(Diagnostic::error(
                Code::InvalidToken,
                format!("Unexpected token; {}", msg),
                locus,
            ));
            return None;
        }
        Some(self.next())
    }

    fn try_expect(&mut self, kind: T) -> Option<Token> {
        if !self.equals(kind) {
            return None;
        }
        Some(self.next())
    }

    fn expect_one_of(&mut self, kinds: &[T]) -> Option<Token> {
        for kind in kinds {
            if self.equals(*kind) {
                return Some(self.next());
            }
        }

        let s = format!(
            "Expected one of {}",
            kinds
                .iter()
                .map(|x| format!("`{}`", x.to_string()))
                .collect::<Vec<String>>()
                .join(", ")
        );
        self.report(Diagnostic::error(Code::InvalidToken, s, self.current.locus));
        None
    }

    fn skip_until(&mut self, tok: T) -> bool
    {
        while !self.is_done() {
            if self.equals(tok) { return true; }
            self.next();
        }
        return false;
    }

    fn skip_until_one_of(&mut self, toks: &[T]) -> bool
    {
        while !self.is_done() {
            for tok in toks {
                if self.equals(*tok) { return true; }
            }
            self.next();
        }
        return false;
    }

    fn skip_until_past(&mut self, tok: T) -> bool
    {
        while !self.is_done() {
            if self.equals(tok) { self.next(); return true; }
            self.next();
        }
        return false;
    }

    fn skip_until_past_one_of(&mut self, toks: &[T]) -> bool
    {
        while !self.is_done() {
            for tok in toks {
                if self.equals(*tok) { self.next(); return true; }
            }
            self.next();
        }
        return false;
    }

    pub fn parse(&mut self) -> Option<()> {
        while !self.is_done() {
            let Some(stmt) = self.parse_statement() else {
                todo!();
            };
            self.program.add_node(stmt);
        }

        Some(())
    }

    fn parse_statement(&mut self) -> Option<NodeId> {
        if self.equals(T::KwLet) { return self.parse_variable_declaration(); }
        if self.equals(T::KwFn)  { return self.parse_function_definition(); }
        todo!();
    }

    fn parse_name(&mut self) -> Option<Name<'source>> {
        if let Some(ident) = self.try_expect(T::Identifier) {
            return Some(Name {
                value: self.get_locus_text(ident.locus),
                locus: ident.locus,
            });
        }
        None
    }

    fn parse_variable_declaration(&mut self) -> Option<NodeId> {
        #[allow(invalid_value)]
        let mut decl: VariableDeclaration = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        decl.bind_kind = BindingKind::Immutable;

        let begin = self.current.locus;
        self.expect(T::KwLet);
        if self.try_expect(T::KwMut).is_some() {
            decl.bind_kind = BindingKind::Mutable;
        }

        decl.name = self.parse_name().or_else(|| {
            self.report(Diag::error(Code::MissingName, "Expected variable name".to_string(), self.current.locus));
            self.skip_until_past(T::SepSemicolon);
            None
        })?;

        if self.try_expect(T::SepColon).is_some() {
            decl.typehint = Some(self.parse_type_expression().or_else(|| {
                self.skip_until_past(T::SepSemicolon);
                None
            })?);
        }

        // Cannot leave a variable without an explicit initializer.
        if self.try_expect(T::OpAssign).is_none() {
            self.report(Diag::error(
                 Code::VarDeclWithNoInit,
                format!("Expected `=`; must initialize variable declaration"),
                self.current.locus
            ));
            self.skip_until_past(T::SepSemicolon);
            return None;
        } else {
            decl.initializer = self.parse_expression(false).or_else(|| {
                self.skip_until_past(T::SepSemicolon);
                None
            })?;
            self.expect_with_message(T::SepSemicolon, format!("Expected `;` to end varaible declaration"))?;
        }

        let end = self.previous.locus;
        Some(NodeId(self.nodes.alloc(Node::new(begin.merge(&end), NodeData::VariableDeclaration(decl)))))
    }

    fn parse_function_definition(&mut self) -> Option<NodeId> {
        #[allow(invalid_value)]
        let mut func : FunctionDefinition = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        func.prototype.parameters = Vec::new();
        self.expect(T::KwFn);
        todo!();
    }

    fn parse_type_expression(&mut self) -> Option<NodeId> {
        return self.parse_expression(true);
    }

    fn parse_expression(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        // Check for the beginning of a lambda expression
        // ----
        // 1. ()...
        // 2. (ident:...
        if !is_typehint_expression
            && (self.equals_empty_delimited_group(Delimiter::Paren)
                || self.equals_sequence_in_delimited_group(
                    Delimiter::Paren,
                    &[T::Identifier, T::SepColon],
                ))
        {
            return self.parse_lambda_expression();
        }

        return self.parse_bit_expression(is_typehint_expression);
    }

    fn parse_bit_expression(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_relational(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals_one_of(&[T::OpBitOr, T::OpBitAnd]) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_relational(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }

    fn parse_relational(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_comparison(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals_one_of(&[T::OpEquals, T::OpNotEquals]) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_comparison(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }

    fn parse_comparison(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_assignment(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals_one_of(&[T::OpBitOr, T::OpBitAnd]) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_assignment(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }
    fn parse_assignment(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_term(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals(T::OpAssign) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_bit_expression(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }

    fn parse_term(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_factor(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals_one_of(&[T::OpAdd, T::OpSub]) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_factor(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }

    fn parse_factor(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        let mut left = self.parse_unary(is_typehint_expression)?;
        if is_typehint_expression { return Some(left); }

        while self.equals_one_of(&[T::OpBitOr, T::OpBitAnd]) {
            let operator = get_operator_from_token(self.next().data);
            let right = self.parse_unary(false)?;
            let locus = self.node(left, |n| n.locus).unwrap();
            left = NodeId(self.nodes.alloc(Node::binary(locus, operator, left, right)));
        }

        Some(left)
    }

    fn parse_unary(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        self.parse_postfix(is_typehint_expression)
    }

    fn parse_postfix(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        self.parse_dereference(is_typehint_expression)
    }

    fn parse_dereference(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        self.parse_primary(is_typehint_expression)
    }

    fn parse_primary(&mut self, is_typehint_expression: bool) -> Option<NodeId> {
        if let Some(ident) = self.try_expect(T::Identifier) {
            return Some(NodeId(self.nodes.alloc(Node::ident(
                ident.locus,
                self.get_locus_text(ident.locus),
            ))));
        }
        todo!();
    }

    fn parse_lambda_expression(&mut self) -> Option<NodeId> {
        todo!();
    }
}

fn get_operator_from_token(data: TokenData) -> Operator
{
    match data {
        TokenData::Single(T::OpAdd) => Operator::Add,
        _ => todo!(),
    }
}

fn can_begin_type_expression(data: TokenData) -> bool
{
    match data {
        TokenData::Single(T::Identifier)
        | TokenData::Single(T::OpStar) => true,
        _ => false,
    }
}

fn needs_terminator(node: &NodeData) -> bool
{
    match node {
        NodeData::StructDefinition
        | NodeData::EnumDefinition
        | NodeData::Lambda(_) => true,
        _ => true,
    }
}
