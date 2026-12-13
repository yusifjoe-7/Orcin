use crate::Compiler::lexer::tokens::{Operation, Token, Value};


#[derive(Debug, PartialEq)]
pub enum Expr{
    Atom(Value),
    Binary{
        left: Box<Expr>,
        op: Operation,
        right: Box<Expr>
    },
}