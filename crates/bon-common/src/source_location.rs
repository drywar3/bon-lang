
use crate::source::SourceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SourceLocation
{
    pub id: SourceId,
    pub line: usize,
    pub begin: usize,
    pub end: usize,
    pub byte_begin: usize,
    pub byte_end: usize,
    pub is_null: bool,
}

impl SourceLocation
{
    pub fn new(
        id: SourceId,
        line: usize,
        begin: usize,
        end: usize,
        byte_begin: usize,
        byte_end: usize,
    ) -> Self {
        Self { id, line, begin, end, byte_begin, byte_end, is_null: false }
    }

    pub fn null() -> Self {
        let mut loc = Self::new(SourceId(0), 0, 0, 0, 0, 0);
        loc.is_null = true;
        loc
    }

    pub fn length(&self) -> usize {
        self.byte_end - self.byte_begin
    }

    pub fn merge(&self, other: &Self) -> Self {
        assert_eq!(self.id, other.id);
        return Self::new(self.id, self.line, self.begin, other.begin, self.byte_begin, self.byte_end);
    }
}
