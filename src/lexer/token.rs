use crate::lexer::keyword;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LiteralKind<'src> {
    Bool(bool),
    Float(f64),
    Integer(u64),
    Str(&'src str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Token<'src> {
    Key(keyword::Keyword),
    Identifier(&'src str),
    Literal(LiteralKind<'src>),
}
