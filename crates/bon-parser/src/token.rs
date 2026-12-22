use bon_common::source_location::SourceLocation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind
{
    // Keywords
    KwReturn,
    KwIf,
    KwElse,
    KwWhile,
    KwFor,
    KwDefer,
    KwBreak,
    KwContinue,
    KwUsing,
    KwStruct,
    KwEnum,
    KwUnion,
    KwFn,
    KwLet,
    KwMut,
    KwConst,
    KwComptime,

    // Operators
    OpAdd,
    OpSub,
    OpStar,
    OpSlash,
    OpAssign,
    OpEquals,
    OpNotEquals,
    OpBitOr,
    OpBitAnd,
    OpLogOr,
    OpLogAnd,
    OpCaret,
    OpDot,
    OpShr,
    OpShl,
    OpShrEqual,
    OpShlEqual,
    OpLess,
    OpGreater,
    OpLessEqual,
    OpGreaterEqual,

    // Separators
    SepVararg,
    SepSemicolon,
    SepColon,
    SepComma,

    // Literals
    LitInteger,
    LitString,
    LitCString,
    LitTrue,
    LitFalse,
    LitNull,
    LitUndefined,

    EndOfFile,
    Identifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delimiter
{
    Brace,
    Paren,
    Bracket,
}

#[derive(Debug, Clone)]
pub enum TokenData
{
    Null,
    Single(TokenKind),
    Group {
        delimiter: Delimiter,
        tokens: Vec<Token>,
    },
}

#[derive(Debug, Clone)]
pub struct Token
{
    pub(crate) locus: SourceLocation,
    pub(crate) data: TokenData,
    pub(crate) base: i8,
}

impl Token
{
    pub fn null() -> Self {
        Self {
            locus: SourceLocation::null(),
            data: TokenData::Null,
            base: 0,
        }
    }

    pub fn is_eof(&self) -> bool {
        match self.data {
            TokenData::Single(TokenKind::EndOfFile) => true,
            _ => false,
        }
    }
}

impl Delimiter
{
    pub fn from_char(c: char) -> Option<Self>
    {
        match c {
            '{' => Some(Self::Brace),
            '(' => Some(Self::Paren),
            '[' => Some(Self::Bracket),
            _   => None,
        }
    }

    pub fn get_closing_delim(&self) -> char
    {
        match self {
            Self::Brace   => '}',
            Self::Paren   => ')',
            Self::Bracket => ']'
        }
    }
}

impl TokenKind
{
    pub(crate) fn to_string(&self) -> String
    {
        match self {
            _ => format!("TODO({:?})", self)
        }
    }
}
