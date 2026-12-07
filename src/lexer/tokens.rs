#[derive(Debug, PartialEq)]
pub enum Token{
    Identifiers(String),
    Literals(Value),
    Operators(char),
    EOF,
}


#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Value{
    Int(i32),
    // Long(i64),
    // Floor(f64),
    // String(String),
    // Bool(bool),
    // Char(char),
    // Nil
}
