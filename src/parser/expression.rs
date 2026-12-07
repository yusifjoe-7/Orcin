use crate::lexer::tokens::{Token, Value};


#[derive(Debug, PartialEq)]
pub enum Expr{
    Atom(Value),
    Opration(char, Vec<Expr>)
}