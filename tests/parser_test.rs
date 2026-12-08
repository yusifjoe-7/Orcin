use orcin::{lexer::tokens::Value, parser::{expression::Expr, parsing::Parser}};


#[test]
fn test3() {
    let mut p = Parser::new(String::from("1 == 1"));
    

    assert_eq!(p.expression(0.0),
        Expr::Opration(orcin::lexer::tokens::Operation::DouEqual,
            
             vec![Expr::Atom(Value::Int(1)),
             Expr::Atom(Value::Int(1))
             ])
    );

    
    // assert!(true);
}