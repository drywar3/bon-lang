use bon_common::source_location::SourceLocation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name<'source> {
    pub locus: SourceLocation,
    pub value: &'source str,
}

#[derive(Debug, Clone)]
pub struct Node<'source> {
    pub locus: SourceLocation,
    pub data: NodeData<'source>,
}

// :- Node Data
#[derive(Debug, Clone)]
pub enum NodeData<'source> {
    VariableDeclaration(VariableDeclaration<'source>),
    FunctionDefinition(FunctionDefinition<'source>),
    BinaryOperation(BinaryOperation),
    UnaryOperation(UnaryOperation),
    Identifier(&'source str),
    StructDefinition,
    EnumDefinition,
    Lambda(Lambda),
    Undefined,
}

#[derive(Debug, Clone)]
pub struct VariableDeclaration<'source> {
    pub name: Name<'source>,
    pub typehint: Option<NodeId>,
    pub initializer: NodeId,
    pub bind_kind: BindingKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Immutable,
    Mutable,
}

#[derive(Debug, Clone)]
pub struct FunctionParameter<'source> {
    pub name: Name<'source>,
    pub typehint: Option<NodeId>,
    pub default_value: Option<NodeId>,
}

#[derive(Debug, Clone)]
pub struct FunctionPrototype<'source> {
    pub return_type: Option<NodeId>,
    pub parameters: Vec<FunctionParameter<'source>>,
}

#[derive(Debug, Clone)]
pub struct FunctionDefinition<'source> {
    pub name: Name<'source>,
    pub prototype: FunctionPrototype<'source>,
    pub body: Option<NodeId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Add,
    Sub,
    Mul,
    Slash,
    AddrOf,
    Dereference,
    BitAnd,
    BitOr,
    LogicalAnd,
    LogicalOr,
    BitShiftLeft,
    BitShiftRight,
}

#[derive(Debug, Clone)]
pub struct BinaryOperation {
    operator: Operator,
    left: NodeId,
    right: NodeId,
}

#[derive(Debug, Clone)]
pub struct UnaryOperation {
    operator: Operator,
    expr: NodeId,
}

#[derive(Debug, Clone)]
pub struct Lambda {}

impl<'source> Node<'source> {
    pub fn new(locus: SourceLocation, data: NodeData<'source>) -> Self {
        Self {
            locus,
            data
        }
    }

    pub fn binary(
        locus: SourceLocation,
        op: Operator,
        left: NodeId,
        right: NodeId,
    ) -> Node<'source> {
        Node {
            locus,
            data: NodeData::BinaryOperation(BinaryOperation {
                operator: op,
                left,
                right,
            }),
        }
    }

    pub fn ident(locus: SourceLocation, value: &'source str) -> Node<'source> {
        Node {
            locus,
            data: NodeData::Identifier(value),
        }
    }
}
