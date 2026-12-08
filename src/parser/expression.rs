use crate::lexer::tokens::{Operation, Token, Value};


#[derive(Debug, PartialEq)]
pub enum Expr{
    Atom(Value),
    Opration(Operation, Vec<Expr>),
}