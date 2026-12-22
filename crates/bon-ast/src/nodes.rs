use bon_common::source_location::SourceLocation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name<'source>
{
    pub locus: SourceLocation,
    pub value: &'source str,
}

#[derive(Debug, Clone)]
pub struct Node<'source>
{
    pub locus: SourceLocation,
    pub data: NodeData<'source>,
}

#[derive(Debug, Clone)]
pub enum NodeData<'source>
{
    Declaration(Declaration<'source>),
}

#[derive(Debug, Clone)]
pub struct Declaration<'source>
{
    pub name: Name<'source>,
    pub typehint: Option<NodeId>,
    pub initializer: Option<NodeId>,
    pub bind_kind: BindingKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingKind
{
    Constant,
    Variable,
}
