use bon_common::source::SourceId;
use crate::nodes::Node;


#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NodeId(pub usize);

#[derive(Debug, Clone)]
pub struct Program
{
    pub id: SourceId,
    pub nodes: Vec<NodeId>,
}

impl Program
{
    pub fn add_node(&mut self, id: NodeId)
    {
        self.nodes.push(id);
    }
}
