use crate::Compiler::{lexer::tokens::Value, parser::{expression::Expr, parsing::Parser}};


#[test]
fn test3() {
    let mut p = Parser::new(String::from("1 == 1"));
    

    assert_eq!(p.expression(0.0),
        Expr::Binary{
             left:Box::new(Expr::Literals(Value::Int(1))),
             op: crate::Compiler::lexer::tokens::Operation::DouEqual,
             right: Box::new(Expr::Literals(Value::Int(1))),
        }
             
    );

    
    // assert!(true);
}