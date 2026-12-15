
#[derive(Debug, PartialEq)]
pub struct  Token{
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize
}



#[derive(Debug, PartialEq)]
pub enum TokenKind{
    Identifiers(String),
    Literals(Value),
    Operators(Operation),
    Let,
    Semicolon,
    EOF,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Value{
    Int(i32),
    // Long(i64),
    Float(f64),
    Bool(bool),
    // Char(char),
    // Nil
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Operation {
    Plus,
    Minus,
    Slash,
    Star,
    LParen,
    RParen,
    Equal,
    DouEqual,
    NotEqual,
    LessEqual,
    MoreEqual,
    Less,
    More,
    Comma
}
