use crate::Compiler::lexer::tokens::{Operation, Token, Value};


#[derive(Debug, PartialEq)]
pub enum Expr{
    Literals(Value),
    Identifiers(String),

    Binary{
        left: Box<Expr>,
        op: Operation,
        right: Box<Expr>
    },

    Call{
        name: String,
        args: Vec<Expr>
    }
}