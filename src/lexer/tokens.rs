#[derive(Debug, PartialEq)]
pub enum Token{
    Identifiers(String),
    Literals(Value),
    Operators(Operation),
    EOF,
}


#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Value{
    Int(i32),
    // Long(i64),
    // Float(f64),
    // String(String),
    Bool(bool),
    // Char(char),
    // Nil
}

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
    More
}
