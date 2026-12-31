use crate::dependencies::*;

#[derive(Clone)]
#[derive(Debug)]
pub struct Token
{
    pub span: Span,
    pub info: TokenInfo,
}

#[derive(Clone)]
#[derive(Debug)]
pub enum TokenInfo
{
    LeftParen , RightParen,
    LeftBrace , RightBrace,
    LeftSquare, RightSquare,
    Pipe,
    Comma,
    Semicolon,
    Underscore,
    Newline,

    // One or two character tokens.
    Bang      , BangEqual   ,
    Equal     , EqualEqual  , EqualGreater,
    Less      , LessEqual   ,
    Greater   , GreaterEqual,
    Dot       , DotDot      ,
    Colon     , ColonColon  ,
    Plus      , PlusEqual   ,
    PlusPlus    ,
    Minus     , MinusEqual  ,
    MinusMinus ,
    MinusGreater,
    Star      , StarEqual   ,
    Slash     , SlashEqual  ,
    Percent   , PercentEqual,

    // Literals.
    Identifier (String),
    String     (String),
    Integer    (i64)   ,
    Number     (f64)   ,
    Comment    (String),

    EndOfFile,
}
